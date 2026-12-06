//! Supplied Legion and Remix artifact observations, kept distinct from viewed panel state.
use super::helpers::build_artifact_art_info_table;
use crate::c_api::helpers::{allocate_lua_value_from_json, ensure_namespace};
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_api::sim_substates::ArtifactArtInfo;
use crate::lua_bridge::{FromStack, TableBuilder, table_set_rust_fn_static};
use rilua::{LuaResult, Val, runtime_error, vm::state::LuaState};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Default, Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct ArtifactObservations {
    current_remix: Option<RemixSelection>,
    remix_slots: BTreeSet<u32>,
    remix_appearances: BTreeMap<u32, RemixAppearance>,
    equipped_art: BTreeMap<i32, ArtifactArtInfo>,
    respec_costs: BTreeMap<i32, u64>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct RemixSelection {
    item: RemixItem,
    tree_id: Option<u32>,
    spec_index: Option<u32>,
    art: RemixArt,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct RemixItem {
    item_id: u32,
    alt_item_id: Option<u32>,
    artifact_appearance_id: u32,
    appearance_mod_id: u32,
    item_appearance_id: Option<u32>,
    alt_item_appearance_id: Option<u32>,
    alt_on_top: bool,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct RemixArt {
    texture_kit: String,
    title_name: String,
    #[serde(rename = "uiModelSceneID")]
    ui_model_scene_id: u32,
    #[serde(rename = "spellVisualKitID")]
    spell_visual_kit_id: u32,
}

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct RemixAppearance {
    ui_camera_id: u32,
    alt_hand_ui_camera_id: Option<u32>,
}

pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder.set_function("SetArtifactObservations", supply)
}

fn supply(state: &mut LuaState) -> LuaResult<u32> {
    let input = String::from_stack(state, 1)?;
    let observations: ArtifactObservations = serde_json::from_str(&input)
        .map_err(|error| runtime_error(format!("SetArtifactObservations: {error}")))?;
    if observations.current_remix.as_ref().is_some_and(|entry| {
        !observations
            .remix_appearances
            .contains_key(&entry.item.artifact_appearance_id)
    }) {
        return Err(runtime_error(
            "SetArtifactObservations: missing current appearance",
        ));
    }
    borrow_state_mut(state)?.scenario_observations.artifacts = observations;
    Ok(0)
}

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    if !matches!(
        ACTIVE,
        ClientProfile::Retail | ClientProfile::Ptr | ClientProfile::WowForever
    ) {
        return Ok(());
    }
    let artifact = ensure_namespace(state, "C_ArtifactUI")?;
    table_set_rust_fn_static(state, artifact, "GetEquippedArtifactArtInfo", equipped_art)?;
    table_set_rust_fn_static(state, artifact, "GetRespecCost", respec_cost)?;
    let remix = ensure_namespace(state, "C_RemixArtifactUI")?;
    for (name, function) in REMIX_METHODS {
        table_set_rust_fn_static(state, remix, name, *function)?;
    }
    Ok(())
}

const REMIX_METHODS: &[(&str, super::ArtifactUiFn)] = &[
    ("ClearRemixArtifactItem", clear_remix),
    ("GetAppearanceInfoByID", remix_appearance),
    ("GetArtifactArtInfo", remix_art),
    ("GetArtifactItemInfo", remix_item),
    ("GetCurrArtifactItemID", remix_item_id),
    ("GetCurrItemSpecIndex", remix_spec),
    ("GetCurrTraitTreeID", remix_tree),
    ("ItemInSlotIsRemixArtifact", remix_slot),
];

fn equipped_art(state: &mut LuaState) -> LuaResult<u32> {
    let art = {
        let sim = borrow_state(state)?;
        sim.equipped_artifact.as_ref().and_then(|item| {
            sim.scenario_observations
                .artifacts
                .equipped_art
                .get(&item.item_id)
                .cloned()
        })
    };
    let Some(art) = art else { return Ok(0) };
    let table = build_artifact_art_info_table(state, &art);
    state.push(table);
    Ok(1)
}

fn respec_cost(state: &mut LuaState) -> LuaResult<u32> {
    let cost = {
        let sim = borrow_state(state)?;
        sim.viewed_artifact
            .info
            .as_ref()
            .and_then(|item| {
                sim.scenario_observations
                    .artifacts
                    .respec_costs
                    .get(&item.item_id)
                    .copied()
            })
            .unwrap_or(0)
    };
    state.push(Val::Num(cost as f64));
    Ok(1)
}

fn clear_remix(state: &mut LuaState) -> LuaResult<u32> {
    borrow_state_mut(state)?
        .scenario_observations
        .artifacts
        .current_remix = None;
    Ok(0)
}

fn remix_appearance(state: &mut LuaState) -> LuaResult<u32> {
    let id = u32::from_stack(state, 1)?;
    let entry = borrow_state(state)?
        .scenario_observations
        .artifacts
        .remix_appearances
        .get(&id)
        .copied();
    let Some(entry) = entry else { return Ok(0) };
    state.push(Val::Num(f64::from(entry.ui_camera_id)));
    state.push(optional_number(entry.alt_hand_ui_camera_id));
    Ok(2)
}

fn remix_art(state: &mut LuaState) -> LuaResult<u32> {
    let selection = selection(state)?;
    let Some(selection) = selection else {
        return Ok(0);
    };
    let json =
        serde_json::to_value(selection.art).map_err(|error| runtime_error(error.to_string()))?;
    let table = allocate_lua_value_from_json(state, &json);
    state.push(table);
    Ok(1)
}

fn remix_item(state: &mut LuaState) -> LuaResult<u32> {
    let selection = selection(state)?;
    let Some(selection) = selection else {
        return Ok(0);
    };
    let item = selection.item;
    for value in [
        Some(item.item_id),
        item.alt_item_id,
        Some(item.artifact_appearance_id),
        Some(item.appearance_mod_id),
        item.item_appearance_id,
        item.alt_item_appearance_id,
    ] {
        state.push(optional_number(value));
    }
    state.push(Val::Bool(item.alt_on_top));
    Ok(7)
}

fn selection(state: &LuaState) -> LuaResult<Option<RemixSelection>> {
    Ok(borrow_state(state)?
        .scenario_observations
        .artifacts
        .current_remix
        .clone())
}

fn optional_number(value: Option<u32>) -> Val {
    value.map_or(Val::Nil, |number| Val::Num(f64::from(number)))
}

fn remix_item_id(state: &mut LuaState) -> LuaResult<u32> {
    let item = selection(state)?.map(|entry| entry.item.item_id);
    state.push(optional_number(item));
    Ok(1)
}

fn remix_tree(state: &mut LuaState) -> LuaResult<u32> {
    let tree = selection(state)?.and_then(|entry| entry.tree_id);
    state.push(optional_number(tree));
    Ok(1)
}

fn remix_spec(state: &mut LuaState) -> LuaResult<u32> {
    let spec = selection(state)?.and_then(|entry| entry.spec_index);
    state.push(optional_number(spec));
    Ok(1)
}

fn remix_slot(state: &mut LuaState) -> LuaResult<u32> {
    let slot = u32::from_stack(state, 1)?;
    let present = borrow_state(state)?
        .scenario_observations
        .artifacts
        .remix_slots
        .contains(&slot);
    state.push(Val::Bool(present));
    Ok(1)
}
