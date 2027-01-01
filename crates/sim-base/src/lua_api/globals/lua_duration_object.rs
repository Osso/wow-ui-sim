//! LuaDurationObject userdata type for WoW duration tracking.

pub mod core;
#[cfg(any(
    feature = "retail-12-0-5",
    feature = "client-wowforever",
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary"
))]
pub mod formatting;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

pub struct DurationObject;

// ── Method bodies ─────────────────────────────────────────────────────────────

pub fn is_duration_object(state: &LuaState, object: Val) -> bool {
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

pub fn require_duration(state: &mut LuaState, index: i32) -> LuaResult<Val> {
    let object = crate::lua_bridge::stack_val(state, index);
    if is_duration_object(state, object) {
        return Ok(object);
    }
    Err(rilua::runtime_error(format!(
        "expected LuaDurationObject at argument {index}"
    )))
}

/// Read the timing of a native object into the cooldown widget without calling Lua getters.
pub fn read_cooldown_widget_timing(state: &mut LuaState) -> LuaResult<[f64; 3]> {
    let object = require_duration(state, 2)?;
    core::read_widget_timing(state, object)
}

/// The elapsed fraction of a native object for a status bar, without calling Lua getters.
pub fn read_statusbar_elapsed_fraction(state: &mut LuaState, object: Val) -> LuaResult<f64> {
    core::read_widget_elapsed_fraction(state, object)
}

/// Inspect authenticated timing wrappers without exposing their payloads.
pub fn duration_has_secret_values(state: &LuaState, value: Val) -> bool {
    core::has_secret_values(state, value)
}
