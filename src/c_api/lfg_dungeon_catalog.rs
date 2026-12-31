//! `C_LFGInfo.GetDungeonInfo`: a supplied row, else the row of the client table.
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, create_string, create_table_with_fields,
};
use crate::lua_api::state::{LfdDungeonInfo, SimState};
use crate::lua_bridge::{FromStack, TableBuilder};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};
use std::collections::BTreeMap;

#[derive(Debug, Clone, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct DungeonInfo {
    pub(crate) name: String,
    pub(crate) icon_id: u32,
    pub(crate) link: Option<String>,
}

#[derive(Debug, Default)]
pub(crate) struct LfgDungeonCatalog {
    pub(crate) dungeons: BTreeMap<u32, DungeonInfo>,
}

#[derive(Debug, Default, serde::Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct InteractionCatalogInput {
    dungeons: BTreeMap<u32, DungeonInfo>,
}

pub(crate) fn dungeon_info(state: &mut LuaState) -> LuaResult<u32> {
    let id = u32::from_stack(state, 1)?;
    let row = find_dungeon(&*borrow_state(state)?, id);
    let Some(row) = row else {
        return Ok(0);
    };
    let name = create_string(state, &row.name);
    let link = row
        .link
        .as_ref()
        .map_or(Val::Nil, |link| create_string(state, link));
    let table = create_table_with_fields(
        state,
        &[
            ("name", name),
            ("iconID", Val::Num(f64::from(row.icon_id))),
            ("link", link),
        ],
    );
    state.push(table);
    Ok(1)
}

/// The table has no journal link, so a row of the table has none.
fn find_dungeon(sim: &SimState, id: u32) -> Option<DungeonInfo> {
    if let Some(row) = sim.lfg_dungeon_catalog.dungeons.get(&id) {
        return Some(row.clone());
    }
    let is_row = |row: &&LfdDungeonInfo| u32::try_from(row.dungeon_id) == Ok(id);
    let row = sim.lfd_dungeons.iter().find(is_row)?;
    Some(DungeonInfo {
        name: row.name.clone(),
        icon_id: row.icon_file_id.unsigned_abs(),
        link: None,
    })
}

pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder.set_function("SetInteractionCatalog", supply_dungeons)
}

fn supply_dungeons(state: &mut LuaState) -> LuaResult<u32> {
    let json = String::from_stack(state, 1)?;
    let catalog: InteractionCatalogInput = serde_json::from_str(&json)
        .map_err(|error| runtime_error(format!("invalid interaction catalog: {error}")))?;
    borrow_state_mut(state)?.lfg_dungeon_catalog.dungeons = catalog.dungeons;
    Ok(0)
}
