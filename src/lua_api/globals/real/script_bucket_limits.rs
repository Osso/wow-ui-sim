//! `GetScriptBucketThrottleLimits`: one fresh table (count 1).
//!
//! VERIFIED (keepmodels86 answer:10-12, Retail): the getter returns
//! one table with the four `luaScriptBucketThrottle*` keys in order;
//! it does NOT read CVars verbatim at call time — it reads four stored
//! int64 tick globals, converting ticks*1000/frequency (wrap in
//! product, trunc to int32 ms), re-reading frequency per conversion,
//! loading tick globals fresh each call. Setters convert ms input to
//! ticks and store; a shared apply keeps a shadow minimum. Defaults
//! 800/500/20000/1000: UNKNOWN in the searched trees (answer:11).
//!
//! Simulator model: the stored tick globals are not modeled, so the
//! getter reads the modeled CVar storage and truncates to int32 ms.
//! This keeps the published shape and the registered defaults
//! (R88bn), but a bare `SetCVar` is visible on the next call here,
//! whereas natively it is INFERRED visible only after setter/apply
//! rewrites the ticks (answer:12) — a known divergence. Published
//! only for the `retail-12-1-5` epoch, matching the retired PTR
//! mock's gate.

use crate::lua_api::methods::{borrow_state, create_table, table_set_static};
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val, runtime_error};

const LIMIT_CVARS: [&str; 4] = [
    "luaScriptBucketThrottleMaxMsPerSecondNormal",
    "luaScriptBucketThrottleMaxMsPerSecondRestricted",
    "luaScriptBucketThrottleMaxMsBurstNormal",
    "luaScriptBucketThrottleMaxMsBurstRestricted",
];

fn limit_value(state: &LuaState, name: &str) -> LuaResult<f64> {
    let raw = borrow_state(state)?.cvars.get(name);
    let parsed = raw
        .as_deref()
        .and_then(|value| value.trim().parse::<f64>().ok())
        .filter(|value| value.is_finite());
    // VERIFIED tick conversion truncates to int32 ms (answer:11);
    // stored tick values are not modeled (see module doc).
    parsed
        .map(|value| f64::from(value as i32))
        .ok_or_else(|| runtime_error(format!("script bucket limit CVar {name} is not numeric")))
}

fn get_script_bucket_throttle_limits(state: &mut LuaState) -> LuaResult<u32> {
    let mut values = [0.0; 4];
    for (slot, name) in values.iter_mut().zip(LIMIT_CVARS) {
        *slot = limit_value(state, name)?;
    }
    let result = create_table(state);
    for (name, value) in LIMIT_CVARS.iter().zip(values) {
        table_set_static(state, result, name, Val::Num(value));
    }
    state.push(result);
    Ok(1)
}

pub fn register_all(lua: &mut rilua::Lua) -> LuaResult<()> {
    let state = lua.state_mut();
    table_set_rust_fn_static(
        state,
        state.global,
        "GetScriptBucketThrottleLimits",
        get_script_bucket_throttle_limits,
    )
}
