//! Retail and Forever ChatInfoDocumentation.lua:406–418. INFERRED R88h123.
//! Decoration membership is supplied independently of the local active season.
use super::{FromStack, TableBuilder, borrow_state, borrow_state_mut, register_methods};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    register_methods(
        state,
        "C_ChatInfo",
        &[("IsTimerunningPlayer", is_timerunning_player)],
    )
}

pub(super) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder.set_function("SetChatTimerunningPlayer", set_timerunning_player)
}

fn is_timerunning_player(state: &mut LuaState) -> LuaResult<u32> {
    let guid = Option::<String>::from_stack(state, 1)?;
    let member = {
        let sim = borrow_state(state)?;
        guid.is_some_and(|guid| {
            sim.scenario_observations
                .chat_timerunning_players
                .contains(&guid)
        })
    };
    state.push(Val::Bool(member));
    Ok(1)
}

fn set_timerunning_player(state: &mut LuaState) -> LuaResult<u32> {
    let guid = String::from_stack(state, 1)?;
    let enabled = bool::from_stack(state, 2)?;
    let mut sim = borrow_state_mut(state)?;
    let players = &mut sim.scenario_observations.chat_timerunning_players;
    if enabled {
        players.insert(guid);
    } else {
        players.remove(&guid);
    }
    Ok(0)
}
