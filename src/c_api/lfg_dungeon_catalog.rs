//! `C_LFGInfo.GetDungeonInfo`: a supplied row, else the row of the group finder.
use crate::lua_api::globals::missing_surface::encounter_journal::journal_instance_for_map;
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

fn finder_row(sim: &SimState, id: u32) -> Option<DungeonInfo> {
    let row = sim
        .lfd_dungeons
        .iter()
        .find(|row| u32::try_from(row.dungeon_id) == Ok(id))?;
    Some(DungeonInfo {
        name: row.name.clone(),
        icon_id: row.icon_file_id,
        link: journal_link(row),
    })
}

/// `LevelUpDisplay.lua:365`: the link is nil without a Dungeon Journal entry.
/// INFERRED: it is a link to the overview of the instance at the difficulty of the row.
fn journal_link(row: &LfdDungeonInfo) -> Option<String> {
    const INSTANCE_PAGE: u32 = 0;
    let instance = journal_instance_for_map(row.map_id)?;
    Some(format!(
        "|cff66bbff|Hjournal:{INSTANCE_PAGE}:{instance}:{}|h[{}]|h|r",
        row.difficulty, row.name
    ))
}

pub(crate) fn dungeon_info(state: &mut LuaState) -> LuaResult<u32> {
    let id = u32::from_stack(state, 1)?;
    let row = {
        let sim = borrow_state(state)?;
        let supplied = sim.lfg_dungeon_catalog.dungeons.get(&id).cloned();
        supplied.or_else(|| finder_row(&sim, id))
    };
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
