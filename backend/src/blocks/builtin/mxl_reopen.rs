//! Opens an MXL input again when its flow was replaced.
//!
//! `mxlsrc` keeps the flow it opened first. When the writer removes the flow
//! and makes it again under the same id, `mxlsrc` waits on the old files for
//! ever. A grain with the "invalid" flag ends its streaming task for good. In
//! both cases the element has to go through READY once. This module watches
//! the output of `mxlsrc` and does that, but only when a live flow is there:
//! one whose newest grain or sample is recent.
//!
//! Silence alone does not mean a dead source: a later element that takes no
//! data also holds `mxlsrc` up. The watch leaves it alone then: taking it
//! through READY would wait for that element, and a stop would wait as well.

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
/// The same when the elements behind the input refuse the data.
const MAX_PAUSE_REFUSED: Duration = Duration::from_secs(30);
/// An input that ran for this long starts with a short pause again.
const PROVEN_AFTER: Duration = Duration::from_secs(2);

/// What the pad probe tells the watch thread.
#[derive(Default)]
struct Output {
    buffers: AtomicU64,
    ended: AtomicBool,
    /// A query waits for its answer, for example behind a full queue.
    in_query: AtomicBool,
}

/// Watch `src` (an `mxlsrc` that reads `flow_id` in `domain`) until it is dropped.
pub(super) fn watch(src: &gst::Element, domain: &str, flow_id: &str) {
    let (Ok(flow_id), Some(pad)) = (Uuid::parse_str(flow_id.trim()), src.static_pad("src")) else {
        return;
    };
    let output = Arc::new(Output::default());
    let probed = output.clone();
    pad.add_probe(
        gst::PadProbeType::BUFFER
            | gst::PadProbeType::EVENT_DOWNSTREAM
            | gst::PadProbeType::QUERY_DOWNSTREAM
            | gst::PadProbeType::PUSH,
        move |pad, info| {
            // Pass the query on here, to know how long it takes: an idle probe
            // does not see queries.
            if let (Some(query), Some(peer)) = (info.query_mut(), pad.peer()) {
                probed.in_query.store(true, Ordering::SeqCst);
                let answered = peer.query(query);
                probed.in_query.store(false, Ordering::SeqCst);
                return if answered {
                    gst::PadProbeReturn::Handled
                } else {
                    gst::PadProbeReturn::Drop
                };
            }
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
    // The file that mxlsrc has open, or an older one: read before it opens.
    let mut opened = file_id(&domain, flow_id);
    let mut dead = false;
    let mut seen = 0;
    let mut last_buffer = Instant::now();
    let mut last_open = Instant::now();
    let mut pause = POLL;
    let mut unproven = false;
    loop {
        std::thread::sleep(POLL);
        let Some(src) = weak.upgrade() else {
            return;
        };
        domain_id = crate::nmos::domain_id_at(&domain).or(domain_id);
        let buffers = output.buffers.load(Ordering::Relaxed);
        let ended = output.ended.load(Ordering::Relaxed);
        if !is_playing(&src) {
            leave_with_parent(&src);
            last_buffer = Instant::now();
            continue;
        }
        if buffers != seen {
            seen = buffers;
            last_buffer = Instant::now();
            dead = false;
            if !ended && unproven {
                unproven = false;
                crate::api::platform::MXL_INPUT_REOPENS.fetch_add(1, Ordering::Relaxed);
            }
            // A few buffers before the next error are not a success.
            if !ended && last_open.elapsed() > PROVEN_AFTER {
                pause = POLL;
            }
        }
        // The flow was gone, replaced or stood still since the last buffer.
        let replaced = file_id(&domain, flow_id) != opened;
        dead |= replaced || !flow_is_live(&domain, flow_id);
        if replaced {
            pause = POLL;
        }
        let silent = dead && last_buffer.elapsed() >= SILENT_AFTER;
        if !(ended || silent) || last_open.elapsed() < pause {
            continue;
        }
        let Some(live) = live_domain(&domain, domain_id, flow_id) else {
            continue;
        };
        let Some(closed) = ClosedPad::new(&src, output) else {
            continue;
        };
        let refused = ended && closed.is_refused();
        info!(
            "MXL input {}: opening flow {flow_id} again in {}",
            src.name(),
            live.display()
        );
        output.ended.store(false, Ordering::Relaxed);
        opened = file_id(&live, flow_id);
        if !reopen(&src, closed, &live) {
            warn!("MXL input {}: could not open the flow again", src.name());
        }
        domain = live;
        dead = false;
        unproven = true;
        last_open = Instant::now();
        last_buffer = Instant::now();
        pause = (pause * 2).min(if refused {
            MAX_PAUSE_REFUSED
        } else {
            MAX_PAUSE
        });
    }
}

/// Playing, and the pipeline around it is not on its way to a stop. It is still
/// "Paused, pending Playing" while another branch waits for its first data.
fn is_playing(src: &gst::Element) -> bool {
    let to_playing = |element: &gst::Element| {
        let (_, current, pending) = element.state(gst::ClockTime::ZERO);
        pending == gst::State::Playing
            || (current == gst::State::Playing && pending == gst::State::VoidPending)
    };
    let parent = src.parent().and_downcast::<gst::Element>();
    src.current_state() == gst::State::Playing && parent.is_some_and(|parent| to_playing(&parent))
}

/// A reopen that met the stop of the pipeline can leave `src` behind in a
/// higher state.
fn leave_with_parent(src: &gst::Element) {
    if let Some(parent) = src.parent().and_downcast::<gst::Element>() {
        let (_, current, pending) = parent.state(gst::ClockTime::ZERO);
        if pending == gst::State::VoidPending && src.current_state() > current {
            let _ = src.sync_state_with_parent();
        }
    }
}

/// The source pad of an element that is not handing anything on now. New data
/// waits at the pad until this is dropped or the pad is deactivated.
struct ClosedPad(gst::Pad, Option<gst::PadProbeId>);

impl ClosedPad {
    /// `None` when the element waits for the ones behind it.
    fn new(src: &gst::Element, output: &Output) -> Option<Self> {
        let pad = src.static_pad("src")?;
        let idle = Arc::new(AtomicBool::new(false));
        let called = idle.clone();
        // An idle probe is called at once when the pad is not in use.
        let probe = pad.add_probe(gst::PadProbeType::IDLE, move |_, _| {
            called.store(true, Ordering::SeqCst);
            gst::PadProbeReturn::Ok
        });
        let closed = Self(pad, probe);
        let free = idle.load(Ordering::SeqCst) && !output.in_query.load(Ordering::SeqCst);
        free.then_some(closed)
    }

    /// The queue behind the source keeps an error from below, such as a format
    /// that its output does not take, and then refuses every event. Elements
    /// that do not know this event pass it on.
    fn is_refused(&self) -> bool {
        let event = gst::event::CustomDownstream::new(gst::Structure::new_empty("strom-probe"));
        self.0.peer().is_some_and(|peer| !peer.send_event(event))
    }
}

impl Drop for ClosedPad {
    fn drop(&mut self) {
        if let Some(probe) = self.1.take() {
            self.0.remove_probe(probe);
        }
    }
}

/// Take `src` through READY. With its pad closed this cannot wait for the
/// elements behind it.
fn reopen(src: &gst::Element, closed: ClosedPad, domain: &Path) -> bool {
    let ready = src.set_state(gst::State::Ready).is_ok();
    drop(closed);
    if ready && src.has_property("domain") {
        src.set_property("domain", domain.to_string_lossy().as_ref());
    }
    ready && src.sync_state_with_parent().is_ok()
}

/// Device and inode of the flow's `data` file: another one after a replacement.
#[cfg(unix)]
fn file_id(domain: &Path, flow_id: Uuid) -> Option<(u64, u64)> {
    use std::os::unix::fs::MetadataExt;
    let data = domain.join(format!("{flow_id}.mxl-flow")).join("data");
    std::fs::metadata(data).ok().map(|m| (m.dev(), m.ino()))
}

/// Without `CLOCK_TAI` nothing is opened again, see `tai_now_ns`.
#[cfg(not(unix))]
fn file_id(_: &Path, _: Uuid) -> Option<(u64, u64)> {
    None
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
        // In place, like a writer: the watch must never read a half file.
        use std::os::unix::fs::FileExt;
        std::fs::File::options()
            .create(true)
            .truncate(false)
            .write(true)
            .open(flow.join("data"))
            .unwrap()
            .write_all_at(&header, 0)
            .unwrap();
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

    /// A test source, a queue and a sink in a pipeline, with the watch on it.
    fn pipeline(root: &Path, flow: Uuid, blocked: bool) -> (gst::Pipeline, gst::Element) {
        gst::init().unwrap();
        let make = |name| gst::ElementFactory::make(name).build().unwrap();
        let (src, queue, sink) = (make("fakesrc"), make("queue"), make("fakesink"));
        src.set_property("is-live", true);
        src.set_property("do-timestamp", true);
        src.set_property_from_str("sizetype", "fixed");
        src.set_property("sizemax", 4_000_000i32);
        sink.set_property("async", false);
        sink.set_property("sync", false);
        let pipeline = gst::Pipeline::new();
        pipeline.add_many([&src, &queue, &sink]).unwrap();
        gst::Element::link_many([&src, &queue, &sink]).unwrap();
        if blocked {
            queue
                .static_pad("src")
                .unwrap()
                .add_probe(gst::PadProbeType::BLOCK_DOWNSTREAM, |_, _| {
                    gst::PadProbeReturn::Ok
                });
        }
        let domain = root.join("live");
        watch(&src, domain.to_str().unwrap(), &flow.to_string());
        (pipeline, src)
    }

    /// Keeps the flow in `root` live for the time, like a writer.
    fn keep_live(root: &Path, flow: Uuid, time: Duration) {
        let until = Instant::now() + time;
        while Instant::now() < until {
            domain(root, "live", flow, 20);
            std::thread::sleep(Duration::from_millis(50));
        }
    }

    fn stop_time(pipeline: gst::Pipeline) -> Duration {
        let (done, wait) = std::sync::mpsc::channel();
        let start = Instant::now();
        std::thread::spawn(move || {
            pipeline.set_state(gst::State::Null).unwrap();
            done.send(()).unwrap();
        });
        wait.recv_timeout(Duration::from_secs(10))
            .expect("the stop hangs");
        start.elapsed()
    }

    /// How often the source started its stream.
    fn count_opens(src: &gst::Element) -> Arc<AtomicU64> {
        let opens = Arc::new(AtomicU64::new(0));
        let counter = opens.clone();
        src.static_pad("src").unwrap().add_probe(
            gst::PadProbeType::EVENT_DOWNSTREAM,
            move |_, info| {
                if info
                    .event()
                    .is_some_and(|e| e.type_() == gst::EventType::StreamStart)
                {
                    counter.fetch_add(1, Ordering::Relaxed);
                }
                gst::PadProbeReturn::Ok
            },
        );
        opens
    }

    #[test]
    fn an_input_held_up_downstream_is_left_alone_and_stops_at_once() {
        let root = tempfile::tempdir().unwrap();
        let flow = Uuid::new_v4();
        domain(root.path(), "live", flow, 20);
        let (pipeline, src) = pipeline(root.path(), flow, true);
        let opens = count_opens(&src);
        pipeline.set_state(gst::State::Playing).unwrap();
        keep_live(root.path(), flow, Duration::from_secs(1));
        // Even a replaced flow waits until the elements behind take data.
        std::fs::rename(root.path().join("live"), root.path().join("old")).unwrap();
        keep_live(root.path(), flow, Duration::from_secs(3));
        assert_eq!(opens.load(Ordering::Relaxed), 1);
        assert!(stop_time(pipeline) < Duration::from_secs(1));
    }

    #[test]
    fn a_source_that_waits_downstream_is_not_closed() {
        let root = tempfile::tempdir().unwrap();
        let (pipeline, src) = pipeline(root.path(), Uuid::new_v4(), false);
        let queue = pipeline
            .iterate_elements()
            .find(|e| e.name().starts_with("queue"));
        pipeline.set_state(gst::State::Playing).unwrap();
        std::thread::sleep(Duration::from_millis(300));
        // Data flows, then the way behind the queue closes and the queue fills.
        let blocked = queue.unwrap().static_pad("src").unwrap();
        blocked.add_probe(gst::PadProbeType::BLOCK_DOWNSTREAM, |_, _| {
            gst::PadProbeReturn::Ok
        });
        std::thread::sleep(Duration::from_millis(500));
        assert!(ClosedPad::new(&src, &Output::default()).is_none());
        assert!(stop_time(pipeline) < Duration::from_secs(1));
    }

    #[test]
    fn a_silent_input_opens_again_when_its_flow_was_replaced() {
        replaced_flow(false);
    }

    #[test]
    fn a_replaced_flow_opens_again_while_another_branch_waits_for_its_source() {
        replaced_flow(true);
    }

    fn replaced_flow(other_branch_waits: bool) {
        let root = tempfile::tempdir().unwrap();
        let flow = Uuid::new_v4();
        domain(root.path(), "live", flow, 20);
        let (pipeline, src) = pipeline(root.path(), flow, false);
        let opens = count_opens(&src);
        // Silent without EOS, like mxlsrc on a flow that is gone.
        let quiet = Arc::new(AtomicBool::new(false));
        let hold = quiet.clone();
        src.connect("handoff", false, move |_| {
            while hold.load(Ordering::Relaxed) {
                std::thread::sleep(Duration::from_millis(10));
            }
            None
        });
        src.set_property("signal-handoffs", true);
        if other_branch_waits {
            let missing = gst::ElementFactory::make("fakesrc").build().unwrap();
            missing.set_property("is-live", true);
            missing
                .static_pad("src")
                .unwrap()
                .add_probe(gst::PadProbeType::BLOCK_DOWNSTREAM, |_, _| {
                    gst::PadProbeReturn::Ok
                });
            let sink = gst::ElementFactory::make("fakesink").build().unwrap();
            pipeline.add_many([&missing, &sink]).unwrap();
            missing.link(&sink).unwrap();
        }
        pipeline.set_state(gst::State::Playing).unwrap();
        keep_live(root.path(), flow, Duration::from_millis(500));
        let (_, current, _) = pipeline.state(gst::ClockTime::ZERO);
        assert_eq!(current == gst::State::Paused, other_branch_waits);
        quiet.store(true, Ordering::Relaxed);
        // Same live flow: nothing to open again.
        keep_live(root.path(), flow, Duration::from_secs(2));
        assert_eq!(opens.load(Ordering::Relaxed), 1);
        std::fs::rename(root.path().join("live"), root.path().join("old")).unwrap();
        keep_live(root.path(), flow, Duration::from_millis(600));
        quiet.store(false, Ordering::Relaxed);
        keep_live(root.path(), flow, Duration::from_secs(1));
        assert_eq!(opens.load(Ordering::Relaxed), 2);
        assert!(stop_time(pipeline) < Duration::from_secs(1));
    }
}
