# Connecting MXL flows with NMOS

> **Code is the source of truth.** This guide describes intended behaviour and may have drifted from the current implementation. When in doubt, read the code.

Strom is an NMOS **Node** for [BCP-007-03](https://specs.amwa.tv/bcp-007-03/releases/v1.0.0/docs/NMOS-With-MXL.html). It serves IS-04 v1.3 and IS-05 v1.2 on the same port as the web UI. It does not run a registry. Use a separate IS-04 registry, for example [nmos-cpp](https://github.com/sony/nmos-cpp)'s registry.

A controller discovers MXL senders and receivers through the registry, then connects them with `mxl_domain_id` and `mxl_flow_id`. There is no SDP.

## What gets advertised

One Node per Strom process. Each flow that contains MXL blocks is one Device.

| Block | NMOS resources |
|---|---|
| MXL Video Output, MXL Audio Output | Source, Flow, Sender (`urn:x-nmos:transport:mxl`) |
| MXL Video Input, MXL Audio Input | Receiver |

The domain id is the UUID in `domain_def.json`, not the mount path. Example:

```json
{
  "id": "3310f209-9351-47c0-b9a2-14c59b6a4c23",
  "label": "Red Studio",
  "description": "MXL domain",
  "tags": {}
}
```

Place that file in the domain directory (the default path is `/dev/shm/mxl`).

## Configuration

In `.strom.toml`:

```toml
[nmos]
enabled = true
registry = "http://192.0.2.10:3210"
# host = "192.0.2.10"          # address controllers use to reach this node
# domains = ["/dev/shm/mxl"]   # directories that contain domain_def.json
# label = "Strom"
```

Or environment variables. The platform names are `NMOS_SEED`, `NMOS_LABEL`, `NMOS_TAGS`, `NMOS_DNS_SD`, `NMOS_REGISTRY_ADDRESS`, `NMOS_REGISTRY_PORT`, `NMOS_QUERY_ADDRESS`, `NMOS_QUERY_PORT`, `NMOS_HOST_ADDRESS`, `MXL_DOMAIN_SCAN_PATH`, `MXL_OUTPUT_DOMAIN_DIR`, and `MXL_OUTPUT_DOMAIN_ID`. Older names still work: `STROM_NMOS_ENABLED`, `STROM_NMOS_REGISTRY` (full URL), `STROM_NMOS_HOST`, `STROM_NMOS_LABEL`, `STROM_NMOS_DOMAINS`. `NMOS_DNS_SD` defaults to false.

`enabled = false` still serves `/x-nmos` but does not advertise or register. The Node API is not behind Strom's API key; that is how NMOS controllers reach it. Do not expose the Strom port on an untrusted network without a firewall.

Docker usually blocks mDNS. Set `registry` explicitly. `--network host` is what makes mDNS discovery of the registry work.

If the registry answers a heartbeat with 404, for example after it restarted empty, Strom registers the node and all its resources again. Other heartbeat failures move to the next registry when more than one is known (configured or found by mDNS).

## Activation

An immediate IS-05 activation with `master_enable: true` writes the domain path and flow id onto the block and starts that Strom flow. Changing the connection restarts the whole flow, including anything else in it.

`master_enable: false` on a sender switches off only this MXL output. The writer is closed and the MXL flow goes from the disk; the other outputs and inputs of the Strom flow go on. `true` opens the same flow id again. The conversion in front of the output keeps running and its result is dropped. The state is the block property `nmos_enabled` in `flows.json`: it survives a restart and a stop of the Strom flow, also when it was sent while the flow was stopped. Only NMOS changes it. `true` starts a stopped Strom flow.

When a switch fails, the answer is an error and the output keeps the state it had; send the request again. A switch that takes longer than 10 s counts as failed too, but it can still finish later; send the request again then as well.

Measured with two video outputs behind one `tee` and an audio output:

| Format | History | Other video output late by | First grain after the request |
|---|---|---|---|
| 1080p50 | 0.2 s and 1 s | up to 2 frames | 0.2 to 0.3 s |
| 2160p50 | 0.2 s | up to 3 frames | 0.3 s |
| 2160p50 | 1 s | up to 2 frames | 0.6 to 0.7 s |

Without a switch it is up to 2 or 3 frames late too. Up to 8 frames wait in front of each video output, so that slow first writes to a new flow do not hold up the others. This needs up to 133 MB for each 2160p output (UYVY), but only while the output is behind.

`master_enable: false` on a receiver stops the whole Strom flow.

Senders accept `auto` for both parameters. With `MXL_OUTPUT_DOMAIN_DIR` set, a sender can use only that domain, and `auto` selects it. Otherwise, with one visible domain, `auto` selects it. For a sender `null` means the same as `auto`: `/active` shows its own ids. Receivers accept `auto` for the domain only, and reject `auto` for the flow id. A receiver takes `null`, but it cannot be switched on without a flow id.

A domain that is not in `/constraints`, a value that is no UUID and a scheduled activation are refused with 400, also when they are only staged and in a bulk request. `/staged` and `/active` stay as they were. Strom checks no flow id against a list: any UUID is taken.

## When a source goes away

An MXL input waits. When it got nothing for one second, or `mxlsrc` ended with an error (for example a grain with the "invalid" flag), Strom looks four times a second for the flow, and opens it again when its newest grain or sample is at most 500 ms old. It looks in the domain directory first, then in the other directories next to it with the same domain id (a mirror carries the id of its origin). If an attempt brings nothing, the pause before the next one doubles, up to 2 s, or up to 30 s when the elements behind the input refuse the data. `strom_mxl_input_reopens_total` counts the attempts that brought data again. An input that only waits for an element behind it is left alone. A source whose newest grain is more than 500 ms away from TAI, for example a delayed one, is not opened again. This needs `CLOCK_TAI`, so it works on Linux only.

A source that comes back with another format is a different matter. An MXL output cannot change the format of its flow, so with a direct link from input to output the output stops, and the Strom flow has to be restarted. A Video Format block with a fixed resolution between the two converts the new size (not a new frame rate).

While the source is away, an MXL output that is fed only by this input writes nothing. A mixer or compositor goes on and can repeat the last picture.

## Check the live node

```bash
curl -s http://127.0.0.1:8080/x-nmos/node/v1.3/senders | head
curl -s http://127.0.0.1:8080/x-nmos/connection/v1.2/single/senders/<id>/active
```

`active.transport_params[0]` should show UUIDs, not `auto`, after a successful activation. `master_enable` is true only while that flow is running and the sender is not switched off.
