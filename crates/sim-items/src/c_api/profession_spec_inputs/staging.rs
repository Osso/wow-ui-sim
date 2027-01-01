//! INFERRED R88h119: profession specialization editing begins with a per-config
//! baseline of supplied path ranks. StageConfig is idempotent while editing;
//! changes remain visible until the user commits or rolls back that config.
#[cfg(modern_retail_api)]
use super::ProfessionSpecInputs;
#[cfg(modern_retail_api)]
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
#[cfg(modern_retail_api)]
use crate::lua_api::methods::borrow_state_mut;
#[cfg(modern_retail_api)]
use crate::lua_bridge::FromStack;
#[cfg(modern_retail_api)]
use rilua::LuaResult;
#[cfg(modern_retail_api)]
use rilua::Val;
#[cfg(modern_retail_api)]
use rilua::vm::state::LuaState;
#[cfg(modern_retail_api)]
pub fn stage(state: &mut LuaState) -> LuaResult<u32> {
    let id = Option::<i32>::from_stack(state, 1)?;
    let success = match id {
        Some(id) => borrow_state_mut(state)?.profession_spec_inputs.stage(id),
        None => false,
    };
    state.push(Val::Bool(success));
    Ok(1)
}
#[cfg(modern_retail_api)]
pub fn finish_edit(
    state: &mut LuaState,
    update: fn(&mut ProfessionSpecInputs, i32) -> bool,
) -> LuaResult<u32> {
    let id = i32::from_stack(state, 1)?;
    let success = update(&mut borrow_state_mut(state)?.profession_spec_inputs, id);
    if success {
        dispatch_event_now(state, "TRAIT_CONFIG_UPDATED", &[Val::Num(f64::from(id))])?;
    }
    state.push(Val::Bool(success));
    Ok(1)
}
