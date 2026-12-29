//! Switches one MXL output off and on while the rest of its Strom flow runs.
//!
//! IS-05 `master_enable: false` has to end the writing of this sender only.
//! `mxlsink` then goes to NULL, which destroys the writer, so the flow goes from
//! the disk. The elements in front of it go on: their data is dropped at the last
//! pad before the sink. "Off" is the locked state of the sink, which also keeps
//! it out of the state changes of the pipeline.

use gstreamer as gst;
use gstreamer::prelude::*;
use std::collections::HashMap;
use std::sync::mpsc;
use std::time::Duration;
use strom_types::{Flow, PropertyValue};
use tracing::warn;

/// Block property that keeps the state over a restart. Absent means on. Only an
/// IS-05 activation changes it.
pub const NMOS_ENABLED: &str = "nmos_enabled";

/// How long the sink may need for the grain it is writing.
const BUSY: Duration = Duration::from_secs(2);

/// How long a switch may take. A hanging sink must not hold up the caller.
const LIMIT: Duration = Duration::from_secs(10);

/// Do what an IS-05 activation asks for, outside the threads of the web server.
pub async fn switch(sink: gst::Element, command: &crate::nmos::MxlApply) -> Result<(), String> {
    let name = sink.name();
    let (on, domain, flow_id) = (
        command.master_enable,
        command.domain_path.clone(),
        command.mxl_flow_id.clone(),
    );
    let work = tokio::task::spawn_blocking(move || {
        if on {
            switch_on(&sink, &domain, &flow_id)
        } else {
            switch_off(&sink)
        }
    });
    match tokio::time::timeout(LIMIT, work).await {
        Ok(result) => result.map_err(|err| err.to_string())?,
        Err(_) => Err(format!("{name} does not answer")),
    }
}

pub fn is_enabled(properties: &HashMap<String, PropertyValue>) -> bool {
    !matches!(
        properties.get(NMOS_ENABLED),
        Some(PropertyValue::Bool(false))
    )
}

/// Whether the output is on in the running pipeline.
pub fn is_open(sink: &gst::Element) -> bool {
    !sink.is_locked_state()
}

/// Only NMOS switches an output: an edited flow keeps the state of the stored one,
/// and a new flow, for example a copy, starts with all outputs on.
pub fn keep_state(flow: &mut Flow, stored: Option<&Flow>) {
    for block in &mut flow.blocks {
        let off = stored.is_some_and(|stored| {
            stored
                .blocks
                .iter()
                .any(|old| old.id == block.id && !is_enabled(&old.properties))
        });
        block.properties.remove(NMOS_ENABLED);
        if off {
            block
                .properties
                .insert(NMOS_ENABLED.to_string(), PropertyValue::Bool(false));
        }
    }
}

/// Make the output with `sink` behind `before` switchable.
pub(super) fn install(before: &gst::Element, sink: &gst::Element, enabled: bool) {
    let Some(pad) = before.static_pad("src") else {
        return;
    };
    let weak = sink.downgrade();
    pad.add_probe(
        gst::PadProbeType::BUFFER
            | gst::PadProbeType::BUFFER_LIST
            | gst::PadProbeType::EVENT_DOWNSTREAM
            | gst::PadProbeType::PUSH,
        move |_, _| match weak.upgrade() {
            // GStreamer keeps dropped caps and segments and sends them again later.
            Some(sink) if sink.is_locked_state() => gst::PadProbeReturn::Drop,
            _ => gst::PadProbeReturn::Ok,
        },
    );
    if !enabled {
        // Opening the domain once lets MXL remove a flow that a killed process
        // left behind, never one that has a writer.
        let _ = sink.set_state(gst::State::Paused);
        let _ = sink.set_state(gst::State::Null);
        sink.set_locked_state(true);
    }
}

/// Stop writing. The flow is gone from the disk when this returns.
pub fn switch_off(sink: &gst::Element) -> Result<(), String> {
    if sink.is_locked_state() {
        return Ok(());
    }
    let before = pad_before(sink)?;
    let (done, idle) = mpsc::channel();
    let locked = sink.clone();
    // The sink must not go down while a buffer is in it: the error would stop the
    // elements in front.
    let probe = before.add_probe(gst::PadProbeType::IDLE, move |_, _| {
        locked.set_locked_state(true);
        let _ = done.send(());
        gst::PadProbeReturn::Remove
    });
    if idle.recv_timeout(BUSY).is_err() {
        if let Some(probe) = probe {
            before.remove_probe(probe);
        }
        sink.set_locked_state(false);
        return Err(format!("{} is busy", sink.name()));
    }
    sink.set_state(gst::State::Null)
        .map(|_| ())
        .map_err(|err| format!("{}: {err}", sink.name()))
}

/// Write again, to `flow_id` in `domain`.
pub fn switch_on(sink: &gst::Element, domain: &str, flow_id: &str) -> Result<(), String> {
    if !sink.is_locked_state() {
        return Ok(());
    }
    let result = open(sink, domain, flow_id);
    if result.is_err() {
        let _ = sink.set_state(gst::State::Null);
    }
    result
}

