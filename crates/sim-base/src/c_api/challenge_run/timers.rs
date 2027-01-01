use crate::lua_api::methods::borrow_state;
use crate::lua_api::methods::create_string;
use crate::lua_bridge::FromStack;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

#[derive(Debug, Clone)]
pub struct ElapsedTimer {
    pub name: String,
    pub kind: i32,
    pub elapsed: f64,
}

pub fn list(state: &mut LuaState) -> LuaResult<u32> {
    let ids: Vec<_> = borrow_state(state)?
        .challenge_run
        .timers
        .keys()
        .copied()
        .collect();
    for id in &ids {
        state.push(Val::Num(f64::from(*id)));
    }
    Ok(ids.len() as u32)
}

pub fn query(state: &mut LuaState) -> LuaResult<u32> {
    let id = i32::from_stack(state, 1)?;
    let timer = borrow_state(state)?.challenge_run.timers.get(&id).cloned();
    let Some(timer) = timer else { return Ok(0) };
    let name = create_string(state, &timer.name);
    state.push(name);
    state.push(Val::Num(timer.elapsed));
    state.push(Val::Num(f64::from(timer.kind)));
    Ok(3)
}
