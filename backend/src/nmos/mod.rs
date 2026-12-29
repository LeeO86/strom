//! AMWA IS-04 / IS-05 node for MXL (BCP-007-03).
//!
//! This process is a Node. Registration and query services stay in an external
//! registry. Activation of an MXL sender or receiver restarts that Strom flow
//! so `mxlsink` / `mxlsrc` pick up the domain path and flow id.

mod domain;
mod http;
mod node;
mod register;
mod settings;

pub use domain::{domain_id_at, DEFAULT_HISTORY_DURATION_NS};
pub use node::{first_routable_ipv4, require_announce_ipv4, EndpointKind, MxlApply, NmosNode};
pub use settings::{output_domain_id_from_seed, NmosSettings};

use std::sync::Arc;

/// Build a node whose snapshot and activation callbacks use `app`.
pub fn node_for_app(settings: NmosSettings, app: crate::state::AppState) -> NmosNode {
    let app_snapshot = app.clone();
    let snapshot: node::SnapshotFn = Arc::new(move || {
        let app_snapshot = app_snapshot.clone();
        Box::pin(async move { app_snapshot.get_flows().await })
    });
    let app_apply = app;
    let apply: node::ApplyFn = Arc::new(move |command| {
        let app_apply = app_apply.clone();
        Box::pin(async move { app_apply.apply_nmos_mxl(command).await })
    });
    NmosNode::new(settings, snapshot, apply)
}

use std::time::Duration;

use axum::Router;

/// IS-04 and IS-05 routes. Already bound to `node`; nest this at `/x-nmos`.
pub fn router(node: NmosNode) -> Router {
    http::router(node)
}

/// `/x-nmos` on the process router, including the slash-less API root.
pub fn mounted(node: NmosNode) -> Router {
    http::mounted(node)
}

/// Announce the node and register it when `settings.enabled` is set.
pub fn start(node: NmosNode) {
    if !node.settings().enabled {
        tracing::info!("NMOS discovery and registration are disabled");
        return;
    }
    if node.mark_started() {
        return;
    }
    tracing::info!(
        "NMOS node {} registering MXL senders and receivers",
        node.node_id()
    );
    tokio::spawn(register::run(node));
}

/// Create the output domain once. An id clash is returned to the caller.
pub fn prepare_output_domain(settings: &NmosSettings) -> Result<(), String> {
    let Some(dir) = &settings.output_domain_dir else {
        return Ok(());
    };
    let id = settings.output_domain_id.ok_or_else(|| {
        "MXL_OUTPUT_DOMAIN_DIR is set but MXL_OUTPUT_DOMAIN_ID and NMOS_SEED are both unset"
            .to_string()
    })?;
    domain::ensure_output_domain(dir, id, &settings.label, settings.history_duration_ns)
}

