# Media function contract: conformance

How this fork of Strom meets the media function contract. It covers what the fork adds (platform API, NMOS, MXL) and what upstream Strom brings. "Tested" was measured with a running container, "code" was only read, "not checked" is open.

| Id (MF-) | State | Note |
|---|---|---|
| CFG-1, 2, 4, 5 | met (code) | Environment, then `.strom.toml`, then default. An invalid value exits with 78 and names the setting, also for yes/no values and the log level (unit test). Table in [SPECIFICATION.md](../SPECIFICATION.md) |
| CFG-3, 7 | not checked | |
| CFG-6 | met (unit test) | Standard names work for NMOS, MXL, the port, the state directory (`STATE_DIR`, older `CONFIG_DIR`) and the API token (`API_TOKEN`, older `STROM_API_KEY`) |
| CFG-8 | gap | Starts without internet. Registry calls go through `HTTP_PROXY` if it is set without `NO_PROXY`; put the registry address in `NO_PROXY` |
| CFG-9 | met (code) | Ids, labels of the node, address and port come from the environment only |
| MXL-1 | gap | Scan with mirrors and later domains works. Two directories with one id: the inputs take the live one (tested), the IS-05 domain list shows only one of them |
| MXL-2, 3 | met (tested) | Another id in the output directory: error and exit 78, nothing is overwritten |
| MXL-4 | met (tested) | With `MXL_OUTPUT_DOMAIN_DIR` set, an output to another domain does not start and IS-05 refuses it. Without that setting any domain is allowed |
| MXL-5 | met (unit test) | `options.json` and `domain_def.json` are written once |
| MXL-6 | met (tested) | Private IPC namespace |
| MXL-7 | met (tested) | `video/v210`, `audio/float32`. No key, no ancillary data |
| MXL-8 | gap | `mxlsink` refuses another format while it runs. After an edit and a restart, a fixed `flow_id` can carry another format |
| MXL-9 | met (code) | `MXL_HISTORY_DURATION_NS`, 200 ms |
| MXL-10 | gap | The flows depend on what the operator builds. No table of the memory needed |
| MXL-11 | not checked | Commit size hint against the real commits |
| MXL-12 | met (tested) | See [NMOS_MXL.md](NMOS_MXL.md), "When a source goes away". Not when the source returns with another format, nor when it is more than 500 ms away from TAI. A mixer can repeat the last picture |
| MXL-13 | gap | Tolerated, but only `strom_mxl_input_reopens_total` counts, for all inputs together. `mxlsrc` does not tell how many grains or samples it missed |
| MXL-14 | not checked | |
| MXL-15, 17 | met (code) | Pinned commit in the `Dockerfile`, image label `io.dmf.mxl.revision` |
| MXL-16 | gap | Built with MXL v1.1.0 (8f3f1096). Reads flows of 218ddaa (tested); the memory layout is the same |
| MXL-18 | met (tested) | `mxlsink` runs the MXL clean-up in its domain, which is the own one, see MXL-4 |
| TIM-1, 2 | gap | The clock of a flow is a choice in its settings (default: monotonic). Not measured against TAI |
| TIM-3 | gap | A badly set clock is logged at start. No metric, not in `/readyz` |
| TIM-4 | not checked | |
| TIM-5 | gap | Depends on the flow. One measured value in [HARDWARE_REQUIREMENTS.md](HARDWARE_REQUIREMENTS.md) |
| NMOS-1, 2 | met (tested) | |
| NMOS-3, 4, 5, 6, 7 | met (unit test, code) | Ids come from the seed, the Strom flow id and the block id |
| NMOS-8, 10 | gap | The group hint is a block property and empty by default. Default labels are the same for all blocks of one kind; two senders with one label give a warning in the log |
| NMOS-9 | met (code) | Label = name of the block |
| NMOS-11 | gap | Sent with the next heartbeat (up to 5 s). No warning in the UI |
| NMOS-12 | documented | Ports come from operator state: they can be connected live, not planned before the start |
| NMOS-13, 14 | met (code) | |
| NMOS-15 | met (unit test) | Registers again after the registry came back empty |
| NMOS-16, 17 | met (unit test) | ICE and SRT addresses are block settings |
| NMOS-18, 25 | does not apply | |
| NMOS-19 | gap | IS-05 shows the active domain and flow. The IS-04 flow always says 1920x1080p50 or two channels |
| NMOS-20 | met (unit test) | `sr-ctrl` control on each device |
| NMOS-21 | gap | Senders: only this output goes off and on, the others go on (tested). Receivers: `false` stops the whole Strom flow, also its other ports |
| NMOS-22 | gap | After an activation, a later edit of the block in the UI is not shown in IS-05 |
| NMOS-23 | gap | An unknown domain id is refused with the reason. An unknown flow is accepted |
| NMOS-24 | gap | Domain and flow survive a restart, `sender_id` does not |
| NMOS-26 | met (code) | Scheduled activation is refused with 400 |
| NMOS-27 | not checked | |
| NET-1 | met | One port for everything. Block ports (SRT, WHIP, RTP) are block settings or come from `STROM_PORTS` |
| NET-2 to 8 | not checked | |
| HLT-1 | met (tested) | |
| HLT-2 | gap | 503 until the first registration, 200 afterwards also without a registry; the body and `strom_nmos_registered` show the loss. Not checked: whether the output flows exist |
| HLT-3 | met (code) | |
| HLT-4 | gap | About 1200 open connections that send nothing take `/livez` away (`nofile` 1024) until they close |
| HLT-5 | gap | `/livez` answers only after GStreamer has read its plugins. Seen: 100 s on a slow disk with an empty cache |
| HLT-6 | met (tested: 78, 143) | 75 by code |
| SHD-1, 4 | met (tested) | Media, DELETE, own domain, exit 143. Also with an element that takes no data behind an MXL input. A flow that cannot stop takes the whole time-out: then no DELETE and no clean-up |
| SHD-2 | met (tested) | Only `MXL_OUTPUT_DOMAIN_DIR` with the own id, without another domain inside and without an active writer. An instance without a running flow holds no writer lock: its domain is removed by the one that stops, and made again before its next flow starts (tested). With two overlapping instances the one that stops still removes their common NMOS node; the other registers again after about 7 s |
| SHD-3, 5, 6 | not checked | |
| STA-1, 3, 4 | met (code) | `flows.json`, `blocks.json` in `CONFIG_DIR` |
| STA-2 | not checked | |
| STA-5 | gap | `flows.json`: rename without sync. `blocks.json` is written in place |
| STA-6 | gap | Blocks keep the absolute path of their domain |
| STA-7 to 11, 13 | not checked | |
| STA-12 | gap | Flows that were running start again |
| EXP-1 to 4 | met (code) | Import replaces all flows and stops running ones. Secrets are never exported |
| EXP-5 | not checked | |
| API-1, 5 | gap | OpenAPI document, but most paths are `/api/...` without a version. The version is in the API |
| API-2, 3 | not checked | |
| API-4 | met (unit test) | `API_TOKEN` or `STROM_API_KEY` |
| OBS-1, 2, 11 | met (tested) | |
| OBS-3, 4 | met (code) | |
| OBS-5, 6, 7, 8 | gap | No version, timing, scheduling or per-port loss metric |
| OBS-9, 10 | not checked | |
| PRV-1 to 8 | gap | Previews are WHEP outputs that the operator builds. No shared media server |
| WID-1 | met | No widgets: `/widgets` is an empty list, `/widget/<id>` is 404 |
| WID-2 to 12 | does not apply | |
| TAL-1 to 7 | gap | No TSL, although Strom has a vision mixer |
| SEC-1, 2 | met (tested) | uid 1000, also another uid, `--cap-drop ALL`, no new privileges |
| SEC-3, 4, 5 | not checked | |
| RES-1, 6 | gap | One measured line in [HARDWARE_REQUIREMENTS.md](HARDWARE_REQUIREMENTS.md) |
| RES-2 to 5 | not checked | |
| RT-1 to 5 | not checked | `realtime` is a flow setting and off by default |
| GPU-1 to 3 | not checked | |
| CLS-1 to 6 | does not apply or not checked | |
| CON-1 to 4, PLT-1 to 11 | does not apply | Rules about this table and for the platform |
| REL-1 to 4 | met (code) | |
| REL-5 | gap | Unit tests cover deregistration and ids, not the whole container |
| REL-6 | met (code) | [THIRD_PARTY_LICENSES.md](../THIRD_PARTY_LICENSES.md), made by `docker/third-party.sh`; licence texts in the image |
| REL-7 | met for what the fork adds | |
| REL-8, 9 | not checked | |