fn open(sink: &gst::Element, domain: &str, flow_id: &str) -> Result<(), String> {
    let before = pad_before(sink)?;
    let pad = sink.static_pad("sink").ok_or("the sink has no pad")?;
    let parent = sink
        .parent()
        .and_downcast::<gst::Element>()
        .ok_or("the sink is in no pipeline")?;
    if sink.has_property("domain") && sink.has_property("flow-id") {
        sink.set_property("domain", domain);
        sink.set_property("flow-id", flow_id);
    }
    // A pipeline hands these to its elements only in its own state changes.
    if let Some(clock) = parent.clock() {
        sink.set_clock(Some(&clock))
            .map_err(|err| err.to_string())?;
    }
    if let Some(time) = parent.base_time() {
        sink.set_base_time(time);
    }
    sink.sync_state_with_parent()
        .map_err(|err| err.to_string())?;
    // The caps make mxlsink create the flow. With a long history that takes several
    // frames, so it happens here and not in the media thread.
    let mut refused = None;
    before.sticky_events_foreach(|event| {
        if event.type_() != gst::EventType::Eos && !pad.send_event(event.clone()) {
            refused = Some(event.type_());
        }
        std::ops::ControlFlow::Continue(gst::EventForeachAction::Keep)
    });
    if let Some(event) = refused {
        return Err(format!("{} did not take the {event:?}", sink.name()));
    }
    sink.set_locked_state(false);
    // The pipeline can have been stopped meanwhile, for example by an error.
    if parent.current_state() < gst::State::Paused {
        warn!("{}: its pipeline stopped", sink.name());
        let _ = sink.sync_state_with_parent();
    }
    Ok(())
}

fn pad_before(sink: &gst::Element) -> Result<gst::Pad, String> {
    sink.static_pad("sink")
        .and_then(|pad| pad.peer())
        .ok_or_else(|| format!("{} is not linked", sink.name()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::sync::Arc;

    /// `src ! tee`, one branch to `sink`, one to the other output.
    fn pipeline(enabled: bool) -> (gst::Pipeline, gst::Element, [Arc<AtomicU64>; 2]) {
        gst::init().unwrap();
        let pipeline = gst::parse::launch(
            "audiotestsrc is-live=true samplesperbuffer=480 ! audio/x-raw,rate=48000 ! tee name=t \
             t. ! queue ! identity name=before ! fakesink name=sink sync=false async=false \
             t. ! queue ! fakesink name=other sync=false async=false",
        )
        .unwrap()
        .downcast::<gst::Pipeline>()
        .unwrap();
        let get = |name: &str| pipeline.by_name(name).unwrap();
        let (sink, other) = (get("sink"), get("other"));
        install(&get("before"), &sink, enabled);
        let counters = [&sink, &other].map(|element| {
            let count = Arc::new(AtomicU64::new(0));
            let counted = count.clone();
            element.static_pad("sink").unwrap().add_probe(
                gst::PadProbeType::BUFFER,
                move |_, _| {
                    counted.fetch_add(1, Ordering::SeqCst);
                    gst::PadProbeReturn::Ok
                },
            );
            count
        });
        pipeline.set_state(gst::State::Playing).unwrap();
        (pipeline, sink, counters)
    }

    fn grows(count: &AtomicU64) -> bool {
        let before = count.load(Ordering::SeqCst);
        std::thread::sleep(Duration::from_millis(300));
        count.load(Ordering::SeqCst) > before
    }

    #[test]
    fn one_output_goes_off_and_on_and_the_other_goes_on() {
        let (pipeline, sink, [own, other]) = pipeline(true);
        assert!(grows(&own) && grows(&other));
        for _ in 0..5 {
            switch_off(&sink).unwrap();
            switch_off(&sink).unwrap();
            assert_eq!(sink.current_state(), gst::State::Null);
            assert!(!grows(&own) && grows(&other));
            switch_on(&sink, "", "").unwrap();
            switch_on(&sink, "", "").unwrap();
            assert!(grows(&own) && grows(&other));
        }
        let bus = pipeline.bus().unwrap();
        assert!(bus.pop_filtered(&[gst::MessageType::Error]).is_none());
        switch_off(&sink).unwrap();
        pipeline.set_state(gst::State::Null).unwrap();
        assert_eq!(sink.current_state(), gst::State::Null);
    }

    #[test]
    fn an_edit_keeps_the_state_and_a_copy_starts_on() {
        let flow = |enabled: Option<bool>| {
            let mut flow = Flow::new("PGM");
            flow.blocks.push(strom_types::block::BlockInstance {
                id: "out".to_string(),
                block_definition_id: strom_types::mxl::MXL_VIDEO_OUTPUT_ID.to_string(),
                name: None,
                properties: enabled
                    .map(|on| (NMOS_ENABLED.to_string(), PropertyValue::Bool(on)))
                    .into_iter()
                    .collect(),
                position: strom_types::block::Position { x: 0.0, y: 0.0 },
                runtime_data: None,
                computed_external_pads: None,
            });
            flow
        };
        let on_after = |mut edited: Flow, stored: Option<&Flow>| {
            keep_state(&mut edited, stored);
            is_enabled(&edited.blocks[0].properties)
        };
        assert!(!on_after(flow(None), Some(&flow(Some(false)))));
        assert!(on_after(flow(Some(false)), Some(&flow(None))));
        assert!(on_after(flow(Some(false)), None));
    }

    #[test]
    fn an_output_that_starts_off_can_be_switched_on() {
        let (pipeline, sink, [own, other]) = pipeline(false);
        assert!(!grows(&own) && grows(&other));
        assert_eq!(sink.current_state(), gst::State::Null);
        switch_on(&sink, "", "").unwrap();
        assert!(grows(&own) && grows(&other));
        pipeline.set_state(gst::State::Null).unwrap();
        assert_eq!(sink.current_state(), gst::State::Null);
    }
}