/// Best-effort DELETE of this node from the registry during process shutdown.
pub async fn shutdown(node: &NmosNode) {
    node.request_shutdown();
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(2))
        .build()
        .unwrap_or_default();
    register::unregister(node, &client).await;
    if node.settings().cleanup_on_exit {
        let settings = node.settings();
        if let (Some(dir), Some(id)) = (&settings.output_domain_dir, settings.output_domain_id) {
            if let Err(err) = domain::remove_output_domain(dir, &settings.scan_path, id) {
                tracing::error!("MXL output domain cleanup failed: {err}");
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::nmos::domain::scan_domains;
    use crate::nmos::node::{ApplyFn, SnapshotFn};
    use crate::nmos::register::normalize_registry;
    use axum::body::Body;
    use axum::http::{Request, StatusCode};
    use axum::routing::{delete, post};
    use axum::Router;
    use futures::future::BoxFuture;
    use serde_json::Value;
    use std::path::PathBuf;
    use std::sync::{Arc, Mutex};
    use strom_types::block::{BlockInstance, Position};
    use strom_types::element::PropertyValue;
    use strom_types::mxl::{MXL_AUDIO_INPUT_ID, MXL_VIDEO_OUTPUT_ID};
    use strom_types::Flow;
    use tower::ServiceExt;
    use uuid::Uuid;

    fn node_with(flows: Vec<Flow>, domains: Vec<PathBuf>) -> (NmosNode, Arc<Mutex<Vec<MxlApply>>>) {
        let applied = Arc::new(Mutex::new(Vec::new()));
        let applied_cb = applied.clone();
        let flows = Arc::new(Mutex::new(flows));
        let flows_for_apply = flows.clone();
        let snapshot: SnapshotFn = Arc::new(move || {
            let flows = flows.clone();
            let fut: BoxFuture<'static, Vec<Flow>> =
                Box::pin(async move { flows.lock().unwrap().clone() });
            fut
        });
        let apply: ApplyFn = Arc::new(move |command| {
            let applied_cb = applied_cb.clone();
            let flows_for_apply = flows_for_apply.clone();
            let fut: BoxFuture<'static, Result<(), String>> = Box::pin(async move {
                if let Some(flow) = flows_for_apply
                    .lock()
                    .unwrap()
                    .iter_mut()
                    .find(|flow| flow.id == command.flow_id)
                {
                    use crate::blocks::builtin::mxl_switch::NMOS_ENABLED;
                    match command.kind {
                        EndpointKind::VideoSender | EndpointKind::AudioSender => {
                            flow.running |= command.master_enable;
                            flow.blocks
                                .iter_mut()
                                .find(|block| block.id == command.block_id)
                                .unwrap()
                                .properties
                                .insert(
                                    NMOS_ENABLED.to_string(),
                                    PropertyValue::Bool(command.master_enable),
                                );
                        }
                        _ => flow.running = command.master_enable,
                    }
                }
                applied_cb.lock().unwrap().push(command);
                Ok(())
            });
            fut
        });
        let mut settings = NmosSettings::disabled();
        settings.node_id = Some(Uuid::parse_str("11111111-1111-4111-8111-111111111111").unwrap());
        settings.domain_paths = domains;
        settings.host = Some("192.0.2.10".to_string());
        settings.port = 8080;
        (NmosNode::new(settings, snapshot, apply), applied)
    }

    fn video_flow() -> Flow {
        let mut flow = Flow::new("PGM");
        flow.blocks.push(BlockInstance {
            id: "video-out".to_string(),
            block_definition_id: MXL_VIDEO_OUTPUT_ID.to_string(),
            name: Some("Program".to_string()),
            properties: [(
                "group_hint".to_string(),
                PropertyValue::String("Camera:Video".to_string()),
            )]
            .into_iter()
            .collect(),
            position: Position { x: 0.0, y: 0.0 },
            runtime_data: None,
            computed_external_pads: None,
        });
        flow.blocks.push(BlockInstance {
            id: "audio-in".to_string(),
            block_definition_id: MXL_AUDIO_INPUT_ID.to_string(),
            name: None,
            properties: Default::default(),
            position: Position { x: 1.0, y: 0.0 },
            runtime_data: None,
            computed_external_pads: None,
        });
        flow
    }

    async fn body_json(response: axum::response::Response) -> Value {
        let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .unwrap();
        serde_json::from_slice(&bytes).unwrap()
    }

    #[tokio::test]
    async fn node_api_is_mounted_at_x_nmos() {
        gstreamer::init().unwrap();
        let app = crate::create_app_with_state(crate::state::AppState::default()).await;
        let root = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/x-nmos")
                    .header("origin", "null")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(root.status(), StatusCode::OK);
        assert!(root.headers().contains_key("access-control-allow-origin"));
        let response = app
            .oneshot(
                Request::builder()
                    .uri("/x-nmos/node/v1.3/")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        let listed = body_json(response).await;
        assert!(listed
            .as_array()
            .unwrap()
            .iter()
            .any(|item| item == "self/"));
    }

    #[test]
    fn a_lost_registry_does_not_undo_the_first_registration() {
        let (node, _) = node_with(vec![], vec![]);
        assert!(!node.was_registered());
        node.set_registered(true);
        node.set_registered(false);
        assert!(!node.is_registered());
        assert!(node.was_registered());
    }

    #[test]
    fn seed_ids_are_stable() {
        use crate::nmos::settings::{node_id_from_seed, output_domain_id_from_seed};
        let node = node_id_from_seed("studio-1-strom");
        assert_eq!(node, node_id_from_seed("studio-1-strom"));
        assert_ne!(node, node_id_from_seed("other"));
        assert_eq!(
            output_domain_id_from_seed("studio-1-strom"),
            output_domain_id_from_seed("studio-1-strom")
        );
    }

    #[test]
    fn announce_address_rejects_names_and_loopback() {
        use crate::nmos::require_announce_ipv4;
        assert!(require_announce_ipv4("192.0.2.10").is_ok());
        assert!(require_announce_ipv4("strom.local").is_err());
        assert!(require_announce_ipv4("127.0.0.1").is_err());
        assert!(require_announce_ipv4("0.0.0.0").is_err());
    }

    #[test]
    fn registry_url_is_a_base() {
        assert_eq!(
            normalize_registry("http://192.0.2.10:3210/"),
            "http://192.0.2.10:3210"
        );
        assert_eq!(
            normalize_registry("http://192.0.2.10:3210/x-nmos/registration/v1.3"),
            "http://192.0.2.10:3210"
        );
    }

    #[test]
    fn domain_def_json_provides_the_domain_id() {
        let dir = tempfile::tempdir().unwrap();
        let id = "3310f209-9351-47c0-b9a2-14c59b6a4c23";
        std::fs::write(
            dir.path().join("domain_def.json"),
            format!(r#"{{"id":"{id}","label":"Red","description":"studio","tags":{{}}}}"#),
        )
        .unwrap();
        let found = scan_domains(&[dir.path().to_path_buf()]);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].id.to_string(), id);
        assert_eq!(found[0].label, "Red");
    }

    #[tokio::test]
    async fn node_publishes_mxl_sender_and_receiver() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(
            dir.path().join("domain_def.json"),
            r#"{"id":"3310f209-9351-47c0-b9a2-14c59b6a4c23","label":"Red","description":"","tags":{}}"#,
        )
        .unwrap();
        let (node, _) = node_with(vec![video_flow()], vec![dir.path().to_path_buf()]);
        node.sync().await;
        let device = node
            .publish()
            .into_iter()
            .find(|resource| resource.typ == "device");
        let app = router(node);
        let response = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/node/v1.3/senders")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        let senders = body_json(response).await;
        let sender = &senders.as_array().unwrap()[0];
        let node_self = app
            .oneshot(
                Request::builder()
                    .uri("/node/v1.3/self")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        let node_self = body_json(node_self).await;
        for iface in node_self["interfaces"].as_array().unwrap() {
            assert!(iface.get("attached_network_device").is_none());
            let port_id = iface["port_id"].as_str().unwrap();
            let octets: Vec<&str> = port_id.split('-').collect();
            assert_eq!(octets.len(), 6);
            assert!(octets.iter().all(|octet| {
                octet.len() == 2
                    && octet
                        .chars()
                        .all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase())
            }));
        }

        assert_eq!(sender["transport"], "urn:x-nmos:transport:mxl");
        let control = &device.as_ref().unwrap().data["controls"][0];
        assert_eq!(control["type"], "urn:x-nmos:control:sr-ctrl/v1.2");
        assert!(control["href"]
            .as_str()
            .unwrap()
            .ends_with("/x-nmos/connection/v1.2/"));
        assert_eq!(sender["interface_bindings"], serde_json::json!([]));
        assert!(sender["manifest_href"].is_null());
        assert_eq!(
            sender["tags"]["urn:x-nmos:tag:grouphint/v1.0"][0],
            "Camera:Video"
        );
        assert!(sender["flow_id"].is_string());
        assert_ne!(sender["flow_id"], sender["id"]);
    }

    #[tokio::test]
    async fn receiver_caps_and_transportfile_and_auto_rules() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(
            dir.path().join("domain_def.json"),
            r#"{"id":"3310f209-9351-47c0-b9a2-14c59b6a4c23","label":"Red","description":"","tags":{}}"#,
        )
        .unwrap();
        let (node, applied) = node_with(vec![video_flow()], vec![dir.path().to_path_buf()]);
        let app = router(node.clone());

        let receivers = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/node/v1.3/receivers")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        let receivers = body_json(receivers).await;
        let receiver = &receivers.as_array().unwrap()[0];
        assert_eq!(receiver["transport"], "urn:x-nmos:transport:mxl");
        assert_eq!(receiver["interface_bindings"], serde_json::json!([]));
        assert_eq!(receiver["format"], "urn:x-nmos:format:audio");
        assert!(!receiver["caps"]["constraint_sets"]
            .as_array()
            .unwrap()
            .is_empty());
        assert_eq!(receiver["caps"]["media_types"][0], "audio/float32");
        assert_eq!(receiver["caps"]["version"], "0:0");
        let receiver_id = receiver["id"].as_str().unwrap().to_string();

        let index = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri(format!("/connection/v1.2/single/receivers/{receiver_id}"))
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(index.status(), StatusCode::OK);
        let index = body_json(index).await;
        assert!(index
            .as_array()
            .unwrap()
            .iter()
            .any(|item| item == "transporttype/"));

        let transport = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri(format!(
                        "/connection/v1.2/single/receivers/{receiver_id}/transporttype"
                    ))
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(transport.status(), StatusCode::OK);
        assert_eq!(
            body_json(transport).await.as_str().unwrap(),
            "urn:x-nmos:transport:mxl"
        );

        let bulk = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/connection/v1.2/bulk/receivers")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(bulk.status(), StatusCode::METHOD_NOT_ALLOWED);

        let constraints = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri(format!(
                        "/connection/v1.2/single/receivers/{receiver_id}/constraints"
                    ))
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        let constraints = body_json(constraints).await;
        let text = constraints.to_string();
        assert!(!text.contains("auto"));
        assert!(text.contains("3310f209-9351-47c0-b9a2-14c59b6a4c23"));

        let rejected = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("PATCH")
                    .uri(format!(
                        "/connection/v1.2/single/receivers/{receiver_id}/staged"
                    ))
                    .header("content-type", "application/json")
                    .body(Body::from(
                        r#"{"transport_params":[{"mxl_flow_id":"auto"}]}"#,
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(rejected.status(), StatusCode::BAD_REQUEST);

        let staged = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("PATCH")
                    .uri(format!(
                        "/connection/v1.2/single/receivers/{receiver_id}/staged"
                    ))
                    .header("content-type", "application/json")
                    .body(Body::from(r#"{"master_enable":false}"#))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(staged.status(), StatusCode::OK);
        let staged = body_json(staged).await;
        assert!(staged.get("transport_file").is_some());
        assert!(applied.lock().unwrap().is_empty());

        let senders = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/node/v1.3/senders")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        let senders = body_json(senders).await;
        let sender_id = senders[0]["id"].as_str().unwrap().to_string();

        let missing = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri(format!(
                        "/connection/v1.2/single/senders/{sender_id}/transportfile"
                    ))
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(missing.status(), StatusCode::NOT_FOUND);

        let activated = app
            .oneshot(
                Request::builder()
                    .method("PATCH")
                    .uri(format!("/connection/v1.2/single/senders/{sender_id}/staged"))
                    .header("content-type", "application/json")
                    .body(Body::from(
                        r#"{"master_enable":true,"activation":{"mode":"activate_immediate"},"transport_params":[{"mxl_domain_id":"auto","mxl_flow_id":"auto"}]}"#,
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(activated.status(), StatusCode::OK);

        let active = router(node)
            .oneshot(
                Request::builder()
                    .uri(format!(
                        "/connection/v1.2/single/senders/{sender_id}/active"
                    ))
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        let active = body_json(active).await;
        let flow = active["transport_params"][0]["mxl_flow_id"]
            .as_str()
            .unwrap();
        let domain = active["transport_params"][0]["mxl_domain_id"]
            .as_str()
            .unwrap();
        assert_ne!(flow, "auto");
        assert_ne!(domain, "auto");
        Uuid::parse_str(flow).unwrap();
        assert_eq!(domain, "3310f209-9351-47c0-b9a2-14c59b6a4c23");
        assert!(active["master_enable"].as_bool().unwrap());

        let commands = applied.lock().unwrap().clone();
        assert_eq!(commands.len(), 1);
        assert!(commands[0].master_enable);
        assert_eq!(commands[0].mxl_flow_id, flow);
        assert_eq!(commands[0].domain_path, dir.path().display().to_string());
        assert_eq!(commands[0].kind, EndpointKind::VideoSender);
    }

    const DOMAIN: &str = "3310f209-9351-47c0-b9a2-14c59b6a4c23";

    fn domain_dir() -> tempfile::TempDir {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(
            dir.path().join("domain_def.json"),
            format!(r#"{{"id":"{DOMAIN}","label":"Red","description":"","tags":{{}}}}"#),
        )
        .unwrap();
        dir
    }

    async fn call(app: &Router, method: &str, uri: &str, body: &str) -> (u16, Value) {
        let request = Request::builder()
            .method(method)
            .uri(uri)
            .header("content-type", "application/json")
            .body(Body::from(body.to_string()))
            .unwrap();
        let response = app.clone().oneshot(request).await.unwrap();
        (response.status().as_u16(), body_json(response).await)
    }

    #[tokio::test]
    async fn a_sender_takes_null_ids_as_its_own_ids() {
        let dir = domain_dir();
        let own = "5a1b0000-0000-4000-8000-0000000000fa";
        let mut flow = video_flow();
        flow.running = true;
        for (key, value) in [("domain", dir.path().to_str().unwrap()), ("flow_id", own)] {
            flow.blocks[0]
                .properties
                .insert(key.to_string(), PropertyValue::String(value.to_string()));
        }
        let (node, applied) = node_with(vec![flow], vec![dir.path().to_path_buf()]);
        let app = mounted(node);
        let (_, senders) = call(&app, "GET", "/x-nmos/node/v1.3/senders", "").await;
        let sender = format!(
            "/x-nmos/connection/v1.2/single/senders/{}",
            senders[0]["id"].as_str().unwrap()
        );
        for enable in [true, false] {
            let body = format!(
                r#"{{"master_enable":{enable},"activation":{{"mode":"activate_immediate"}},"transport_params":[{{"mxl_domain_id":null,"mxl_flow_id":null}}]}}"#
            );
            let (status, answer) = call(&app, "PATCH", &format!("{sender}/staged"), &body).await;
            assert_eq!(status, 200, "{answer}");
            let (_, active) = call(&app, "GET", &format!("{sender}/active"), "").await;
            assert_eq!(active["master_enable"], enable);
            assert_eq!(active["transport_params"][0]["mxl_domain_id"], DOMAIN);
            assert_eq!(active["transport_params"][0]["mxl_flow_id"], own);
            assert_eq!(
                applied.lock().unwrap().last().unwrap().master_enable,
                enable
            );
        }
    }

    #[tokio::test]
    async fn a_sender_may_only_use_the_own_output_domain() {
        let (own, other) = (tempfile::tempdir().unwrap(), domain_dir());
        let own_id = "0d0d0d0d-0000-4000-8000-000000000001";
        let mut flow = video_flow();
        flow.running = true;
        for (key, value) in [
            ("domain", other.path().to_str().unwrap()),
            ("flow_id", "5a1b0000-0000-4000-8000-0000000000fa"),
        ] {
            flow.blocks[0]
                .properties
                .insert(key.to_string(), PropertyValue::String(value.to_string()));
        }
        let (_, applied) = node_with(vec![], vec![]);
        let seen = applied.clone();
        let snapshot: SnapshotFn = Arc::new(move || {
            let flow = flow.clone();
            Box::pin(async move { vec![flow] })
        });
        let apply: ApplyFn = Arc::new(move |command| {
            seen.lock().unwrap().push(command);
            Box::pin(async { Ok(()) })
        });
        let mut settings = NmosSettings::disabled();
        settings.host = Some("192.0.2.10".to_string());
        settings.domain_paths = vec![other.path().to_path_buf()];
        settings.output_domain_dir = Some(own.path().to_path_buf());
        settings.output_domain_id = Some(Uuid::parse_str(own_id).unwrap());
        prepare_output_domain(&settings).unwrap();
        let app = mounted(NmosNode::new(settings, snapshot, apply));

        let base = "/x-nmos/connection/v1.2/single";
        let (_, senders) = call(&app, "GET", "/x-nmos/node/v1.3/senders", "").await;
        let sender = format!("{base}/senders/{}", senders[0]["id"].as_str().unwrap());
        let (_, constraints) = call(&app, "GET", &format!("{sender}/constraints"), "").await;
        assert_eq!(
            constraints[0]["mxl_domain_id"]["enum"],
            serde_json::json!([own_id])
        );
        let (_, receivers) = call(&app, "GET", "/x-nmos/node/v1.3/receivers", "").await;
        let receiver = format!("{base}/receivers/{}", receivers[0]["id"].as_str().unwrap());
        let (_, constraints) = call(&app, "GET", &format!("{receiver}/constraints"), "").await;
        assert!(constraints.to_string().contains(DOMAIN));

        let immediate = |enable: bool, params: &str| {
            format!(
                r#"{{"master_enable":{enable},"activation":{{"mode":"activate_immediate"}}{params}}}"#
            )
        };
        let foreign = format!(r#","transport_params":[{{"mxl_domain_id":"{DOMAIN}"}}]"#);
        let staged = format!("{sender}/staged");
        // The block names the other domain: "on" as it is gives an error, "off" works.
        for body in [immediate(true, &foreign), immediate(true, "")] {
            let (status, answer) = call(&app, "PATCH", &staged, &body).await;
            assert_eq!(status, 400, "{answer}");
        }
        assert!(applied.lock().unwrap().is_empty());
        let (status, _) = call(&app, "PATCH", &staged, &immediate(false, "")).await;
        assert_eq!(status, 200);
        assert!(!applied.lock().unwrap().last().unwrap().master_enable);
        for id in ["null", r#""auto""#] {
            let own_params = format!(r#","transport_params":[{{"mxl_domain_id":{id}}}]"#);
            let (status, answer) =
                call(&app, "PATCH", &staged, &immediate(true, &own_params)).await;
            assert_eq!(status, 200, "{answer}");
            let command = applied.lock().unwrap().last().unwrap().clone();
            assert_eq!(command.domain_path, own.path().display().to_string());
        }
    }

    #[tokio::test]
    async fn off_for_a_sender_of_a_stopped_flow_is_not_lost() {
        let dir = domain_dir();
        let mut flow = video_flow();
        flow.blocks[0].properties.insert(
            "flow_id".to_string(),
            PropertyValue::String("5a1b0000-0000-4000-8000-0000000000fa".to_string()),
        );
        let (node, applied) = node_with(vec![flow], vec![dir.path().to_path_buf()]);
        let app = mounted(node);
        let (_, senders) = call(&app, "GET", "/x-nmos/node/v1.3/senders", "").await;
        let staged = format!(
            "/x-nmos/connection/v1.2/single/senders/{}/staged",
            senders[0]["id"].as_str().unwrap()
        );
        for enable in [false, true, false, false] {
            let body = format!(
                r#"{{"master_enable":{enable},"activation":{{"mode":"activate_immediate"}}}}"#
            );
            let (status, _) = call(&app, "PATCH", &staged, &body).await;
            assert_eq!(status, 200);
            assert_eq!(
                applied.lock().unwrap().last().unwrap().master_enable,
                enable
            );
            let (_, senders) = call(&app, "GET", "/x-nmos/node/v1.3/senders", "").await;
            assert_eq!(senders[0]["subscription"]["active"], enable);
        }
        assert_eq!(applied.lock().unwrap().len(), 4);
    }

    /// Also with "//" in the path: a control href ends with "/", and some
    /// controllers add "/single/...".
    #[tokio::test]
    async fn a_refused_patch_changes_nothing() {
        let dir = domain_dir();
        let (node, applied) = node_with(vec![video_flow()], vec![dir.path().to_path_buf()]);
        let app = mounted(node);
        let foreign = "00000000-0000-4000-8000-000000000001";
        for kind in ["senders", "receivers"] {
            let (_, list) = call(&app, "GET", &format!("/x-nmos/node/v1.3/{kind}"), "").await;
            let id = list[0]["id"].as_str().unwrap();
            let base = format!("/x-nmos/connection/v1.2/single/{kind}/{id}");
            let (_, staged) = call(&app, "GET", &format!("{base}/staged"), "").await;
            let (_, active) = call(&app, "GET", &format!("{base}/active"), "").await;
            for activation in [
                "",
                r#","activation":{"mode":"activate_immediate"}"#,
                r#","activation":{"mode":"activate_scheduled_relative","requested_time":"1:0"}"#,
            ] {
                for params in [
                    format!(r#"{{"mxl_domain_id":"{foreign}"}}"#),
                    r#"{"mxl_flow_id":"no-uuid"}"#.to_string(),
                    r#""text""#.to_string(),
                ] {
                    let body = format!(
                        r#"{{"master_enable":true,"transport_params":[{params}]{activation}}}"#
                    );
                    for path in [
                        format!("{base}/staged"),
                        format!("/x-nmos/connection/v1.2//single/{kind}/{id}/staged"),
                    ] {
                        let (status, answer) = call(&app, "PATCH", &path, &body).await;
                        assert_eq!(status, 400, "{path} {body}: {answer}");
                    }
                    let bulk = format!(r#"[{{"id":"{id}","params":{body}}}]"#);
                    for path in [
                        format!("/x-nmos/connection/v1.2/bulk/{kind}"),
                        format!("/x-nmos/connection/v1.2//bulk/{kind}"),
                    ] {
                        let (_, answer) = call(&app, "POST", &path, &bulk).await;
                        assert_eq!(answer[0]["code"], 400, "{path} {bulk}");
                    }
                }
            }
            // A receiver without a flow id cannot be switched on.
            if kind == "receivers" {
                let body = r#"{"master_enable":true,"activation":{"mode":"activate_immediate"},"transport_params":[{"mxl_domain_id":null,"mxl_flow_id":null}]}"#;
                let (status, _) = call(&app, "PATCH", &format!("{base}/staged"), body).await;
                assert_eq!(status, 400);
            }
            let (_, now) = call(&app, "GET", &format!("{base}/staged"), "").await;
            assert_eq!(now, staged);
            let (_, now) = call(&app, "GET", &format!("{base}/active"), "").await;
            assert_eq!(now, active);
        }
        assert!(applied.lock().unwrap().is_empty());
    }

    #[tokio::test]
    async fn api_root_and_cors_preflight() {
        let (node, _) = node_with(vec![video_flow()], Vec::new());
        let app = mounted(node);

        let root = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/x-nmos")
                    .header("origin", "null")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(root.status(), StatusCode::OK);
        assert_eq!(
            root.headers()
                .get("access-control-allow-origin")
                .and_then(|value| value.to_str().ok()),
            Some("*")
        );
        let root = body_json(root).await;
        let names: Vec<&str> = root
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|item| item.as_str())
            .collect();
        assert!(names.contains(&"node/"));
        assert!(names.contains(&"connection/"));

        let slashed = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/x-nmos/")
                    .header("origin", "null")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(slashed.status(), StatusCode::OK);
        assert_eq!(body_json(slashed).await, root);

        let options = app
            .oneshot(
                Request::builder()
                    .method("OPTIONS")
                    .uri("/x-nmos/node/v1.3/receivers/679a32d1-54d0-5f3c-a771-5a08c66d8d76/target")
                    .header("origin", "null")
                    .header("access-control-request-method", "PUT")
                    .header("access-control-request-headers", "Content-Type")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(options.status(), StatusCode::OK);
        let allow_methods = options
            .headers()
            .get("access-control-allow-methods")
            .and_then(|value| value.to_str().ok())
            .unwrap_or("");
        assert!(allow_methods
            .split(',')
            .any(|method| method.trim() == "PUT"));
        assert!(allow_methods
            .split(',')
            .any(|method| method.trim() == "GET"));
        let allow_headers = options
            .headers()
            .get("access-control-allow-headers")
            .and_then(|value| value.to_str().ok())
            .unwrap_or("")
            .to_ascii_lowercase();
        assert!(allow_headers
            .split(',')
            .any(|name| name.trim() == "content-type"));
    }

    #[tokio::test]
    async fn shutdown_unregisters_the_node_and_removes_its_domain() {
        use std::sync::atomic::{AtomicBool, Ordering};
        let deleted = Arc::new(AtomicBool::new(false));
        let flag = deleted.clone();
        let registry = Router::new()
            .route(
                "/x-nmos/registration/v1.3/resource",
                post(|| async { StatusCode::CREATED }),
            )
            .route(
                "/x-nmos/registration/v1.3/resource/nodes/{id}",
                delete(move || {
                    let flag = flag.clone();
                    async move {
                        flag.store(true, Ordering::SeqCst);
                        StatusCode::NO_CONTENT
                    }
                }),
            )
            .route(
                "/x-nmos/registration/v1.3/health/nodes/{id}",
                post(|| async { StatusCode::OK }),
            );
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = listener.local_addr().unwrap().port();
        tokio::spawn(async move {
            axum::serve(listener, registry).await.unwrap();
        });

        let root = tempfile::tempdir().unwrap();
        let output = root.path().join("instance");
        let settings = NmosSettings {
            enabled: true,
            dns_sd: false,
            registry: Some(format!("http://127.0.0.1:{port}")),
            output_domain_dir: Some(output.clone()),
            output_domain_id: Some(
                Uuid::parse_str("3310f209-9351-47c0-b9a2-14c59b6a4c23").unwrap(),
            ),
            cleanup_on_exit: true,
            host: Some("192.0.2.10".to_string()),
            domain_paths: Vec::new(),
            scan_path: root.path().to_path_buf(),
            ..NmosSettings::default()
        };
        prepare_output_domain(&settings).unwrap();

        let snapshot: crate::nmos::node::SnapshotFn = Arc::new(|| Box::pin(async { Vec::new() }));
        let apply: crate::nmos::node::ApplyFn = Arc::new(|_| Box::pin(async { Ok(()) }));
        let node = NmosNode::new(settings, snapshot, apply);
        start(node.clone());
        let ready = tokio::time::timeout(std::time::Duration::from_secs(3), async {
            loop {
                if node.is_registered() {
                    break;
                }
                tokio::time::sleep(std::time::Duration::from_millis(50)).await;
            }
        })
        .await;
        assert!(ready.is_ok(), "node did not register");
        shutdown(&node).await;
        assert!(deleted.load(Ordering::SeqCst));
        assert!(!output.exists());
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn heartbeat_404_registers_the_node_and_resources_again() {
        use std::sync::atomic::{AtomicBool, Ordering};
        // Fake registry: knows the node after a node POST, answers the
        // heartbeat with 404 while it does not know the node.
        let known = Arc::new(AtomicBool::new(false));
        let posted: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
        let (known_post, posted_post) = (known.clone(), posted.clone());
        let known_beat = known.clone();
        let registry = Router::new()
            .route(
                "/x-nmos/registration/v1.3/resource",
                post(move |body: String| {
                    let (known, posted) = (known_post.clone(), posted_post.clone());
                    async move {
                        let body: Value = serde_json::from_str(&body).unwrap_or_default();
                        let typ = body["type"].as_str().unwrap_or("?").to_string();
                        if typ == "node" {
                            known.store(true, Ordering::SeqCst);
                        }
                        posted.lock().unwrap().push(typ);
                        StatusCode::CREATED
                    }
                }),
            )
            .route(
                "/x-nmos/registration/v1.3/resource/{typ}/{id}",
                delete(|| async { StatusCode::NO_CONTENT }),
            )
            .route(
                "/x-nmos/registration/v1.3/health/nodes/{id}",
                post(move || {
                    let known = known_beat.clone();
                    async move {
                        if known.load(Ordering::SeqCst) {
                            StatusCode::OK
                        } else {
                            StatusCode::NOT_FOUND
                        }
                    }
                }),
            );
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = listener.local_addr().unwrap().port();
        tokio::spawn(async move {
            axum::serve(listener, registry).await.unwrap();
        });

        let dir = tempfile::tempdir().unwrap();
        std::fs::write(
            dir.path().join("domain_def.json"),
            r#"{"id":"3310f209-9351-47c0-b9a2-14c59b6a4c23","label":"Red","description":"","tags":{}}"#,
        )
        .unwrap();
        let mut settings = NmosSettings::disabled();
        settings.enabled = true;
        settings.dns_sd = false;
        settings.heartbeat_secs = 1;
        settings.registry = Some(format!("http://127.0.0.1:{port}"));
        settings.node_id = Some(Uuid::parse_str("11111111-1111-4111-8111-111111111111").unwrap());
        settings.domain_paths = vec![dir.path().to_path_buf()];
        settings.scan_path = dir.path().to_path_buf();
        settings.host = Some("192.0.2.10".to_string());
        let flow = video_flow();
        let snapshot: SnapshotFn = Arc::new(move || {
            let flow = flow.clone();
            Box::pin(async move { vec![flow] })
        });
        let apply: ApplyFn = Arc::new(|_| Box::pin(async { Ok(()) }));
        let node = NmosNode::new(settings, snapshot, apply);

        let all = ["node", "device", "source", "flow", "sender", "receiver"];
        let wait_for_all = |posted: Arc<Mutex<Vec<String>>>, node: NmosNode| async move {
            tokio::time::timeout(std::time::Duration::from_secs(20), async {
                loop {
                    let done = {
                        let posted = posted.lock().unwrap();
                        all.iter().all(|typ| posted.iter().any(|p| p == typ))
                    };
                    if done && node.is_registered() {
                        break;
                    }
                    tokio::time::sleep(std::time::Duration::from_millis(50)).await;
                }
            })
            .await
            .is_ok()
        };

        start(node.clone());
        assert!(
            wait_for_all(posted.clone(), node.clone()).await,
            "first registration did not complete: {:?}",
            posted.lock().unwrap()
        );

        // Registry restarts and comes back empty.
        posted.lock().unwrap().clear();
        known.store(false, Ordering::SeqCst);

        assert!(
            wait_for_all(posted.clone(), node.clone()).await,
            "node did not register again after heartbeat 404: {:?}",
            posted.lock().unwrap()
        );
        assert_eq!(posted.lock().unwrap()[0], "node");
        shutdown(&node).await;
    }
}
