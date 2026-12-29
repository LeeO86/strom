//! With `MXL_OUTPUT_DOMAIN_DIR` set, a flow whose MXL output names another
//! domain is refused before a pipeline exists. The variable is read by the whole
//! process, so this test has a binary of its own.

use std::collections::HashMap;
use strom::blocks::builtin::mxl::uses_domain;
use strom::state::AppState;
use strom::storage::JsonFileStorage;
use strom_types::block::{BlockInstance, Position};
use strom_types::mxl::MXL_VIDEO_OUTPUT_ID;
use strom_types::{Flow, PropertyValue};

#[tokio::test]
async fn a_foreign_output_domain_is_an_error_that_says_what_to_do() {
    gstreamer::init().unwrap();
    let dir = tempfile::tempdir().unwrap();
    let (own, other) = (dir.path().join("own"), dir.path().join("other"));
    std::fs::create_dir(&own).unwrap();
    std::fs::create_dir(&other).unwrap();
    std::env::set_var("MXL_OUTPUT_DOMAIN_DIR", &own);

    let state = AppState::new(
        JsonFileStorage::new(dir.path().join("flows.json")),
        dir.path().join("blocks.json"),
        dir.path().to_path_buf(),
        vec![],
        "all".to_string(),
        vec![],
        false,
        false,
    );
    let mut flow = Flow::new("PGM");
    flow.blocks.push(BlockInstance {
        id: "out".to_string(),
        block_definition_id: MXL_VIDEO_OUTPUT_ID.to_string(),
        name: Some("Program".to_string()),
        properties: HashMap::from([(
            "domain".to_string(),
            PropertyValue::String(other.display().to_string()),
        )]),
        position: Position { x: 0.0, y: 0.0 },
        runtime_data: None,
        computed_external_pads: None,
    });
    let id = flow.id;
    state.upsert_flow(flow).await.unwrap();

    let error = state.start_flow(&id).await.unwrap_err().to_string();
    for part in [
        "Program",
        "MXL_OUTPUT_DOMAIN_DIR",
        own.to_str().unwrap(),
        other.to_str().unwrap(),
    ] {
        assert!(error.contains(part), "{part} is not in: {error}");
    }
    assert_eq!(std::fs::read_dir(&other).unwrap().count(), 0);

    // The first NMOS "on" sends the own domain. For a block that names none this
    // is no change, so the running flow must not restart.
    let mut block = state.get_flow(&id).await.unwrap().blocks.remove(0);
    let own = own.to_str().unwrap();
    assert!(!uses_domain(&block, own));
    for same in ["", own, &format!("{own}/")] {
        let value = PropertyValue::String(same.to_string());
        block.properties.insert("domain".to_string(), value);
        assert!(uses_domain(&block, own), "{same}");
        assert!(!uses_domain(&block, other.to_str().unwrap()));
    }
    block.properties.remove("domain");
    assert!(uses_domain(&block, own));
}
