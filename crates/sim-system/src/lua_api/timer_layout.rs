//! rilua RustFn equivalents: C_Timer API, layout bridge, and string.format patch.
//!
//! # Timer API (C_Timer)
//!
//! Mirrors `globals/timer_api.rs` but uses rilua's `RustFn` (stateless function
//! pointers) instead of mlua closures. Because `RustFn = fn(&mut LuaState) ->
//! LuaResult<u32>` cannot capture `Rc<RefCell<SimState>>`, state is accessed via
//! `state.app_data::<WowLuaAppData>()`.  Timer callbacks are stored in a rilua
//! registry table (`__rilua_timer_callbacks`, keyed by timer ID) so GC keeps them
//! alive without mlua RegistryKeys.
//!
//! # OnUpdate dispatch
//!
//! Already implemented in `script_helpers::dispatch_on_update`. No
//! additional RustFns are needed here; callers use that function directly.
//!
//! # Layout bridge
//!
//! `GetFrameRect` and the individual edge/size queries are provided as RustFns
//! that accept a frame-backed table as `self` (argument 1) and return WoW
//! UI-coordinate values.  They mirror `frame/methods/methods_rect.rs` but use
//! rilua state access via `methods::borrow_state`.
//!
//! # String format
//!
//! `register_string_format` patches `string.format` in the rilua VM with a
//! Lua-level shim (loaded via `rilua::Lua::exec`) that handles `%F` and
//! positional arguments (`%1$s`).  Since the format logic is pure string
//! manipulation it can live entirely in Lua; the Rust implementation in
//! `string_format.rs` stays on the mlua side only.

use crate::lua_api::env::WowLuaAppData;
use crate::lua_api::methods::borrow_state;
use crate::lua_api::methods::table_get;
use crate::lua_api::methods::{call_function_state, create_table, table_set};
use crate::lua_api::next_timer_id;
use crate::lua_bridge::{TableBuilder, stack_val};
use rilua::LuaResult;
use rilua::Val;
use rilua::runtime_error;
use rilua::vm::callinfo::TaintName;
use rilua::vm::state::LuaState;
pub use sim_base::lua_api::timer_layout::RiluaPendingTimer;
use sim_base::lua_api::timer_layout::TIMER_CALLBACKS_KEY;
pub(super) use sim_base::lua_api::timer_layout::TIMER_CONTAINER_FUNCTION;
pub(super) use sim_base::lua_api::timer_layout::TIMER_CONTAINER_OBJECT;
#[cfg(feature = "client-wrath")]
pub(crate) use sim_base::lua_api::timer_layout::defer_rust_event;
pub(crate) use sim_base::lua_api::timer_layout::function_container_data;
pub use sim_base::lua_api::timer_layout::get_timer_callback;
pub(crate) use sim_base::lua_api::timer_layout::store_timer_callback;
use sim_base::lua_api::timer_layout::timer_callback_table;
use std::time::Duration;

// ── Constants ────────────────────────────────────────────────────────────────

/// Maximum allowed timer duration in seconds ((2^32 - 1) / 1000).
const MAX_TIMER_SECS: f64 = (u32::MAX as f64) / 1000.0;

/// Earlier Retail profiles retain their pre-R88y dual-publication route. Evidence: pr46-49-decomp-answers.md, sections R88y.
pub const LEGACY_RETAIL_TIMER_FLAGS: u8 = 3;

/// Key of the callback argument in the callback table. Timer ids are positive.
fn argument_key(timer_id: u64) -> f64 {
    -(timer_id as f64)
}

/// Keep the callback argument of a pending timer alive: `RiluaPendingTimer` is not visible to the collector.
fn store_callback_argument(state: &mut LuaState, timer: &RiluaPendingTimer) -> LuaResult<()> {
    let Some(argument) = timer.callback_arg else {
        return Ok(());
    };
    let table = timer_callback_table(state);
    if let Some(callbacks) = state.gc.tables.get_mut(table) {
        let key = Val::Num(argument_key(timer.id));
        callbacks.raw_set(key, argument, &state.gc.string_arena)?;
    }
    state.gc.barrier_back(table);
    Ok(())
}

