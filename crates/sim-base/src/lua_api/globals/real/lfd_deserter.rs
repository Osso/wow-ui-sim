use crate::lua_api::methods::borrow_state;
use crate::lua_api::state::SimState;
use rilua::LuaResult;
use rilua::Val;
use rilua::vm::state::LuaState;

pub fn get_random_cooldown_expiration(state: &mut LuaState) -> LuaResult<u32> {
    push_deadline(state, |sim| sim.lfd_random_cooldown_expiration)
}

pub fn active(sim: &SimState, deadline: Option<f64>) -> Option<f64> {
    deadline.filter(|deadline| *deadline > sim.clock_elapsed().as_secs_f64())
}

pub fn push_deadline(
    state: &mut LuaState,
    deadline: impl Fn(&SimState) -> Option<f64>,
) -> LuaResult<u32> {
    let expiration = {
        let sim = borrow_state(state)?;
        active(&sim, deadline(&sim))
    };
    state.push(expiration.map_or(Val::Nil, Val::Num));
    Ok(1)
}
