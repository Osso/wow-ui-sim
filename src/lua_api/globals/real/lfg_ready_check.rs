//! Local LFG ready check and independent battleground queue observations.

use crate::lua_api::methods::borrow_state_mut;
use crate::lua_bridge::{FromStack, TableBuilder};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, runtime_error};

#[derive(Debug, Default)]
pub struct LfgReadyCheck {
    pub active: bool,
    pub battleground_names: Vec<Option<String>>,
    pub response: Option<bool>,
}

pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder.set_function("SetLFGReadyCheck", supply_ready_check)
}

fn supply_ready_check(state: &mut LuaState) -> LuaResult<u32> {
    let active = bool::from_stack(state, 1)?;
    let names_json = String::from_stack(state, 2)?;
    let battleground_names = serde_json::from_str(&names_json).map_err(|error| {
        runtime_error(format!("invalid ready-check battleground list: {error}"))
    })?;
    borrow_state_mut(state)?.lfg_ready_check = LfgReadyCheck {
        active,
        battleground_names,
        response: None,
    };
    Ok(0)
}
