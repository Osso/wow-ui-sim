//! Host-supplied catalog readings; no unsupplied native policy is inferred.
use super::{borrow_state, borrow_state_mut, create_string, project, read_input, register_methods};
use crate::lua_bridge::FromStack;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
use std::collections::BTreeMap;

#[derive(Debug, Default, serde::Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct CatalogReadings {
    artifact_relic_lock_reasons: BTreeMap<u32, String>,
    club_finder_posting_ids: BTreeMap<String, f64>,
    combined_gamepad_device_id: f64,
    inspect_item_levels: BTreeMap<String, f64>,
}

pub(super) fn supply(state: &mut LuaState) -> LuaResult<u32> {
    let readings = read_input(state)?;
    borrow_state_mut(state)?
        .scenario_observations
        .catalog_readings = readings;
    Ok(0)
}

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    register_artifactui(state)?;
    register_clubfinder(state)?;
    register_gamepad(state)?;
    register_paperdollinfo(state)?;
    Ok(())
}

fn register_artifactui(state: &mut LuaState) -> LuaResult<()> {
    register_methods(
        state,
        "C_ArtifactUI",
        &[
            // Retail ArtifactUIDocumentation.lua:365; Forever ArtifactUIDocumentation.lua:365.
            ("GetEquippedRelicLockedReason", artifact_relic_lock_reasons),
        ],
    )
}

fn register_clubfinder(state: &mut LuaState) -> LuaResult<()> {
    register_methods(
        state,
        "C_ClubFinder",
        &[
            // Retail ClubFinderDocumentation.lua:165; Forever ClubFinderDocumentation.lua:165.
            ("GetPostingIDFromClubFinderGUID", club_finder_posting_ids),
        ],
    )
}

fn register_gamepad(state: &mut LuaState) -> LuaResult<()> {
    register_methods(
        state,
        "C_GamePad",
        &[
            // Retail GamePadDocumentation.lua:134; Forever GamePadDocumentation.lua:143.
            ("GetCombinedDeviceID", combined_gamepad_device_id),
        ],
    )
}

fn register_paperdollinfo(state: &mut LuaState) -> LuaResult<()> {
    register_methods(
        state,
        "C_PaperDollInfo",
        &[
            // Retail PaperDollInfoDocumentation.lua:112; Forever PaperDollInfoDocumentation.lua:121.
            ("GetInspectItemLevel", inspect_item_levels),
        ],
    )
}

fn artifact_relic_lock_reasons(state: &mut LuaState) -> LuaResult<u32> {
    let key = u32::from_stack(state, 1)?;
    let reason = borrow_state(state)?
        .scenario_observations
        .catalog_readings
        .artifact_relic_lock_reasons
        .get(&key)
        .cloned();
    let value = reason.map_or(Val::Nil, |reason| create_string(state, &reason));
    state.push(value);
    Ok(1)
}

fn club_finder_posting_ids(state: &mut LuaState) -> LuaResult<u32> {
    let key = String::from_stack(state, 1)?;
    project(state, |o| {
        o.catalog_readings
            .club_finder_posting_ids
            .get(&key)
            .copied()
            .map_or(Val::Nil, Val::Num)
    })
}

fn combined_gamepad_device_id(state: &mut LuaState) -> LuaResult<u32> {
    project(state, |o| {
        Val::Num(o.catalog_readings.combined_gamepad_device_id)
    })
}

fn inspect_item_levels(state: &mut LuaState) -> LuaResult<u32> {
    let key = String::from_stack(state, 1)?;
    project(state, |o| {
        Val::Num(
            o.catalog_readings
                .inspect_item_levels
                .get(&key)
                .copied()
                .unwrap_or_default(),
        )
    })
}
