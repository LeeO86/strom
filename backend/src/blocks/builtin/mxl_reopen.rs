//! Opens an MXL input again when its flow was replaced.
//!
//! `mxlsrc` keeps the flow it opened first. When the writer removes the flow
//! and makes it again under the same id, `mxlsrc` waits on the old files for
//! ever. A grain with the "invalid" flag ends its streaming task for good. In
//! both cases the element has to go through READY once. This module watches
//! the output of `mxlsrc` and does that, but only when a live flow is there:
//! one whose newest grain or sample is recent.

use gstreamer as gst;
use gstreamer::prelude::*;
use std::os::raw::c_int;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};
use tracing::{info, warn};
use uuid::Uuid;

const POLL: Duration = Duration::from_millis(250);
/// No buffer for this long means that the opened flow is dead.
const SILENT_AFTER: Duration = Duration::from_secs(1);
/// A flow is live when its newest grain is at most this old.
const LIVE_NS: i128 = 500_000_000;
/// Longest pause between two attempts that bring no picture or sound.
const MAX_PAUSE: Duration = Duration::from_secs(2);

/// What the pad probe tells the watch thread.
#[derive(Default)]
struct Output {
    buffers: AtomicU64,
    ended: AtomicBool,
}

/// Watch `src` (an `mxlsrc` that reads `flow_id` in `domain`) until it is dropped.
pub(super) fn watch(src: &gst::Element, domain: &str, flow_id: &str) {
    let (Ok(flow_id), Some(pad)) = (Uuid::parse_str(flow_id.trim()), src.static_pad("src")) else {
        return;
    };
    let output = Arc::new(Output::default());
    let probed = output.clone();
    pad.add_probe(
        gst::PadProbeType::BUFFER | gst::PadProbeType::EVENT_DOWNSTREAM,
        move |_, info| {
            if info
                .event()
                .is_some_and(|e| e.type_() == gst::EventType::Eos)
            {
                // mxlsrc sends EOS only after an error. Downstream must not end:
                // the input goes on when the flow is opened again.
                probed.ended.store(true, Ordering::Relaxed);
                return gst::PadProbeReturn::Drop;
            }
            if info.buffer().is_some() {
                probed.buffers.fetch_add(1, Ordering::Relaxed);
            }
            gst::PadProbeReturn::Ok
        },
    );

    let weak = src.downgrade();
    let domain = PathBuf::from(domain);
    let spawned = std::thread::Builder::new()
        .name("mxl-reopen".to_string())
        .spawn(move || watch_loop(&weak, &output, domain, flow_id));
    if let Err(err) = spawned {
        warn!("MXL input {}: no reopen watch: {err}", src.name());
    }
}

fn watch_loop(
    weak: &gst::glib::WeakRef<gst::Element>,
    output: &Output,
    mut domain: PathBuf,
    flow_id: Uuid,
) {
    let mut domain_id = crate::nmos::domain_id_at(&domain);
    let mut seen = 0;
    let mut last_buffer = Instant::now();
    let mut last_open = Instant::now();
    let mut pause = POLL;
    loop {
        std::thread::sleep(POLL);
        let Some(src) = weak.upgrade() else {
            return;
        };
        domain_id = crate::nmos::domain_id_at(&domain).or(domain_id);
        let buffers = output.buffers.load(Ordering::Relaxed);
        let ended = output.ended.load(Ordering::Relaxed);
        if src.current_state() != gst::State::Playing {
            last_buffer = Instant::now();
            continue;
        }
        if buffers != seen {
            seen = buffers;
            last_buffer = Instant::now();
            // A few buffers before the next error are not a success.
            if !ended && last_open.elapsed() > MAX_PAUSE {
                pause = POLL;
            }
        }
        if !(ended || last_buffer.elapsed() >= SILENT_AFTER) || last_open.elapsed() < pause {
            continue;
        }
        let Some(live) = live_domain(&domain, domain_id, flow_id) else {
            continue;
        };
        info!(
            "MXL input {}: opening flow {flow_id} again in {}",
            src.name(),
            live.display()
        );
        output.ended.store(false, Ordering::Relaxed);
        let reopened = src.set_state(gst::State::Ready).is_ok() && {
            src.set_property("domain", live.to_string_lossy().as_ref());
            src.sync_state_with_parent().is_ok()
        };
        if reopened {
            crate::api::platform::MXL_INPUT_REOPENS.fetch_add(1, Ordering::Relaxed);
        } else {
            warn!("MXL input {}: could not open the flow again", src.name());
        }
        domain = live;
        last_open = Instant::now();
        last_buffer = Instant::now();
        pause = (pause * 2).min(MAX_PAUSE);
    }
}