/// Remove a timer callback and its argument from the registry table (called after firing/cancel).
pub fn remove_timer_callback(state: &mut LuaState, timer_id: u64) {
    if super::handler_timing::is_enabled() {
        if let Some(app) = state.app_data::<WowLuaAppData>() {
            app.sim_state
                .borrow_mut()
                .timer_callback_sources
                .remove(&timer_id);
        }
    }
    let key_ref = state
        .gc
        .intern_string_static(TIMER_CALLBACKS_KEY.as_bytes());
    let registry = state.gc.tables.get(state.registry);
    let Some(reg) = registry else { return };
    let callback_table = match reg.get_str(key_ref, &state.gc.string_arena) {
        Val::Table(t) => t,
        _ => return,
    };
    if let Some(t) = state.gc.tables.get_mut(callback_table) {
        for key in [timer_id as f64, argument_key(timer_id)] {
            let _ = t.raw_set(Val::Num(key), Val::Nil, &state.gc.string_arena);
        }
        t.clear_slot_taint_int(timer_id as i64);
    }
    state.gc.barrier_back(callback_table);
}

/// The source of the code that registered a timer.
pub(crate) fn timer_callback_taint(state: &mut LuaState, timer_id: u64) -> Option<TaintName> {
    let table = timer_callback_table(state);
    let callbacks = state.gc.tables.get(table)?;
    callbacks.get_slot_taint_int(timer_id as i64).cloned()
}

// ── Validation ───────────────────────────────────────────────────────────────

fn validate_seconds(seconds: f64) -> LuaResult<f64> {
    if seconds < 0.0 || seconds > MAX_TIMER_SECS || seconds.is_nan() || seconds.is_infinite() {
        return Err(runtime_error("bad argument #1 (invalid duration)"));
    }
    Ok(seconds)
}

/// The container of the callback at `index`: a plain function gets one.
fn extract_timer_callback(state: &mut LuaState, index: i32) -> LuaResult<Val> {
    let callback = stack_val(state, index);
    if matches!(callback, Val::Function(_)) {
        let namespace = crate::c_api::ensure_namespace(state, "C_FunctionContainers")?;
        let create = table_get(state, Val::Table(namespace), "CreateCallback");
        return call_function_state(state, create, &[callback]);
    }
    if function_container_data(state, callback).is_some() {
        return Ok(callback);
    }
    Err(runtime_error(format!(
        "bad argument #{index} (function or callback expected)"
    )))
}

fn create_timer_container_proxy(state: &mut LuaState, container: Val) -> LuaResult<Val> {
    let Some((objects, backing, _)) = function_container_data(state, container) else {
        return Err(runtime_error("timer callback container is unavailable"));
    };
    let constructor = table_get(state, Val::Table(state.global), "newproxy");
    let proxy = call_function_state(state, constructor, &[container])?;
    let Val::Table(map) = objects else {
        unreachable!()
    };
    state
        .gc
        .tables
        .get_mut(map)
        .ok_or_else(|| runtime_error("function container map was collected"))?
        .raw_set(proxy, backing, &state.gc.string_arena)?;
    state.gc.barrier_back(map);
    Ok(proxy)
}

fn timer_container_handle_list(state: &mut LuaState, backing: Val) -> Val {
    let handles = table_get(state, backing, "_timerHandles");
    if matches!(handles, Val::Table(_)) {
        return handles;
    }
    let handles = create_table(state);
    table_set(state, backing, "_timerHandles", handles);
    handles
}

fn bind_timer_container_handle(state: &mut LuaState, container: Val, handle: Val) -> LuaResult<()> {
    let Some((_, backing, _)) = function_container_data(state, container) else {
        return Err(runtime_error("timer callback container is unavailable"));
    };
    let Val::Table(list) = timer_container_handle_list(state, backing) else {
        unreachable!()
    };
    let len = state
        .gc
        .tables
        .get(list)
        .map_or(0, |table| table.len(&state.gc.string_arena));
    state
        .gc
        .tables
        .get_mut(list)
        .ok_or_else(|| runtime_error("timer handles were collected"))?
        .raw_set(Val::Num((len + 1) as f64), handle, &state.gc.string_arena)?;
    state.gc.barrier_back(list);
    let id = table_get(state, handle, "__id");
    let fields = crate::c_api::c_function_containers::public_fields(state, backing);
    table_set(state, fields, "__id", id);
    Ok(())
}

