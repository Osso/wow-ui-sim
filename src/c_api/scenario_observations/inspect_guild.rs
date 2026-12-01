//! Retail and Forever inspect replies. PaperDollInfoDocumentation.lua:95–110 (Retail), 104–119 (Forever).
use super::{FromStack, TableBuilder, borrow_state, borrow_state_mut, create_string};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};

#[derive(Clone, Debug, Default)]
pub(super) struct InspectGuild {
    points: u32,
    members: u32,
    name: String,
    realm: String,
}

pub(super) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder.set_function("SetInspectGuildInfo", supply)
}

pub(crate) fn query(state: &mut LuaState) -> LuaResult<u32> {
    let unit = String::from_stack(state, 1)?;
    // INFERRED R88h133: the original consumer formats even without a guild.
    let info = borrow_state(state)?
        .scenario_observations
        .inspect_guilds
        .get(&unit)
        .cloned()
        .unwrap_or_default();
    let name = create_string(state, &info.name);
    let realm = create_string(state, &info.realm);
    for value in [
        Val::Num(info.points.into()),
        Val::Num(info.members.into()),
        name,
        realm,
    ] {
        state.push(value);
    }
    Ok(4)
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
