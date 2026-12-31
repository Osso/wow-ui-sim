//! LuaDurationObject userdata type for WoW duration tracking.

pub(crate) mod core;
#[cfg(any(
    feature = "retail-12-0-5",
    feature = "client-wowforever",
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary"
))]
pub(crate) mod formatting;

use crate::lua_api::methods::{call_function_state, create_table, table_set_static};
use rilua::LuaApiMut;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

pub(crate) struct DurationObject;

// ── Public entry point ────────────────────────────────────────────────────────

/// Register `C_DurationUtil.CreateDuration` and, before Retail 12.0.7,
/// `C_DurationUtil.GetCurrentTime` in the Lua globals.
///
/// If `C_DurationUtil` already exists as a table it is reused; otherwise a new
/// one is created.  `GetCurrentTime` is only written if the key is currently
/// nil (matching the master behaviour).
pub fn register_lua_duration_object(lua: &mut rilua::Lua) -> crate::Result<()> {
    let state = lua.state_mut();
    ensure_type(state)?;
    let namespace = duration_namespace(state);
    install_duration_factories(state, namespace);
    install_legacy_current_time(state, namespace);
    Ok(())
}

fn duration_namespace(state: &mut LuaState) -> Val {
    let global = Val::Table(state.global);
    let existing = crate::lua_api::methods::table_get(state, global, "C_DurationUtil");
    if let Val::Table(_) = existing {
        return existing;
    }
    let namespace = create_table(state);
    crate::lua_api::methods::table_set(state, global, "C_DurationUtil", namespace);
    namespace
}

fn install_duration_factories(state: &mut LuaState, namespace: Val) {
    let create_fn = make_closure(state, "C_DurationUtil.CreateDuration", create_duration);
    table_set_static(state, namespace, "CreateDuration", create_fn);
    // The shared modeled provider also serves existing Classic/earlier callers.
    let create_clock_fn = make_closure(
        state,
        "C_DurationUtil.CreateManualClock",
        crate::c_api::duration_clock::create,
    );
    table_set_static(state, namespace, "CreateManualClock", create_clock_fn);
}

fn install_legacy_current_time(state: &mut LuaState, namespace: Val) {
    let existing = crate::lua_api::methods::table_get(state, namespace, "GetCurrentTime");
    if existing == Val::Nil && !cfg!(feature = "retail-12-0-7") {
        let get_time_fn = make_closure(state, "C_DurationUtil.GetCurrentTime", get_current_time);
        table_set_static(state, namespace, "GetCurrentTime", get_time_fn);
    }
}

/// Create a new `LuaDurationObject` table value for callers that expose
/// duration objects through other namespaces such as `C_ActionBar`.
pub(crate) fn new_duration_object_value(state: &mut LuaState) -> Val {
    new_duration_object(state)
}

/// Push a duration snapshot using the same validated setter exposed to Lua.
pub(crate) fn push_timed_duration_object(
    state: &mut LuaState,
    start: f64,
    seconds: f64,
) -> LuaResult<u32> {
    push_timed_duration_object_with_rate(state, start, seconds, 1.0)
}

pub(crate) fn push_timed_duration_object_with_rate(
    state: &mut LuaState,
    start: f64,
    seconds: f64,
    rate: f64,
) -> LuaResult<u32> {
    push_configured_duration_object(state, b"SetTimeFromStart", [start, seconds, rate])
}

/// Make the timing of the new object on the top of the stack secret.
#[cfg(feature = "player-cast-durations")]
pub(crate) fn hide_duration_timing(state: &mut LuaState) -> LuaResult<()> {
    let duration = state.stack_get(state.top - 1);
    core::hide_timing(state, duration)
}

/// Push a rate 1 snapshot that holds its end, not its start.
#[cfg(not(feature = "client-wrath"))]
pub(crate) fn push_duration_object_from_end(
    state: &mut LuaState,
    end: f64,
    seconds: f64,
) -> LuaResult<u32> {
    push_configured_duration_object(state, b"SetTimeFromEnd", [end, seconds, 1.0])
}

/// Leaves the new object on the stack, rooted while the setter runs.
fn push_configured_duration_object(
    state: &mut LuaState,
    setter: &[u8],
    [endpoint, seconds, rate]: [f64; 3],
) -> LuaResult<u32> {
    let duration = new_duration_object_value(state);
    state.push(duration);
    let key = state.gc.intern_string(setter);
    let set_time = state.gettable(duration, Val::Str(key))?;
    call_function_state(
        state,
        set_time,
        &[
            duration,
            Val::Num(endpoint),
            Val::Num(seconds),
            Val::Num(rate),
        ],
    )?;
    Ok(1)
}

// ── Metamethod / method implementations ──────────────────────────────────────

/// `C_DurationUtil.CreateDuration()` — returns a new duration proxy table.
fn create_duration(state: &mut LuaState) -> LuaResult<u32> {
    let obj = new_duration_object(state);
    state.push(obj);
    Ok(1)
}

/// `C_DurationUtil.GetCurrentTime()` — simulator elapsed time, matching GetTime.
fn get_current_time(state: &mut LuaState) -> LuaResult<u32> {
    let time = core::current_time(state)?;
    state.push(Val::Num(time));
    Ok(1)
}

// ── Method bodies ─────────────────────────────────────────────────────────────