fn registration_result(state: &mut LuaState, id: u64, callback: Val) -> LuaResult<(Val, Val)> {
    let handle = create_timer_handle_table(state, id)?;
    bind_timer_container_handle(state, callback, handle)?;
    let proxy = create_timer_container_proxy(state, callback)?;
    Ok((callback, proxy))
}

// ── C_Timer.After ────────────────────────────────────────────────────────────

/// `C_Timer.After(seconds, callback)` — one-shot timer, no handle returned.
///
/// Accepts non-negative `seconds` and a function or a `LuaFunctionContainer`.
/// The callback is stored in `__rilua_timer_callbacks[id]` and a pending timer is pushed onto
/// `SimState.rilua_timers`.
pub fn timer_after(state: &mut LuaState) -> LuaResult<u32> {
    let seconds = parse_after_seconds(state)?;
    let callback = extract_timer_callback(state, 2)?;
    enqueue_after_timer(state, seconds, callback)?;
    Ok(0)
}

fn parse_after_seconds(state: &LuaState) -> LuaResult<f64> {
    match stack_val(state, 1) {
        Val::Num(seconds) => Ok(seconds.max(0.0)),
        value => Err(runtime_error(format!(
            "bad argument #1 to 'After' (number expected, got {})",
            value.type_name()
        ))),
    }
}

fn enqueue_after_timer(state: &mut LuaState, seconds: f64, callback: Val) -> LuaResult<()> {
    let id = next_timer_id(state)?;
    store_timer_callback(state, id, callback);
    let fire_at = borrow_state(state)?.clock_now() + Duration::from_secs_f64(seconds);
    let app = state
        .app_data::<WowLuaAppData>()
        .ok_or_else(|| runtime_error("missing WowLuaAppData"))?;
    let sim = app.sim_state.borrow();
    let owner_addon = sim.loading_addon_index.or(sim.executing_addon_index);
    drop(sim);
    app.sim_state
        .borrow_mut()
        .rilua_timers
        .push_back(RiluaPendingTimer {
            id,
            fire_at,
            interval: None,
            remaining: None,
            cancelled: false,
            owner_addon,
            callback_receives_timer: false,
            callback_arg: None,
        });
    Ok(())
}

// ── Timer handle table ───────────────────────────────────────────────────────

/// Create a timer handle table with a `:Cancel()` method.
///
/// The table has a `__id` field (the timer ID as a number) and a `Cancel`
/// function that nils out the callback entry, marking the timer as cancelled.
pub(crate) fn create_timer_handle_table(state: &mut LuaState, timer_id: u64) -> LuaResult<Val> {
    let handle = TableBuilder::new(state)
        .set("__id", timer_id)?
        .set_function("Cancel", timer_handle_cancel)?
        .build();
    Ok(handle)
}

/// `:Cancel()` method on timer handle tables.
///
/// Reads `self.__id`, then nils the corresponding entry in `__rilua_timer_callbacks`.
fn timer_handle_cancel(state: &mut LuaState) -> LuaResult<u32> {
    let self_val = stack_val(state, 1);
    let Val::Table(table_ref) = self_val else {
        return Err(runtime_error("Cancel: expected table self"));
    };
    let id_key = state.gc.intern_string(b"__id");
    let id_val = state
        .gc
        .tables
        .get(table_ref)
        .map(|t| t.get_str(id_key, &state.gc.string_arena))
        .unwrap_or(Val::Nil);
    let Val::Num(id_f) = id_val else {
        return Ok(0);
    };
    let timer_id = id_f as u64;
    remove_timer_callback(state, timer_id);
    // Also mark cancelled in the rilua timer queue (best-effort: iterate and flip flag).
    let app = state
        .app_data::<WowLuaAppData>()
        .ok_or_else(|| runtime_error("missing WowLuaAppData"))?;
    let mut sim = app.sim_state.borrow_mut();
    for t in sim.rilua_timers.iter_mut() {
        if t.id == timer_id {
            t.cancelled = true;
            break;
        }
    }
    Ok(0)
}

