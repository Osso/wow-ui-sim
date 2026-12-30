//! The faction choice of a player of a neutral race (`DestinyFrame`).

use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string};
use crate::lua_api::timer_layout::defer_rust_event;
use crate::lua_bridge::FromStack;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};

pub(crate) fn register(lua: &mut rilua::Lua) -> crate::Result<()> {
    LuaApiMut::register_function(lua, "NeutralPlayerSelectFaction", select_faction)?;
    Ok(())
}

/// `NeutralPlayerSelectFaction(1 Horde | 2 Alliance)`: the arguments of the two buttons of
/// `DestinyFrame.xml`. INFERRED: the server refuses every other number and a second choice.
fn select_faction(state: &mut LuaState) -> LuaResult<u32> {
    let faction = match i32::from_stack(state, 1)? {
        1 => Some("Horde"),
        2 => Some("Alliance"),
        _ => None,
    };
    let is_accepted = faction.is_some() && borrow_state(state)?.player.faction() == "Neutral";
    if is_accepted {
        borrow_state_mut(state)?.player.joined_faction = faction;
    }
    let reply = if is_accepted { accept } else { refuse };
    defer_rust_event(state, reply, "NEUTRAL_FACTION_SELECT_RESULT")?;
    Ok(0)
}

fn accept(state: &mut LuaState) -> LuaResult<u32> {
    let player = create_string(state, "player");
    dispatch_event_now(state, "UNIT_FACTION", &[player])?;
    dispatch_event_now(state, "NEUTRAL_FACTION_SELECT_RESULT", &[Val::Bool(true)])?;
    Ok(0)
}

fn refuse(state: &mut LuaState) -> LuaResult<u32> {
    dispatch_event_now(state, "NEUTRAL_FACTION_SELECT_RESULT", &[Val::Bool(false)])?;
    Ok(0)
}
