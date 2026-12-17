//! Supplied LFG dungeon rows projected by `C_LFGInfo.GetDungeonInfo`.
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, create_string, create_table_with_fields,
};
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
    let row = borrow_state(state)?
        .lfg_dungeon_catalog
        .dungeons
        .get(&id)
        .cloned();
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
