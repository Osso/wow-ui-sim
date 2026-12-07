use super::project;
use super::{borrow_state_mut, read_input, register_methods};
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_bridge::stack_val;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};

#[derive(Debug, Default, serde::Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct MinimapPresentation {
    rotation_ignored: bool,
    tracking_battle_pets: bool,
    can_track_battle_pets: bool,
    quest_poi_world_effect_count: u32,
    /// Supplied native location-to-map result, independent of the hybrid map.
    ui_map_id: Option<u32>,
}

pub(super) fn supply(state: &mut LuaState) -> LuaResult<u32> {
    let observation = read_input(state)?;
    borrow_state_mut(state)?
        .scenario_observations
        .minimap_presentation = observation;
    Ok(0)
}

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    register_methods(
        state,
        "C_Minimap",
        &[
            // MinimapDocumentation.lua:166
            ("IsRotateMinimapIgnored", rotation_ignored),
            // MinimapDocumentation.lua:184
            ("IsTrackingBattlePets", tracking_battle_pets),
            // INFERRED: independent supplied capability; both MinimapDocumentation.lua:11–17.
            ("CanTrackBattlePets", can_track_battle_pets),
            // MinimapDocumentation.lua:52
            ("GetNumQuestPOIWorldEffects", quest_poi_world_effect_count),
        ],
    )?;
    if ACTIVE == ClientProfile::Retail {
        // Retail MinimapDocumentation.lua:118–124; R88h190 (70688).
        register_methods(state, "C_Minimap", &[("GetUiMapID", ui_map_id)])?;
    }
    if supports_minimap_display_controls() {
        // Retail and Forever MinimapDocumentation.lua:212–221.
        register_methods(
            state,
            "C_Minimap",
            &[("SetIgnoreRotateMinimap", set_ignore_rotation)],
        )?;
    }
    Ok(())
}

pub(super) fn supports_minimap_display_controls() -> bool {
    matches!(ACTIVE, ClientProfile::Retail | ClientProfile::WowForever)
}

pub(super) fn read_display_flag(state: &LuaState) -> LuaResult<bool> {
    match stack_val(state, 1) {
        Val::Bool(flag) => Ok(flag),
        _ => Err(runtime_error("Minimap display control requires a Boolean")),
    }
}

fn set_ignore_rotation(state: &mut LuaState) -> LuaResult<u32> {
    let ignore = read_display_flag(state)?;
    borrow_state_mut(state)?
        .scenario_observations
        .minimap_presentation
        .rotation_ignored = ignore;
    Ok(0)
}

fn ui_map_id(state: &mut LuaState) -> LuaResult<u32> {
    project(state, |o| match o.minimap_presentation.ui_map_id {
        Some(id) if id != 0 => Val::Num(f64::from(id)),
        _ => Val::Nil,
    })
}

fn rotation_ignored(state: &mut LuaState) -> LuaResult<u32> {
    project(state, |o| {
        Val::Bool(o.minimap_presentation.rotation_ignored)
    })
}

fn tracking_battle_pets(state: &mut LuaState) -> LuaResult<u32> {
    project(state, |o| {
        Val::Bool(o.minimap_presentation.tracking_battle_pets)
    })
}

fn can_track_battle_pets(state: &mut LuaState) -> LuaResult<u32> {
    project(state, |o| {
        Val::Bool(o.minimap_presentation.can_track_battle_pets)
    })
}

fn quest_poi_world_effect_count(state: &mut LuaState) -> LuaResult<u32> {
    project(state, |o| {
        Val::Num(f64::from(
            o.minimap_presentation.quest_poi_world_effect_count,
        ))
    })
}
