//! WoW Forever GetDifficultyInfo rows supplied by the simulator host.
//! InstanceDocumentation.lua declares the 11-value result; no catalog is inferred.

use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string};
use crate::lua_bridge::{FromStack, TableBuilder};
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val, runtime_error};
use std::collections::HashMap;

#[derive(Debug, Clone, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct DifficultyInfoObservation {
    #[serde(rename = "difficultyID")]
    difficulty_id: u32,
    pub(crate) name: String,
    instance_type: String,
    is_heroic: bool,
    is_challenge_mode: bool,
    display_heroic: bool,
    display_mythic: bool,
    #[serde(rename = "toggleDifficultyID")]
    toggle_difficulty_id: Option<u32>,
    #[serde(rename = "isLFR")]
    is_lfr: bool,
    min_players: Option<u32>,
    max_players: Option<u32>,
    is_user_selectable: bool,
    is_legacy: Option<bool>,
}

pub(crate) fn register_all(lua: &mut rilua::Lua) -> LuaResult<()> {
    LuaApiMut::register_function(lua, "GetDifficultyInfo", difficulty_info)?;
    LuaApiMut::register_function(lua, "IsLegacyDifficulty", is_legacy_difficulty)
}

pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder.set_function("SetDifficultyInfoObservations", set_observations)
}

fn set_observations(state: &mut LuaState) -> LuaResult<u32> {
    let input = String::from_stack(state, 1)?;
    let rows = serde_json::from_str::<Vec<DifficultyInfoObservation>>(&input).map_err(|error| {
        runtime_error(format!("A_Admin.SetDifficultyInfoObservations: {error}"))
    })?;
    let catalog = validate_catalog(rows)?;
    borrow_state_mut(state)?.forever_difficulty_info = catalog;
    Ok(0)
}

fn validate_catalog(
    rows: Vec<DifficultyInfoObservation>,
) -> LuaResult<HashMap<u32, DifficultyInfoObservation>> {
    let mut catalog = HashMap::with_capacity(rows.len());
    for row in rows {
        let id = row.difficulty_id;
        validate_row(&row)?;
        if catalog.insert(id, row).is_some() {
            return Err(runtime_error(format!("duplicate difficultyID {id}")));
        }
    }
    Ok(catalog)
}

fn validate_row(row: &DifficultyInfoObservation) -> LuaResult<()> {
    if row.name.is_empty() || row.instance_type.is_empty() {
        return Err(runtime_error(
            "difficulty name and instanceType must be nonempty",
        ));
    }
    if let (Some(min), Some(max)) = (row.min_players, row.max_players) {
        if min > max {
            return Err(runtime_error("minPlayers must not exceed maxPlayers"));
        }
    }
    Ok(())
}

fn difficulty_info(state: &mut LuaState) -> LuaResult<u32> {
    let input = f64::from_stack(state, 1)?;
    let id = input as u32;
    if input != f64::from(id) {
        return Ok(0);
    }
    let row = borrow_state(state)?
        .forever_difficulty_info
        .get(&id)
        .cloned();
    let Some(row) = row else {
        return Ok(0);
    };
    push_difficulty_info(state, &row);
    Ok(11)
}

pub(super) fn is_selectable_raid(
    sim: &crate::lua_api::state::SimState,
    id: i32,
    legacy: bool,
) -> bool {
    let family = if legacy {
        matches!(id, 3..=6)
    } else {
        matches!(id, 14..=16)
    };
    family
        && sim
            .forever_difficulty_info
            .get(&(id as u32))
            .is_some_and(|row| {
                row.is_user_selectable
                    && row.instance_type == "raid"
                    && row.is_legacy == Some(legacy)
            })
}

fn optional_number(value: Option<u32>) -> Val {
    value.map_or(Val::Nil, |number| Val::Num(f64::from(number)))
}

fn push_difficulty_info(state: &mut LuaState, row: &DifficultyInfoObservation) {
    for text in [&row.name, &row.instance_type] {
        let value = create_string(state, text);
        state.push(value);
    }
    for value in [
        Val::Bool(row.is_heroic),
        Val::Bool(row.is_challenge_mode),
        Val::Bool(row.display_heroic),
        Val::Bool(row.display_mythic),
        optional_number(row.toggle_difficulty_id),
        Val::Bool(row.is_lfr),
        optional_number(row.min_players),
        optional_number(row.max_players),
        Val::Bool(row.is_user_selectable),
    ] {
        state.push(value);
    }
}

// INFERRED: InstanceDocumentation.lua:180 supplies a nilable legacy flag.
fn is_legacy_difficulty(state: &mut LuaState) -> LuaResult<u32> {
    let input = f64::from_stack(state, 1)?;
    let id = input as u32;
    let legacy = if input == f64::from(id) {
        borrow_state(state)?
            .forever_difficulty_info
            .get(&id)
            .and_then(|row| row.is_legacy)
    } else {
        None
    };
    state.push(legacy.map_or(Val::Nil, Val::Bool));
    Ok(1)
}
