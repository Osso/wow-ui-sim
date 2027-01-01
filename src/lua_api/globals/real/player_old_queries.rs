//! Old player globals of every client except Wrath that no stock file calls (clean-room answer 651l).

use crate::c_api::helpers::checked;
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::borrow_state;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, RustFn, Val};

const FUNCTIONS: &[(&str, RustFn)] = &[
    ("IsPlayerNeutral", is_player_neutral),
    // It asks the server for a trainer window. INFERRED: without a trainer no answer comes.
    ("OpenTrainer", checked::<()>),
    ("UpdateInventoryAlertStatus", update_inventory_alerts),
];

pub(crate) fn register(lua: &mut rilua::Lua) -> LuaResult<()> {
    FUNCTIONS
        .iter()
        .try_for_each(|&(name, function)| LuaApiMut::register_function(lua, name, function))
}

/// A race of both factions whose player has not joined one.
fn is_player_neutral(state: &mut LuaState) -> LuaResult<u32> {
    let neutral = borrow_state(state)?.player.faction() == "Neutral";
    state.push(Val::Bool(neutral));
    Ok(1)
}

/// VERIFIED: the durability event comes also without a change. `GetInventoryAlertStatus` reads the
/// equipment itself, so no stored alert can change here.
fn update_inventory_alerts(state: &mut LuaState) -> LuaResult<u32> {
    dispatch_event_now(state, "UPDATE_INVENTORY_DURABILITY", &[])?;
    Ok(0)
}