pub(crate) fn is_duration_object(state: &LuaState, object: Val) -> bool {
    let Val::Userdata(reference) = object else {
        return false;
    };
    state
        .gc
        .userdata
        .get(reference)
        .and_then(|value| value.downcast_ref::<DurationObject>())
        .is_some()
}

pub(crate) fn require_duration(state: &mut LuaState, index: i32) -> LuaResult<Val> {
    let object = crate::lua_bridge::stack_val(state, index);
    if is_duration_object(state, object) {
        return Ok(object);
    }
    Err(rilua::runtime_error(format!(
        "expected LuaDurationObject at argument {index}"
    )))
}

fn m_assign(state: &mut LuaState) -> LuaResult<u32> {
    let target = require_duration(state, 1)?;
    let source = require_duration(state, 2)?;
    core::assign_state(state, source, target)?;
    Ok(0)
}

fn m_copy(state: &mut LuaState) -> LuaResult<u32> {
    let source = require_duration(state, 1)?;
    let obj = new_duration_object(state);
    state.push(obj);
    core::copy_state(state, source, obj)?;
    Ok(1)
}

fn m_get_clock(state: &mut LuaState) -> LuaResult<u32> {
    let object = crate::lua_bridge::stack_val(state, 1);
    let clock = core::read_clock_binding(state, object);
    state.push(clock);
    Ok(1)
}

fn m_set_clock(state: &mut LuaState) -> LuaResult<u32> {
    crate::c_api::duration_clock::authenticate_arguments(state)?;
    // Decode the authenticated clock argument before validating the receiver.
    let clock =
        rilua::table_security::unwrap_secret(state, crate::lua_bridge::stack_val(state, 2))?;
    let object = require_duration(state, 1)?;
    core::require_secret_access(state, object)?;
    core::write_clock_binding(state, object, clock);
    Ok(0)
}

/// Read the timing of a native object into the cooldown widget without calling Lua getters.
pub(crate) fn read_cooldown_widget_timing(state: &mut LuaState) -> LuaResult<[f64; 3]> {
    let object = require_duration(state, 2)?;
    core::read_widget_timing(state, object)
}

/// The elapsed fraction of a native object for a status bar, without calling Lua getters.
pub(crate) fn read_statusbar_elapsed_fraction(state: &mut LuaState, object: Val) -> LuaResult<f64> {
    core::read_widget_elapsed_fraction(state, object)
}

/// Inspect authenticated timing wrappers without exposing their payloads.
pub(crate) fn duration_has_secret_values(state: &LuaState, value: Val) -> bool {
    core::has_secret_values(state, value)
}

fn m_has_secret_values(state: &mut LuaState) -> LuaResult<u32> {
    let object = crate::lua_bridge::stack_val(state, 1);
    state.push(Val::Bool(duration_has_secret_values(state, object)));
    Ok(1)
}

// ── Internal helpers ──────────────────────────────────────────────────────────

/// Allocate a new duration userdata and initialize its private timing table.
fn new_duration_object(state: &mut LuaState) -> Val {
    ensure_type(state).expect("duration object protocol initialization");
    let object =
        crate::c_api::luaobject::allocate_object(state, "LuaDurationObject", DurationObject)
            .expect("duration object allocation");
    core::attach_slots(state, object).expect("duration object timing table");
    core::initialize(state, object);
    object
}

fn ensure_type(state: &mut LuaState) -> LuaResult<()> {
    let Some(prepared) = crate::c_api::luaobject::prepare_type(state, "LuaDurationObject")? else {
        return Ok(());
    };
    let methods = Val::Table(prepared.methods);
    install_lifecycle_methods(state, methods);
    install_query_methods(state, methods);
    core::register(state, methods);
    #[cfg(any(
        feature = "retail-12-0-5",
        feature = "client-wowforever",
        feature = "client-mists",
        feature = "client-era",
        feature = "client-anniversary"
    ))]
    formatting::register(state, methods);
    Ok(())
}

/// Install Assign and Copy — methods that write or clone the duration object.
fn install_lifecycle_methods(state: &mut LuaState, methods: Val) {
    install_method(
        state,
        methods,
        "Assign",
        "LuaDurationObject.Assign",
        m_assign,
    );
    install_method(state, methods, "Copy", "LuaDurationObject.Copy", m_copy);
    install_method(
        state,
        methods,
        "SetClock",
        "LuaDurationObject.SetClock",
        m_set_clock,
    );
}

/// Install duration query methods with local best-effort state.
fn install_query_methods(state: &mut LuaState, methods: Val) {
    install_method(
        state,
        methods,
        "GetClock",
        "LuaDurationObject.GetClock",
        m_get_clock,
    );
    install_method(
        state,
        methods,
        "HasSecretValues",
        "LuaDurationObject.HasSecretValues",
        m_has_secret_values,
    );
}

fn install_method(
    state: &mut LuaState,
    methods: Val,
    key: &'static str,
    closure_name: &'static str,
    func: rilua::RustFn,
) {
    let closure = make_closure(state, closure_name, func);
    table_set_static(state, methods, key, closure);
}

/// Wrap a `RustFn` in a `Closure::Rust` and return it as a `Val::Function`.
fn make_closure(state: &mut LuaState, name: &'static str, func: rilua::RustFn) -> Val {
    use rilua::vm::closure::{Closure, RustClosure};
    let closure = Closure::Rust(RustClosure::new(func, name));
    Val::Function(state.gc.alloc_closure(closure))
}
