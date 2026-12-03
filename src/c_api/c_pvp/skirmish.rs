//! Pinned Retail/PTR/Forever PvpInfoDocumentation.lua:759 (GetSkirmishInfo).
use crate::lua_api::methods::{borrow_state, create_string, create_table, table_set};
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
use rilua::vm::{gc::arena::GcRef, state::LuaState, table::Table};
use rilua::{LuaResult, Val};

#[derive(Debug, Clone)]
pub struct SkirmishInfo {
    pub name: String,
    pub matchmaking_type: u32,
    pub min_players: u32,
    pub max_players: u32,
    pub icon: u32,
    pub long_description: String,
    pub short_description: String,
}

pub(super) fn register(state: &mut LuaState, ns: GcRef<Table>) -> LuaResult<()> {
    table_set_rust_fn_static(state, ns, "GetSkirmishInfo", get_info)
}

fn get_info(state: &mut LuaState) -> LuaResult<u32> {
    let bracket = i32::from_stack(state, 1)?;
    let record = borrow_state(state)?
        .pvp_catalog
        .skirmishes
        .get(&bracket)
        .cloned();
    let Some(record) = record else {
        return Ok(0);
    };
    let result = publish_record(state, record);
    state.push(result);
    Ok(1)
}

fn publish_record(state: &mut LuaState, record: SkirmishInfo) -> Val {
    let result = create_table(state);
    for (key, text) in [
        ("name", record.name),
        ("longDescription", record.long_description),
        ("shortDescription", record.short_description),
    ] {
        let value = create_string(state, &text);
        table_set(state, result, key, value);
    }
    for (key, number) in [
        ("matchmakingType", record.matchmaking_type),
        ("minPlayers", record.min_players),
        ("maxPlayers", record.max_players),
        ("icon", record.icon),
    ] {
        table_set(state, result, key, Val::Num(f64::from(number)));
    }
    result
}

/// INFERRED: the original Mainline Arena1Button declares bracket 4; in the
/// absence of a supplied record, use the original button's queue identity.
#[cfg(feature = "client-retail")]
pub(crate) fn join(state: &mut LuaState) -> LuaResult<u32> {
    let bracket = i32::from_stack(state, 1)?;
    let name = borrow_state(state)?
        .pvp_catalog
        .skirmishes
        .get(&bracket)
        .map(|record| record.name.clone());
    let name = match name {
        Some(name) => name,
        None if bracket == 4 => "Arena Skirmish".into(),
        None => return Ok(0),
    };
    crate::lua_api::globals::battlefield_verbs::queue_battlefield(state, 1, name)?;
    Ok(0)
}
