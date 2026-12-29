//! IS-05 `master_enable` against running outputs. The MXL plugin is not needed:
//! `mxlsink` and `mxlsrc` are stand-ins here, so this test has a binary of its own.

#![cfg(feature = "mxl")]

use gst::glib;
use gstreamer as gst;
use gstreamer::prelude::*;
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use strom::nmos::{EndpointKind, MxlApply};
use strom::state::AppState;
use strom::storage::JsonFileStorage;
use strom_types::block::{BlockInstance, Position};
use strom_types::mxl::MXL_VIDEO_OUTPUT_ID;
use strom_types::{Element, Flow, FlowId, Link, PropertyValue};

const DOMAIN: &str = "/dev/shm/mxl";

static CANNOT_OPEN: AtomicBool = AtomicBool::new(false);

glib::wrapper! {
    pub struct Sink(ObjectSubclass<imp::Sink>) @extends gst::Element, gst::Object;
}

mod imp {
    use super::*;
    use gst::subclass::prelude::*;

    /// Takes everything, and cannot open while `CANNOT_OPEN` is set.
    pub struct Sink(gst::Pad);

    #[glib::object_subclass]
    impl ObjectSubclass for Sink {
        const NAME: &'static str = "StandInMxlSink";
        type Type = super::Sink;
        type ParentType = gst::Element;

        fn with_class(class: &Self::Class) -> Self {
            Self(
                gst::Pad::builder_from_template(&class.pad_template("sink").unwrap())
                    .chain_function(|_, _, _| Ok(gst::FlowSuccess::Ok))
                    .event_function(|_, _, _| true)
                    .build(),
            )
        }
    }

    impl ObjectImpl for Sink {
        fn constructed(&self) {
            self.parent_constructed();
            self.obj().set_element_flags(gst::ElementFlags::SINK);
            self.obj().add_pad(&self.0).unwrap();
        }
    }

    impl GstObjectImpl for Sink {}

    impl ElementImpl for Sink {
        fn metadata() -> Option<&'static gst::subclass::ElementMetadata> {
            static METADATA: std::sync::OnceLock<gst::subclass::ElementMetadata> =
                std::sync::OnceLock::new();
            Some(METADATA.get_or_init(|| {
                gst::subclass::ElementMetadata::new("Stand-in", "Sink", "Takes all", "Strom")
            }))
        }

        fn pad_templates() -> &'static [gst::PadTemplate] {
            static TEMPLATES: std::sync::OnceLock<Vec<gst::PadTemplate>> =
                std::sync::OnceLock::new();
            TEMPLATES.get_or_init(|| {
                vec![gst::PadTemplate::new(
                    "sink",
                    gst::PadDirection::Sink,
                    gst::PadPresence::Always,
                    &gst::Caps::new_any(),
                )
                .unwrap()]
            })
        }

        fn change_state(
            &self,
            change: gst::StateChange,
        ) -> Result<gst::StateChangeSuccess, gst::StateChangeError> {
            if change == gst::StateChange::ReadyToPaused && CANNOT_OPEN.load(Ordering::SeqCst) {
                return Err(gst::StateChangeError);
            }
            self.parent_change_state(change)
        }
    }
}

fn state_in(dir: &std::path::Path) -> AppState {
    AppState::new(
        JsonFileStorage::new(dir.join("flows.json")),
        dir.join("blocks.json"),
        dir.to_path_buf(),
        vec![],
        "all".to_string(),
        vec![],
        false,
        false,
    )
}

