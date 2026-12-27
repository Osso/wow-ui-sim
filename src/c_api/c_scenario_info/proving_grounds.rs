//! `C_Scenario.GetProvingGroundsInfo`: medal index, current wave, last wave and duration.
//! VERIFIED on Mists (clean room answer 345, part 3a); INFERRED on Retail, PTR and Forever from
//! `ScenarioTimerMixin:CheckTimers`.

use crate::c_api::ensure_namespace;
use crate::lua_api::methods::borrow_state;
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    let namespace = ensure_namespace(state, "C_Scenario")?;
    table_set_rust_fn_static(
        state,
        namespace,
        "GetProvingGroundsInfo",
        proving_grounds_info,
    )
}

fn proving_grounds_info(state: &mut LuaState) -> LuaResult<u32> {
    let wave = borrow_state(state)?.scenario_presentation.proving_grounds;
    let values = wave.map_or([0.0; 4], |wave| {
        [
            f64::from(wave.medal_index),
            f64::from(wave.current_wave),
            f64::from(wave.max_wave),
            wave.duration_seconds,
        ]
    });
    for value in values {
        state.push(Val::Num(value));
    }
    Ok(4)
}