// ── Shared timer helpers ─────────────────────────────────────────────────────

/// Parse and validate the seconds argument (stack index 1) for `NewTicker`/`NewTimer`.
fn parse_validated_seconds(state: &LuaState, fn_name: &str) -> LuaResult<f64> {
    match stack_val(state, 1) {
        Val::Num(n) => validate_seconds(n),
        got => Err(runtime_error(format!(
            "bad argument #1 to '{fn_name}' (number expected, got {})",
            got.type_name()
        ))),
    }
}

/// Read the current addon index and enqueue `timer` onto `rilua_timers`.
fn enqueue_timer(state: &mut LuaState, mut timer: RiluaPendingTimer) -> LuaResult<()> {
    store_callback_argument(state, &timer)?;
    let app = state
        .app_data::<WowLuaAppData>()
        .ok_or_else(|| runtime_error("missing WowLuaAppData"))?;
    let mut sim = app.sim_state.borrow_mut();
    timer.owner_addon = sim.loading_addon_index.or(sim.executing_addon_index);
    sim.rilua_timers.push_back(timer);
    Ok(())
}

// ── C_Timer.NewTicker ────────────────────────────────────────────────────────

/// `C_Timer.NewTicker(seconds, callback, iterations?)` — repeating timer.
pub fn timer_new_ticker(state: &mut LuaState) -> LuaResult<u32> {
    let seconds = parse_validated_seconds(state, "NewTicker")?;
    let callback = extract_timer_callback(state, 2)?;
    let iterations = parse_ticker_iterations(state);
    schedule_ticker(state, seconds, callback, iterations)?;
    Ok(1)
}

fn parse_ticker_iterations(state: &LuaState) -> Option<i32> {
    match stack_val(state, 3) {
        Val::Num(iterations) => Some(iterations as i32),
        _ => None,
    }
}

fn schedule_ticker(
    state: &mut LuaState,
    seconds: f64,
    callback: Val,
    iterations: Option<i32>,
) -> LuaResult<()> {
    let id = next_timer_id(state)?;
    store_timer_callback(state, id, callback);
    let (return_value, callback_arg) = registration_result(state, id, callback)?;
    let interval = Duration::from_secs_f64(seconds);
    let timer = RiluaPendingTimer {
        id,
        fire_at: borrow_state(state)?.clock_now() + interval,
        interval: Some(interval),
        remaining: iterations,
        cancelled: false,
        owner_addon: None,
        callback_receives_timer: true,
        callback_arg: Some(callback_arg),
    };
    enqueue_timer(state, timer)?;
    state.push(return_value);
    Ok(())
}

// ── C_Timer.NewTimer ─────────────────────────────────────────────────────────

/// `C_Timer.NewTimer(seconds, callback)` — one-shot timer.
pub fn timer_new_timer(state: &mut LuaState) -> LuaResult<u32> {
    let seconds = parse_validated_seconds(state, "NewTimer")?;
    let callback = extract_timer_callback(state, 2)?;
    schedule_one_shot_timer(state, seconds, callback)?;
    Ok(1)
}

fn schedule_one_shot_timer(state: &mut LuaState, seconds: f64, callback: Val) -> LuaResult<()> {
    let id = next_timer_id(state)?;
    store_timer_callback(state, id, callback);
    let (return_value, callback_arg) = registration_result(state, id, callback)?;
    let timer = RiluaPendingTimer {
        id,
        fire_at: borrow_state(state)?.clock_now() + Duration::from_secs_f64(seconds),
        interval: None,
        remaining: None,
        cancelled: false,
        owner_addon: None,
        callback_receives_timer: true,
        callback_arg: Some(callback_arg),
    };
    enqueue_timer(state, timer)?;
    state.push(return_value);
    Ok(())
}

#[cfg(not(feature = "timed-signal-maps"))]
pub fn mark_timed_signal_map_factory_removed(state: &mut LuaState) -> LuaResult<()> {
    // Keep namespace lookup from fabricating an unsupported factory.
    let c_timer_ref = crate::c_api::ensure_namespace(state, "C_Timer")?;
    crate::c_api::mark_namespace_keys_removed(state, c_timer_ref, &["NewTimedSignalMap"]);
    Ok(())
}
