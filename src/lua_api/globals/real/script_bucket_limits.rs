//! `GetScriptBucketThrottleLimits`: fresh table read from CVar storage.
//!
//! VERIFIED (R88bn, Retail 70688 / Forever 70707): the four throttle
//! CVars register with defaults 800/500/20000/1000. INFERRED: the getter
//! publishes those same CVar values verbatim, so a `SetCVar` is visible
//! on the next call. Published only for the `retail-12-1-5` epoch,
//! matching the retired PTR mock's gate.
//! Tick-global identity (keepmodels86 answer:10-12, Retail): the native
//! getter reads four stored int64 tick globals (ticks*1000/frequency,
//! trunc int32 ms), not CVars verbatim; defaults UNKNOWN there. Whether
//! the field values are tick-converted or CVar-verbatim stays UNKNOWN
//! in the simulator model below: no int cast is applied.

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
    parsed.ok_or_else(|| runtime_error(format!("script bucket limit CVar {name} is not numeric")))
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
