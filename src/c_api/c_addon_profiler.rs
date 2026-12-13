//! C_AddOnProfiler: per-addon and application performance metrics.

#[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
use crate::lua_api::methods::call_function_state_multi;
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, create_table, table_get, table_set_num, val_to_string,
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
    #[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
    ("MeasureCall", c_addon_profiler_measure_call),
    #[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
    (
        "AddMeasuredCallEvent",
        c_addon_profiler_add_measured_call_event,
    ),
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

fn c_addon_profiler_is_enabled(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Bool(true));
    Ok(1)
}

#[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
fn c_addon_profiler_measure_call(state: &mut LuaState) -> LuaResult<u32> {
    // AddOnProfilerDocumentation.lua:131-147. INFERRED: errors propagate.
    let func = stack_val(state, 1);
    if !matches!(func, Val::Function(_)) {
        return Err(rilua::runtime_error("MeasureCall requires a function"));
    }
    let nargs = (state.top as i32 - state.base as i32).max(0) as usize;
    let args: Vec<Val> = (2..=nargs)
        .map(|index| stack_val(state, index as i32))
        .collect();
    let started = std::time::Instant::now();
    let bytes_before = state.gc.gc_state.total_bytes as u64;
    let previous = borrow_state_mut(state)?.measured_call.take();
    borrow_state_mut(state)?.measured_call = Some(crate::lua_api::state_types::MeasuredCallState {
        started: Some(started),
        bytes_before,
        events: Vec::new(),
    });
    let result = call_function_state_multi(state, func, &args);
    let current = borrow_state_mut(state)?.measured_call.take();
    borrow_state_mut(state)?.measured_call = previous;
    let returns = result?;
    let events = current.map(|call| call.events).unwrap_or_default();
    push_measured_results(state, started, bytes_before, events, returns)
}

#[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
fn push_measured_results(
    state: &mut LuaState,
    started: std::time::Instant,
    bytes_before: u64,
    events: Vec<crate::lua_api::state_types::MeasuredCallEvent>,
    returns: Vec<Val>,
) -> LuaResult<u32> {
    let elapsed = started.elapsed();
    let bytes_after = state.gc.gc_state.total_bytes as u64;
    let allocated = bytes_after.saturating_sub(bytes_before);
    let deallocated = bytes_before.saturating_sub(bytes_after);
    let results = build_measured_table(state, elapsed, allocated, deallocated, &events)?;
    let count = 1 + returns.len() as u32;
    state.push(results);
    for value in returns {
        state.push(value);
    }
    Ok(count)
}

#[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
fn build_measured_table(
    state: &mut LuaState,
    elapsed: std::time::Duration,
    allocated: u64,
    deallocated: u64,
    events: &[crate::lua_api::state_types::MeasuredCallEvent],
) -> LuaResult<Val> {
    let events_table = build_events_table(state, events)?;
    Ok(TableBuilder::new(state)
        .set("elapsedMilliseconds", elapsed.as_secs_f64() * 1000.0)?
        .set("elapsedTicks", elapsed.as_nanos() as f64)?
        .set("allocatedBytes", allocated as f64)?
        .set("deallocatedBytes", deallocated as f64)?
        .set("events", events_table)?
        .build())
}

#[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
fn build_events_table(
    state: &mut LuaState,
    events: &[crate::lua_api::state_types::MeasuredCallEvent],
) -> LuaResult<Val> {
    let table = create_table(state);
    let Val::Table(table_ref) = table else {
        return Ok(table);
    };
    for (index, event) in events.iter().enumerate() {
        let row = build_event_row(state, event)?;
        table_set_num(state, table_ref, (index + 1) as f64, row);
    }
    Ok(table)
}

#[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
fn build_event_row(
    state: &mut LuaState,
    event: &crate::lua_api::state_types::MeasuredCallEvent,
) -> LuaResult<Val> {
    Ok(TableBuilder::new(state)
        .set("name", event.name.clone())?
        .set("allocatedBytes", event.allocated_bytes as f64)?
        .set("deallocatedBytes", event.deallocated_bytes as f64)?
        .set("elapsedMilliseconds", event.elapsed_milliseconds)?
        .set("elapsedTicks", event.elapsed_ticks as f64)?
        .build())
}

#[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
fn measured_call_event_name(state: &LuaState) -> Option<String> {
    let Val::Str(value) = stack_val(state, 1) else {
        return None;
    };
    state
        .gc
        .string_arena
        .get(value)
        .and_then(|text| std::str::from_utf8(text.data()).ok())
        .map(str::to_owned)
}

#[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
fn snapshot_measured_call_event(
    state: &LuaState,
    call: &crate::lua_api::state_types::MeasuredCallState,
    name: String,
) -> crate::lua_api::state_types::MeasuredCallEvent {
    // AddOnProfilerCallEvent fields are snapshots at record time
    // (AddOnProfilerDocumentation.lua:169-178), not call totals.
    let bytes_now = state.gc.gc_state.total_bytes as u64;
    let elapsed = call
        .started
        .map_or(std::time::Duration::ZERO, |started| started.elapsed());
    crate::lua_api::state_types::MeasuredCallEvent {
        name,
        allocated_bytes: bytes_now.saturating_sub(call.bytes_before),
        deallocated_bytes: call.bytes_before.saturating_sub(bytes_now),
        elapsed_milliseconds: elapsed.as_secs_f64() * 1000.0,
        elapsed_ticks: elapsed.as_nanos() as u64,
    }
}

#[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
fn c_addon_profiler_add_measured_call_event(state: &mut LuaState) -> LuaResult<u32> {
    // AddOnProfilerDocumentation.lua:14-20: no-op outside a measured call.
    let Some(name) = measured_call_event_name(state) else {
        return Err(rilua::runtime_error(
            "AddMeasuredCallEvent requires a string name",
        ));
    };
    let mut sim = borrow_state_mut(state)?;
    if let Some(call) = sim.measured_call.as_mut() {
        let event = snapshot_measured_call_event(state, call, name);
        call.events.push(event);
    }
    Ok(0)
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
