use crate::lua_bridge::FromStack;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
use sim_system::lua_api::globals::real::essence::read_partial_power;
pub(crate) use sim_system::lua_api::globals::real::essence::tick;

pub(crate) fn partial_power(state: &mut LuaState) -> LuaResult<u32> {
    // Retail UnitDocumentation.lua:2528–2544; raw pip units from EssenceFramePlayer.lua:23–24.
    #[cfg(feature = "retail-12-0-7")]
    let unit = crate::lua_api::unsupported_unit_inputs::authenticate_unit_arguments(state)?;
    #[cfg(not(feature = "retail-12-0-7"))]
    let unit = String::from_stack(state, 1)?;
    let power = Option::<i32>::from_stack(state, 2)?;
    let _unmodified = Option::<bool>::from_stack(state, 3)?;
    let partial = read_partial_power(state, &unit, power)?;
    state.push(Val::Num(partial));
    Ok(super::unit_secret_predicates::finish_power(
        state, &unit, power, 1,
    ))
}
