//! Per-addon runtime helpers: timing, taint names, and metrics counters.

use super::super::state::{AddonRuntimeMetrics, AppFrameMetrics, SimState};
use crate::client_profile::{ACTIVE, ClientProfile};
use std::cell::RefCell;
use std::rc::Rc;
use std::time::Instant;

/// Increment threshold counters for a frame's addon time.
pub(crate) fn update_threshold_counters(rt: &mut AddonRuntimeMetrics, ms: f64) {
    if ms > 1.0 {
        rt.count_over_1ms += 1;
    }
    if ms > 5.0 {
        rt.count_over_5ms += 1;
    }
    if ms > 10.0 {
        rt.count_over_10ms += 1;
    }
    if ms > 50.0 {
        rt.count_over_50ms += 1;
    }
    if ms > 100.0 {
        rt.count_over_100ms += 1;
    }
    if ms > 500.0 {
        rt.count_over_500ms += 1;
    }
    if ms > 1000.0 {
        rt.count_over_1000ms += 1;
    }
}

/// Record per-addon timing from an Instant.
pub(crate) fn record_addon_time(state: &Rc<RefCell<SimState>>, idx: Option<u16>, start: &Instant) {
    if let Some(index) = idx {
        record_addon_span(&mut state.borrow_mut(), index, *start);
    }
}

pub(crate) fn record_addon_span(sim: &mut SimState, index: u16, start: Instant) {
    let Some(addon) = sim.addons.get_mut(usize::from(index)) else {
        return;
    };
    let end = Instant::now();
    let duration = if ACTIVE == ClientProfile::Retail {
        attribute_span(&mut sim.app_frame_metrics, start, end)
    } else {
        end.duration_since(start)
    };
    addon.runtime.current_frame_ms += duration.as_secs_f64() * 1000.0;
}

// INFERRED: nested callbacks finish first and keep their attribution. Charge
// the outer callback only for time not already charged to a nested addon.
fn attribute_span(
    metrics: &mut AppFrameMetrics,
    start: Instant,
    end: Instant,
) -> std::time::Duration {
    let start = metrics
        .profile_sample_started
        .map_or(start, |sample| start.max(sample));
    let mut uncovered = end.duration_since(start);
    let mut merged_start = start;
    let spans = &mut metrics.attributed_spans;
    while let Some(&(earlier_start, earlier_end)) = spans.last() {
        if earlier_end <= start {
            break;
        }
        uncovered -= earlier_end.duration_since(start.max(earlier_start));
        merged_start = merged_start.min(earlier_start);
        spans.pop();
    }
    spans.push((merged_start, end));
    uncovered
}