/// Two video outputs, each with a source of its own.
fn two_outputs() -> Flow {
    let mut flow = Flow::new("PGM");
    for id in ["a", "b"] {
        let source = format!("source_{id}");
        flow.elements.push(Element {
            id: source.clone(),
            element_type: "videotestsrc".to_string(),
            properties: HashMap::from([("is-live".to_string(), PropertyValue::Bool(true))]),
            pad_properties: HashMap::new(),
            position: (0.0, 0.0),
        });
        flow.blocks.push(BlockInstance {
            id: id.to_string(),
            block_definition_id: MXL_VIDEO_OUTPUT_ID.to_string(),
            name: None,
            properties: HashMap::from([
                ("backend".to_string(), PropertyValue::String("cpu".into())),
                ("flow_id".to_string(), PropertyValue::String(id.into())),
            ]),
            position: Position { x: 0.0, y: 0.0 },
            runtime_data: None,
            computed_external_pads: None,
        });
        flow.links.push(Link {
            from: format!("{source}:src"),
            to: format!("{id}:video_in"),
        });
    }
    flow
}

async fn switch(state: &AppState, flow: FlowId, block: &str, on: bool) -> Result<(), String> {
    state
        .apply_nmos_mxl(MxlApply {
            flow_id: flow,
            block_id: block.to_string(),
            kind: EndpointKind::VideoSender,
            domain_path: if on { DOMAIN } else { "" }.to_string(),
            mxl_flow_id: block.to_string(),
            master_enable: on,
        })
        .await
}

/// What NMOS says, what the file says and whether the sink works.
async fn is_on(state: &AppState, dir: &std::path::Path, flow: FlowId, block: &str) -> [bool; 3] {
    let enabled = |flow: &Flow| {
        let block = flow.blocks.iter().find(|b| b.id == block).unwrap();
        !matches!(
            block.properties.get("nmos_enabled"),
            Some(PropertyValue::Bool(false))
        )
    };
    let text = std::fs::read_to_string(dir.join("flows.json")).unwrap();
    let mut file: serde_json::Value = serde_json::from_str(&text).unwrap();
    let stored: Vec<Flow> = serde_json::from_value(file["flows"].take()).unwrap();
    [
        enabled(&state.get_flow(&flow).await.unwrap()),
        enabled(&stored[0]),
        state.mxl_output_is_open(&flow, block).await,
    ]
}

#[tokio::test(flavor = "multi_thread")]
async fn switching_ends_in_the_state_that_nmos_reports() {
    gst::init().unwrap();
    let any = gst::Rank::NONE;
    gst::Element::register(None, "mxlsink", any, Sink::static_type()).unwrap();
    gst::Element::register(None, "mxlsrc", any, Sink::static_type()).unwrap();
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path();
    let state = state_in(path);
    let flow = two_outputs();
    let id = flow.id;
    state.upsert_flow(flow).await.unwrap();
    state.start_flow(&id).await.unwrap();
    assert_eq!(is_on(&state, path, id, "a").await, [true; 3]);

    // A failed "on" leaves "off" everywhere, and the next "on" works.
    switch(&state, id, "a", false).await.unwrap();
    assert_eq!(is_on(&state, path, id, "a").await, [false; 3]);
    CANNOT_OPEN.store(true, Ordering::SeqCst);
    switch(&state, id, "a", true).await.unwrap_err();
    assert_eq!(is_on(&state, path, id, "a").await, [false; 3]);
    assert_eq!(is_on(&state, path, id, "b").await, [true; 3]);
    CANNOT_OPEN.store(false, Ordering::SeqCst);
    switch(&state, id, "a", true).await.unwrap();
    assert_eq!(is_on(&state, path, id, "a").await, [true; 3]);

    // The same when the state cannot be saved: a directory has the temporary name.
    let blocker = path.join("flows.tmp");
    std::fs::create_dir(&blocker).unwrap();
    switch(&state, id, "a", false).await.unwrap_err();
    assert_eq!(is_on(&state, path, id, "a").await, [true; 3]);
    std::fs::remove_dir(&blocker).unwrap();

    // Requests to two senders of one flow at the same time.
    for round in 0..20 {
        let on = round % 2 == 1;
        let (a, b) = tokio::join!(switch(&state, id, "a", on), switch(&state, id, "b", on));
        a.unwrap();
        b.unwrap();
        for block in ["a", "b"] {
            assert_eq!(is_on(&state, path, id, block).await, [on; 3], "{round}");
        }
    }
    state.stop_flow(&id).await.unwrap();
}
