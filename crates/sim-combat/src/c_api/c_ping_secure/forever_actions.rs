use crate::lua_api::methods::borrow_state_mut;
use crate::lua_bridge::FromStack;
use crate::lua_bridge::TableBuilder;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, runtime_error};
use sim_base::c_api::c_ping_secure::forever_actions::ActionKind;

// PingConstantsDocumentation.lua:56–64.
const ACTION_READY: u8 = 6;
const ACTION_NOT_READY: u8 = 9;
pub const FAILED_UNSPECIFIED: u8 = 7;

pub fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder.set_function("SetPingActionObservation", supply_action)
}

fn supply_action(state: &mut LuaState) -> LuaResult<u32> {
    let kind = match String::from_stack(state, 1)?.as_str() {
        "itemID" => ActionKind::Item,
        "spellID" => ActionKind::Spell,
        "spellCategoryID" => ActionKind::Category,
        _ => return Err(runtime_error("expected a player ping action kind")),
    };
    let id = u32::from_stack(state, 2)?;
    let subject = u32::from_stack(state, 3)?;
    if id == 0 || !(u32::from(ACTION_READY)..=u32::from(ACTION_NOT_READY)).contains(&subject) {
        return Err(runtime_error(
            "expected positive ID and action ping subject",
        ));
    }
    borrow_state_mut(state)?
        .ping_action_observations
        .0
        .insert((kind, id), subject as u8);
    Ok(0)
}