/// The directory where the flow is written now: the current one, or another
/// one with the same domain id (a mirror domain carries the id of its origin).
fn live_domain(domain: &Path, id: Option<Uuid>, flow_id: Uuid) -> Option<PathBuf> {
    if flow_is_live(domain, flow_id) {
        return Some(domain.to_path_buf());
    }
    let id = id?;
    std::fs::read_dir(domain.parent()?)
        .ok()?
        .flatten()
        .map(|entry| entry.path())
        .find(|path| {
            path != domain
                && flow_is_live(path, flow_id)
                && crate::nmos::domain_id_at(path) == Some(id)
        })
}

fn flow_is_live(domain: &Path, flow_id: Uuid) -> bool {
    let data = domain.join(format!("{flow_id}.mxl-flow")).join("data");
    let Some(now) = tai_now_ns() else {
        return false;
    };
    newest_ns(&data).is_some_and(|newest| (i128::from(now) - newest).abs() <= LIVE_NS)
}

/// TAI time of the newest grain or sample, from the `mxlFlowInfo` header that
/// starts the `data` file (MXL 1.x: version, size 2048, grain rate at byte 32,
/// head index at byte 200).
fn newest_ns(data: &Path) -> Option<i128> {
    use std::io::Read;
    let mut header = [0u8; 208];
    std::fs::File::open(data)
        .ok()?
        .read_exact(&mut header)
        .ok()?;
    let u64_at = |at: usize| Some(u64::from_le_bytes(header.get(at..at + 8)?.try_into().ok()?));
    if u32::from_le_bytes(header.get(4..8)?.try_into().ok()?) != 2048 {
        return None;
    }
    let (num, den, head) = (u64_at(32)?, u64_at(40)?, u64_at(200)?);
    if num == 0 || head == 0 {
        return None;
    }
    Some(i128::from(head) * i128::from(den) * 1_000_000_000 / i128::from(num))
}

#[cfg(target_os = "linux")]
fn tai_now_ns() -> Option<u64> {
    let mut now = libc::timespec {
        tv_sec: 0,
        tv_nsec: 0,
    };
    // SAFETY: `now` is a valid timespec for the call to fill.
    let result: c_int = unsafe { libc::clock_gettime(libc::CLOCK_TAI, &mut now) };
    (result == 0).then(|| now.tv_sec as u64 * 1_000_000_000 + now.tv_nsec as u64)
}

/// Without `CLOCK_TAI` a live flow cannot be told from a dead one: never reopen.
#[cfg(not(target_os = "linux"))]
fn tai_now_ns() -> Option<u64> {
    None
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use super::*;

    const ID: &str = "3310f209-9351-47c0-b9a2-14c59b6a4c23";

    /// A domain with a 50 fps flow whose newest grain is `age_ms` old.
    fn domain(root: &Path, name: &str, flow_id: Uuid, age_ms: u64) -> PathBuf {
        let dir = root.join(name);
        let flow = dir.join(format!("{flow_id}.mxl-flow"));
        std::fs::create_dir_all(&flow).unwrap();
        std::fs::write(
            dir.join("domain_def.json"),
            format!(r#"{{"id":"{ID}","label":"{name}"}}"#),
        )
        .unwrap();
        let mut header = vec![0u8; 2048];
        header[4..8].copy_from_slice(&2048u32.to_le_bytes());
        header[32..40].copy_from_slice(&50u64.to_le_bytes());
        header[40..48].copy_from_slice(&1u64.to_le_bytes());
        let head = (tai_now_ns().unwrap() - age_ms * 1_000_000) / 20_000_000;
        header[200..208].copy_from_slice(&head.to_le_bytes());
        std::fs::write(flow.join("data"), header).unwrap();
        dir
    }

    #[test]
    fn only_a_flow_with_a_recent_grain_is_live() {
        let root = tempfile::tempdir().unwrap();
        let flow = Uuid::new_v4();
        let live = domain(root.path(), "live", flow, 40);
        let dead = domain(root.path(), "dead", flow, 5_000);
        assert!(flow_is_live(&live, flow));
        assert!(!flow_is_live(&dead, flow));
        assert!(!flow_is_live(&live, Uuid::new_v4()));
    }

    #[test]
    fn a_dead_origin_gives_way_to_the_live_mirror_only() {
        let root = tempfile::tempdir().unwrap();
        let flow = Uuid::new_v4();
        let id = Uuid::parse_str(ID).ok();
        let origin = domain(root.path(), "cam1", flow, 5_000);
        domain(root.path(), "mirror-old", flow, 5_000);
        assert_eq!(live_domain(&origin, id, flow), None);
        let mirror = domain(root.path(), "mirror-cam1", flow, 40);
        assert_eq!(live_domain(&origin, id, flow), Some(mirror));
        assert_eq!(live_domain(&origin, Some(Uuid::new_v4()), flow), None);
    }
}
