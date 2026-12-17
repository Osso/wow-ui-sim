//! Local LFG ready check and independent battleground queue observations.

use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string};
use crate::lua_bridge::{FromStack, TableBuilder, stack_val};
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val, runtime_error};

#[derive(Debug, Default)]
pub struct LfgReadyCheck {
    pub active: bool,
    pub battleground_names: Vec<Option<String>>,
    pub response: Option<bool>,
}

pub(crate) fn register_queries(lua: &mut rilua::Lua) -> LuaResult<()> {
    LuaApiMut::register_function(lua, "GetLFGReadyCheckUpdate", ready_check_update)?;
    LuaApiMut::register_function(
        lua,
        "GetLFGReadyCheckUpdateBattlegroundInfo",
        battleground_name,
    )
}

pub(crate) fn register(lua: &mut rilua::Lua) -> LuaResult<()> {
    register_queries(lua)?;
    LuaApiMut::register_function(lua, "CompleteLFGReadyCheck", record_response)
}

fn ready_check_update(state: &mut LuaState) -> LuaResult<u32> {
    let (active, battleground) = {
        let sim = borrow_state(state)?;
        let ready = &sim.lfg_ready_check;
        (ready.active, !ready.battleground_names.is_empty())
    };
    state.push(Val::Bool(active));
    state.push(Val::Bool(battleground));
    Ok(2)
}

fn battleground_name(state: &mut LuaState) -> LuaResult<u32> {
    let name = borrow_state(state)?
        .lfg_ready_check
        .battleground_names
        .first()
        .cloned()
        .flatten();
    let value = name.map_or(Val::Nil, |name| create_string(state, &name));
    state.push(value);
    Ok(1)
}

fn record_response(state: &mut LuaState) -> LuaResult<u32> {
    let accepted = stack_val(state, 1).is_truthy();
    borrow_state_mut(state)?.lfg_ready_check.response = Some(accepted);
    Ok(0)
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
