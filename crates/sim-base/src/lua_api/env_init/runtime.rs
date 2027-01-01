//! Per-addon runtime helpers: timing, taint names, and metrics counters.

use super::super::state::AppFrameMetrics;
use super::super::state::SimState;
use crate::client_profile::ACTIVE;
use std::cell::RefCell;
use std::rc::Rc;
use std::time::Instant;

/// Record per-addon timing from an Instant.
pub fn record_addon_time(state: &Rc<RefCell<SimState>>, idx: Option<u16>, start: &Instant) {
    if let Some(index) = idx {
        record_addon_span(&mut state.borrow_mut(), index, *start);
    }
}

pub(crate) fn record_addon_span(sim: &mut SimState, index: u16, start: Instant) {
    let Some(addon) = sim.addons.get_mut(usize::from(index)) else {
        return;
    };
    let end = Instant::now();
    let duration = if ACTIVE.uses_retail_model() {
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
