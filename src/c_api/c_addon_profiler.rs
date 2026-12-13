//! C_AddOnProfiler: per-addon and application performance metrics.

use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, call_function_state_multi, create_string, create_table,
    table_get, table_set, table_set_num, val_to_string,
};
use crate::lua_api::state::AddonPerformanceMessageKey;
use crate::lua_bridge::{TableBuilder, stack_val, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

use super::helpers::set_global_val;

type LuaTableRef = rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>;
type RustLuaFn = rilua::vm::closure::RustFn;

#[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
const PROFILER_TICKS_PER_SECOND: f64 = 1_000_000_000.0;
const ADDON_PROFILER_METRIC_RECENT_AVERAGE_TIME: i32 = 1;
const ADDON_PERFORMANCE_MESSAGE_TYPE_SPECIFIC_CHAT_WARNING: i32 = 0;
const ADDON_PERFORMANCE_MESSAGE_TYPE_SPECIFIC_ERROR_DIALOG: i32 = 1;
const ADDON_PERFORMANCE_MESSAGE_TYPE_OVERALL_ERROR_DIALOG: i32 = 2;
const ADDON_PERFORMANCE_WARNING_CVAR: &str = "addonPerformanceMsgWarning";
const ADDON_PERFORMANCE_ERROR_CVAR: &str = "addonPerformanceMsgError";
const ADDON_PERFORMANCE_OVERALL_CVAR: &str = "addonPerformanceMsgOverall";

const C_ADDON_PROFILER_METHODS: &[(&str, RustLuaFn)] = &[
    ("MeasureCall", measure_call),
    ("AddMeasuredCallEvent", add_measured_call_event),
    #[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
    ("GetTicksPerSecond", query_ticks_per_second),
    (
        "GetApplicationMetric",
        c_addon_profiler_get_application_metric,
    ),
    ("GetOverallMetric", c_addon_profiler_get_overall_metric),
    ("GetAddOnMetric", c_addon_profiler_get_addon_metric),
    (
        "GetTopKAddOnsForMetric",
        c_addon_profiler_get_top_k_addons_for_metric,
    ),
    (
        "AddPerformanceMessageShown",
        c_addon_profiler_add_performance_message_shown,
    ),
    (
        "CheckForPerformanceMessage",
        c_addon_profiler_check_for_performance_message,
    ),
    ("IsEnabled", c_addon_profiler_is_enabled),
];

pub fn register_c_addon_profiler(state: &mut LuaState) -> LuaResult<()> {
    let profiler = create_table(state);
    let Val::Table(profiler_ref) = profiler else {
        unreachable!("create_table must return a table");
    };
    register_c_addon_profiler_methods(state, profiler_ref)?;
    set_global_val(state, "C_AddOnProfiler", profiler);
    Ok(())
}

fn register_c_addon_profiler_methods(state: &mut LuaState, t: LuaTableRef) -> LuaResult<()> {
    for (name, rust_fn) in C_ADDON_PROFILER_METHODS {
        table_set_rust_fn_static(state, t, name, *rust_fn)?;
    }
    Ok(())
}

#[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
fn query_ticks_per_second(state: &mut LuaState) -> LuaResult<u32> {
    // Simulator nanosecond-unit policy, not native CPU/hardware clock frequency.
    state.push(Val::Num(PROFILER_TICKS_PER_SECOND));
    Ok(1)
}

// ── metric computation helpers ────────────────────────────────────────────────

fn profiler_metric_kind(_state: &LuaState, metric: Val) -> Option<i32> {
    match metric {
        Val::Num(v) if v.is_finite() && v.fract() == 0.0 => Some(v as i32),
        _ => None,
    }
}

fn average(values: impl Iterator<Item = f64>, count: usize) -> f64 {
    if count == 0 {
        0.0
    } else {
        values.sum::<f64>() / count as f64
    }
}

fn addon_metric_value(addon: &crate::lua_api::AddonInfo, metric: i32) -> f64 {
    match metric {
        0 => {
            if addon.runtime.session_frame_count == 0 {
                0.0
            } else {
                addon.runtime.session_total_ms / addon.runtime.session_frame_count as f64
            }
        }
        1 => average(
            addon.runtime.recent_frames.iter().copied(),
            addon.runtime.recent_frames.len(),
        ),
        4 => addon.runtime.peak_ms,
        _ => 0.0,
    }
}

fn application_metric_value(state: &crate::lua_api::SimState, metric: i32) -> f64 {
    match metric {
        0 => {
            if state.app_frame_metrics.session_frame_count == 0 {
                0.0
            } else {
                state.app_frame_metrics.session_total_ms
                    / state.app_frame_metrics.session_frame_count as f64
            }
        }
        1 => average(
            state.app_frame_metrics.recent_frame_ms.iter().copied(),
            state.app_frame_metrics.recent_frame_ms.len(),
        ),
        4 => state.app_frame_metrics.peak_ms,
        _ => 0.0,
    }
}

fn read_cvar_fraction(sim: &crate::lua_api::SimState, name: &str) -> Option<f64> {
    let value = sim.cvars.get(name)?;
    let parsed = value.parse::<f64>().ok()?;
    if parsed > 0.0 && parsed < 1.0 {
        Some(parsed)
    } else {
        None
    }
}

pub(crate) fn uses_wall_clock_samples() -> bool {
    use crate::client_profile::{ACTIVE, ClientProfile};
    matches!(ACTIVE, ClientProfile::Retail | ClientProfile::WowForever)
}

fn overall_metric_value(state: &crate::lua_api::SimState, metric: i32) -> f64 {
    if uses_wall_clock_samples() && metric == 4 {
        return state.app_frame_metrics.overall_addon_peak_ms;
    }
    state
        .addons
        .iter()
        .filter(|addon| addon.folder_name != "__BuiltIn")
        .map(|addon| addon_metric_value(addon, metric))
        .sum()
}

#[derive(Debug, Clone)]
struct PerformanceMessage {
    add_on_name: Option<String>,
    metric: i32,
    metric_value: f64,
    threshold_value: f64,
    message_type: i32,
}

impl PerformanceMessage {
    fn key(&self) -> AddonPerformanceMessageKey {
        AddonPerformanceMessageKey {
            message_type: self.message_type,
            metric: self.metric,
            add_on_name: self.add_on_name.clone(),
        }
    }
}

fn find_highest_specific_addon_metric(
    sim: &crate::lua_api::SimState,
    metric: i32,
) -> Option<(String, f64, f64, f64)> {
    let app_value = application_metric_value(sim, metric);
    let overall_value = overall_metric_value(sim, metric);

    sim.addons
        .iter()
        .filter(|addon| addon.folder_name != "__BuiltIn")
        .filter_map(|addon| {
            let metric_value = addon_metric_value(addon, metric);
            if metric_value <= 0.0 {
                return None;
            }

            let denominator = app_value - overall_value + metric_value;
            if denominator <= 0.0 {
                return None;
            }

            let percentage = metric_value / denominator;
            Some((
                addon.folder_name.clone(),
                metric_value,
                denominator,
                percentage,
            ))
        })
        .max_by(|left, right| left.3.total_cmp(&right.3))
}

fn threshold_value_for_specific_message(
    sim: &crate::lua_api::SimState,
    metric: i32,
    add_on_name: &str,
    threshold: f64,
) -> f64 {
    let app_value = application_metric_value(sim, metric);
    let overall_value = overall_metric_value(sim, metric);
    let addon_value = sim
        .addons
        .iter()
        .find(|addon| addon.folder_name == add_on_name)
        .map(|addon| addon_metric_value(addon, metric))
        .unwrap_or(0.0);
    let denominator = app_value - overall_value + addon_value;
    denominator * threshold
}

fn find_specific_performance_message(
    sim: &crate::lua_api::SimState,
    metric: i32,
    warning_threshold: Option<f64>,
    error_threshold: Option<f64>,
) -> Option<PerformanceMessage> {
    let (add_on_name, metric_value, _, percentage) =
        find_highest_specific_addon_metric(sim, metric)?;

    if let Some(error_threshold) = error_threshold
        && percentage > error_threshold
    {
        let threshold_value =
            threshold_value_for_specific_message(sim, metric, &add_on_name, error_threshold);
        return Some(PerformanceMessage {
            add_on_name: Some(add_on_name),
            metric,
            metric_value,
            threshold_value,
            message_type: ADDON_PERFORMANCE_MESSAGE_TYPE_SPECIFIC_ERROR_DIALOG,
        });
    }

    if let Some(warning_threshold) = warning_threshold
        && percentage > warning_threshold
    {
        let threshold_value =
            threshold_value_for_specific_message(sim, metric, &add_on_name, warning_threshold);
        return Some(PerformanceMessage {
            add_on_name: Some(add_on_name),
            metric,
            metric_value,
            threshold_value,
            message_type: ADDON_PERFORMANCE_MESSAGE_TYPE_SPECIFIC_CHAT_WARNING,
        });
    }

    None
}

fn find_overall_performance_message(
    sim: &crate::lua_api::SimState,
    metric: i32,
    threshold: f64,
) -> Option<PerformanceMessage> {
    let app_value = application_metric_value(sim, metric);
    if app_value <= 0.0 {
        return None;
    }

    let overall_value = overall_metric_value(sim, metric);
    let percentage = overall_value / app_value;
    if percentage <= threshold {
        return None;
    }

    Some(PerformanceMessage {
        add_on_name: None,
        metric,
        metric_value: overall_value,
        threshold_value: app_value * threshold,
        message_type: ADDON_PERFORMANCE_MESSAGE_TYPE_OVERALL_ERROR_DIALOG,
    })
}

fn find_performance_message(sim: &crate::lua_api::SimState) -> Option<PerformanceMessage> {
    let warning_threshold = read_cvar_fraction(sim, ADDON_PERFORMANCE_WARNING_CVAR);
    let error_threshold = read_cvar_fraction(sim, ADDON_PERFORMANCE_ERROR_CVAR);
    let overall_threshold = read_cvar_fraction(sim, ADDON_PERFORMANCE_OVERALL_CVAR);
    let metric = ADDON_PROFILER_METRIC_RECENT_AVERAGE_TIME;

    if let Some(message) =
        find_specific_performance_message(sim, metric, warning_threshold, error_threshold)
    {
        return (!sim
            .addon_performance_messages_shown
            .contains(&message.key()))
        .then_some(message);
    }

    overall_threshold
        .and_then(|threshold| find_overall_performance_message(sim, metric, threshold))
        .filter(|message| {
            !sim.addon_performance_messages_shown
                .contains(&message.key())
        })
}

fn push_performance_message(state: &mut LuaState, message: PerformanceMessage) -> LuaResult<u32> {
    let table = TableBuilder::new(state)
        .set("type", message.message_type)?
        .set("metric", message.metric)?
        .set("metricValue", message.metric_value)?
        .set("thresholdValue", message.threshold_value)?
        .set("addOnName", message.add_on_name)?
        .build();
    state.push(table);
    Ok(1)
}

// ── API implementations ───────────────────────────────────────────────────────

fn push_profiler_metric(
    state: &mut LuaState,
    metric_value: fn(&crate::lua_api::SimState, i32) -> f64,
) -> LuaResult<u32> {
    let metric = profiler_metric_kind(state, stack_val(state, 1)).unwrap_or(1);
    let value = {
        let sim = borrow_state(state)?;
        metric_value(&sim, metric)
    };
    state.push(Val::Num(value));
    Ok(1)
}

macro_rules! profiler_metric_method {
    ($name:ident, $metric_value:ident) => {
        fn $name(state: &mut LuaState) -> LuaResult<u32> {
            push_profiler_metric(state, $metric_value)
        }
    };
}

profiler_metric_method!(
    c_addon_profiler_get_application_metric,
    application_metric_value
);
profiler_metric_method!(c_addon_profiler_get_overall_metric, overall_metric_value);

fn c_addon_profiler_get_addon_metric(state: &mut LuaState) -> LuaResult<u32> {
    let addon_name = val_to_string(state, stack_val(state, 1)).unwrap_or_default();
    let metric = profiler_metric_kind(state, stack_val(state, 2)).unwrap_or(1);
    let value = {
        let sim = borrow_state(state)?;
        sim.addons
            .iter()
            .find(|a| a.folder_name == addon_name)
            .map(|a| addon_metric_value(a, metric))
            .unwrap_or(0.0)
    };
    state.push(Val::Num(value));
    Ok(1)
}

fn top_addons_for_metric(
    sim: &crate::lua_api::SimState,
    metric: i32,
    limit: usize,
) -> Vec<(String, f64)> {
    let mut addons = sim
        .addons
        .iter()
        .filter(|addon| addon.folder_name != "__BuiltIn")
        .map(|addon| (addon.folder_name.clone(), addon_metric_value(addon, metric)))
        .collect::<Vec<_>>();

    addons.sort_by(|left, right| {
        right
            .1
            .total_cmp(&left.1)
            .then_with(|| left.0.cmp(&right.0))
    });
    addons.truncate(limit);
    addons
}

fn c_addon_profiler_get_top_k_addons_for_metric(state: &mut LuaState) -> LuaResult<u32> {
    let metric = profiler_metric_kind(state, stack_val(state, 1)).unwrap_or(1);
    let limit = match stack_val(state, 2) {
        Val::Num(k) if k.is_finite() && k > 0.0 => k.floor() as usize,
        _ => 0,
    };
    let addons = {
        let sim = borrow_state(state)?;
        top_addons_for_metric(&sim, metric, limit)
    };

    let results = create_table(state);
    let Val::Table(results_ref) = results else {
        unreachable!("create_table must return a table");
    };
    for (index, (add_on_name, metric_value)) in addons.into_iter().enumerate() {
        let row = TableBuilder::new(state)
            .set("addOnName", add_on_name)?
            .set("metricValue", metric_value)?
            .build();
        table_set_num(state, results_ref, (index + 1) as f64, row);
    }
    state.push(results);
    Ok(1)
}

fn c_addon_profiler_add_performance_message_shown(state: &mut LuaState) -> LuaResult<u32> {
    let Some(key) = performance_message_key_from_lua(state, stack_val(state, 1)) else {
        return Ok(0);
    };
    borrow_state_mut(state)?
        .addon_performance_messages_shown
        .insert(key);
    Ok(0)
}

fn performance_message_key_from_lua(
    state: &mut LuaState,
    message: Val,
) -> Option<AddonPerformanceMessageKey> {
    let message_type = i32_from_table_field(state, message, "type")?;
    let metric = i32_from_table_field(state, message, "metric")?;
    let add_on_name_val = table_get(state, message, "addOnName");
    let add_on_name = val_to_string(state, add_on_name_val);
    Some(AddonPerformanceMessageKey {
        message_type,
        metric,
        add_on_name,
    })
}

fn i32_from_table_field(state: &mut LuaState, table: Val, key: &str) -> Option<i32> {
    match table_get(state, table, key) {
        Val::Num(value) if value.is_finite() && value.fract() == 0.0 => Some(value as i32),
        _ => None,
    }
}

/// One in-progress `MeasureCall` frame. Events recorded by
/// `AddMeasuredCallEvent` land in the innermost frame.
#[derive(Debug, Clone)]
pub(crate) struct MeasuredCallFrame {
    pub started_ms: f64,
    pub allocated_bytes: f64,
    pub deallocated_bytes: f64,
    pub events: Vec<MeasuredCallEvent>,
}

#[derive(Debug, Clone)]
pub(crate) struct MeasuredCallEvent {
    pub name: String,
    pub elapsed_ms: f64,
    pub allocated_bytes: f64,
    pub deallocated_bytes: f64,
}

fn gc_byte_counters(state: &LuaState) -> (f64, f64) {
    // rilua exposes only the current estimated heap (`total_alloc`);
    // there is no cumulative deallocation counter, so deallocated stays
    // at the current-heap baseline and deltas honestly report zero.
    let allocated = state.gc.total_alloc() as f64;
    (allocated, allocated)
}

fn measure_call(state: &mut LuaState) -> LuaResult<u32> {
    let func = stack_val(state, 1);
    let args: Vec<Val> = (0..(state.top - state.base).saturating_sub(1))
        .map(|index| stack_val(state, 2 + index as i32))
        .collect();
    // Accepted native-shape limitation: the documented struct fields are
    // always present, but tick and byte deltas are measured against the
    // simulator clock/GC counters, which may honestly report zero.
    let started_ms = profiler_now_ms();
    let (allocated_before, deallocated_before) = gc_byte_counters(state);
    borrow_state_mut(state)?
        .profiler_measured_calls
        .push(MeasuredCallFrame {
            started_ms,
            allocated_bytes: allocated_before,
            deallocated_bytes: deallocated_before,
            events: Vec::new(),
        });
    let results = call_function_state_multi(state, func, &args);
    let frame = borrow_state_mut(state)?.profiler_measured_calls.pop();
    let returns = results?;
    let frame = frame.expect("measure_call frame must survive the wrapped call");
    let (allocated_after, deallocated_after) = gc_byte_counters(state);
    let table = build_call_results(state, &frame, allocated_after, deallocated_after);
    state.push(table);
    let count = returns.len() as u32 + 1;
    for value in returns {
        state.push(value);
    }
    Ok(count)
}

fn profiler_now_ms() -> f64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.as_secs_f64() * 1000.0)
        .unwrap_or(0.0)
}

