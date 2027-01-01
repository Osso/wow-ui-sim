//! Source-keyed acquisition and artifact relationships supplied by the collection host.
use crate::c_api::c_transmog_collection::{appearance_sources::read_source_id, read_source_info};
use crate::c_api::helpers::{register_methods, set_table_array};
use crate::lua_api::methods::{borrow_state, create_string, create_table, table_set};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
use std::collections::BTreeMap;

#[derive(Debug, Default, serde::Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct WardrobeAcquisition {
    sources: BTreeMap<i64, Acquisition>,
    fallback_weapon_source_id: Option<i64>,
}

#[derive(Debug, Clone, Default, serde::Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
struct Acquisition {
    artifact: Option<Artifact>,
    paired_source_id: Option<i64>,
    holiday: Option<String>,
    drops: Option<Vec<Encounter>>,
}

#[derive(Debug, Clone, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Artifact {
    name: String,
    hyperlink: String,
}

#[derive(Debug, Clone, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Encounter {
    instance: String,
    instance_type: i32,
    tiers: Vec<String>,
    encounter: String,
    difficulties: Vec<String>,
}

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    use crate::client_profile::{ACTIVE, ClientProfile};
    if !matches!(
        ACTIVE,
        ClientProfile::Retail
            | ClientProfile::WowForever
            | ClientProfile::Ptr
            | ClientProfile::Mists
    ) {
        return Ok(());
    }
    register_methods(
        state,
        "C_TransmogCollection",
        &[
            ("GetAppearanceSourceDrops", drops),
            ("GetArtifactAppearanceStrings", artifact),
            ("GetSourceRequiredHoliday", holiday),
            ("GetPairedArtifactAppearance", paired),
            ("GetFallbackWeaponAppearance", fallback_weapon),
        ],
    )
}

fn read(state: &LuaState) -> LuaResult<Option<Acquisition>> {
    let id = read_source_id(state)?;
    let sim = borrow_state(state)?;
    if read_source_info(&sim, id).is_none() {
        return Ok(None);
    }
    Ok(sim
        .collection_observation
        .wardrobe_acquisition
        .sources
        .get(&id)
        .cloned())
}

fn artifact(state: &mut LuaState) -> LuaResult<u32> {
    let Some(artifact) = read(state)?.and_then(|row| row.artifact) else {
        return Ok(0);
    };
    let name = create_string(state, &artifact.name);
    let link = create_string(state, &artifact.hyperlink);
    state.push(name);
    state.push(link);
    Ok(2)
}

fn holiday(state: &mut LuaState) -> LuaResult<u32> {
    let Some(holiday) = read(state)?.and_then(|row| row.holiday) else {
        return Ok(0);
    };
    let name = create_string(state, &holiday);
    state.push(name);
    Ok(1)
}

fn paired(state: &mut LuaState) -> LuaResult<u32> {
    let Some(id) = read(state)?.and_then(|row| row.paired_source_id) else {
        return Ok(0);
    };
    state.push(Val::Num(id as f64));
    Ok(1)
}

/// The weapon that shows an illusion when the equipped one cannot. The stock callers use the ID
/// without a check, so the client always has one. INFERRED: the first weapon of the collection.
fn fallback_weapon(state: &mut LuaState) -> LuaResult<u32> {
    let sim = borrow_state(state)?;
    let supplied = sim
        .collection_observation
        .wardrobe_acquisition
        .fallback_weapon_source_id;
    let first_weapon = || {
        let mut ids = sim
            .world
            .transmog_appearances
            .iter()
            .map(|row| i64::from(row.source_id));
        ids.find(|&id| read_source_info(&sim, id).is_some_and(|info| info.can_have_illusion))
    };
    let source = supplied.or_else(first_weapon);
    drop(sim);
    state.push(source.map_or(Val::Nil, |id| Val::Num(id as f64)));
    Ok(1)
}

fn drops(state: &mut LuaState) -> LuaResult<u32> {
    let Some(drops) = read(state)?.and_then(|row| row.drops) else {
        return Ok(0);
    };
    let list = create_table(state);
    for (index, row) in drops.iter().enumerate() {
        let entry = encounter_table(state, row);
        set_table_array(state, list, index as i64 + 1, entry);
    }
    state.push(list);
    Ok(1)
}

fn encounter_table(state: &mut LuaState, row: &Encounter) -> Val {
    let entry = create_table(state);
    for (key, text) in [("instance", &row.instance), ("encounter", &row.encounter)] {
        let value = create_string(state, text);
        table_set(state, entry, key, value);
    }
    table_set(
        state,
        entry,
        "instanceType",
        Val::Num(f64::from(row.instance_type)),
    );
    for (key, texts) in [("tiers", &row.tiers), ("difficulties", &row.difficulties)] {
        let list = create_table(state);
        for (index, text) in texts.iter().enumerate() {
            let value = create_string(state, text);
            set_table_array(state, list, index as i64 + 1, value);
        }
        table_set(state, entry, key, list);
    }
    entry
}
