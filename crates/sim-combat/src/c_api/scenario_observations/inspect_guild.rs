//! Retail and Forever inspect replies. PaperDollInfoDocumentation.lua:95–110 (Retail), 104–119 (Forever).
use super::FromStack;
use super::TableBuilder;
use super::borrow_state_mut;
use rilua::LuaResult;
use rilua::runtime_error;
use rilua::vm::state::LuaState;
pub(super) use sim_base::c_api::scenario_observations::inspect_guild::InspectGuild;

pub fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder.set_function("SetInspectGuildInfo", supply)
}

fn supply(state: &mut LuaState) -> LuaResult<u32> {
    let unit = String::from_stack(state, 1)?;
    if unit.is_empty() {
        return Err(runtime_error("SetInspectGuildInfo: expected a unit token"));
    }
    if crate::lua_bridge::stack_val(state, 2).is_nil() {
        borrow_state_mut(state)?
            .scenario_observations
            .inspect_guilds
            .remove(&unit);
        return Ok(0);
    }
    let info = InspectGuild {
        points: u32::from_stack(state, 2)?,
        members: u32::from_stack(state, 3)?,
        name: String::from_stack(state, 4)?,
        realm: String::from_stack(state, 5)?,
    };
    borrow_state_mut(state)?
        .scenario_observations
        .inspect_guilds
        .insert(unit, info);
    Ok(0)
}