fn build_call_results(
    state: &mut LuaState,
    frame: &MeasuredCallFrame,
    allocated_after: f64,
    deallocated_after: f64,
) -> Val {
    let events = create_table(state);
    let Val::Table(events_ref) = events else {
        unreachable!("create_table must return a table");
    };
    for (index, event) in frame.events.iter().enumerate() {
        let row = create_table(state);
        let event_name = create_string(state, &event.name);
        table_set(state, row, "name", event_name);
        table_set(
            state,
            row,
            "elapsedMilliseconds",
            Val::Num(event.elapsed_ms - frame.started_ms),
        );
        table_set(state, row, "elapsedTicks", Val::Num(0.0));
        table_set(
            state,
            row,
            "allocatedBytes",
            Val::Num(event.allocated_bytes),
        );
        table_set(
            state,
            row,
            "deallocatedBytes",
            Val::Num(event.deallocated_bytes),
        );
        table_set_num(state, events_ref, (index + 1) as f64, row);
    }
    let table = create_table(state);
    table_set(
        state,
        table,
        "elapsedMilliseconds",
        Val::Num(profiler_now_ms() - frame.started_ms),
    );
    table_set(state, table, "elapsedTicks", Val::Num(0.0));
    table_set(
        state,
        table,
        "allocatedBytes",
        Val::Num((allocated_after - frame.allocated_bytes).max(0.0)),
    );
    table_set(
        state,
        table,
        "deallocatedBytes",
        Val::Num((deallocated_after - frame.deallocated_bytes).max(0.0)),
    );
    table_set(state, table, "events", events);
    table
}

fn add_measured_call_event(state: &mut LuaState) -> LuaResult<u32> {
    let Some(name) = val_to_string(state, stack_val(state, 1)) else {
        return Ok(0);
    };
    let (allocated_now, deallocated_now) = gc_byte_counters(state);
    let mut sim = borrow_state_mut(state)?;
    if let Some(frame) = sim.profiler_measured_calls.last_mut() {
        frame.events.push(MeasuredCallEvent {
            name,
            elapsed_ms: profiler_now_ms(),
            allocated_bytes: (allocated_now - frame.allocated_bytes).max(0.0),
            deallocated_bytes: (deallocated_now - frame.deallocated_bytes).max(0.0),
        });
    }
    Ok(0)
}

fn c_addon_profiler_is_enabled(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Bool(true));
    Ok(1)
}

fn c_addon_profiler_check_for_performance_message(state: &mut LuaState) -> LuaResult<u32> {
    let message = {
        let sim = borrow_state(state)?;
        find_performance_message(&sim)
    };
    if let Some(message) = message {
        return push_performance_message(state, message);
    }
    Ok(0)
}
