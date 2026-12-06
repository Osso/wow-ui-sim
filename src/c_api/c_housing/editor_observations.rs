//! Supplied, independent House Editor presentation observations.
use crate::c_api::helpers::ensure_namespace;
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_bridge::{FromStack, TableBuilder, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
use std::collections::BTreeSet;

#[derive(Clone, Debug, Default)]
pub struct EditorObservations {
    pub disabled_preview_modes: BTreeSet<i32>,
    pub dye_removal_count: u32,
    pub basic_exterior_selected: bool,
    pub preview_dyes: Vec<PreviewDye>,
    pub recent_dyes: Vec<u32>,
    pub door_has_attached_decor: bool,
}

#[derive(Clone, Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PreviewDye {
    #[serde(rename = "dyeSlotID")]
    pub slot_id: u32,
    #[serde(rename = "dyeColorID")]
    pub color_id: u32,
}

pub(super) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder
        .set_function("SetHousingPreviewModeDisabled", supply_preview_mode)?
        .set_function("SetHousingDyeRemovalCount", supply_dye_removal_count)?
        .set_function("SetHousingBasicExteriorSelected", supply_exterior_selection)?
        .set_function("SetHousingPreviewDyes", supply_preview_dyes)?
        .set_function("SetHousingRecentDyes", supply_recent_dyes)?
        .set_function("SetHousingDoorHasAttachedDecor", supply_door_attachment)
}

fn supply_preview_mode(state: &mut LuaState) -> LuaResult<u32> {
    let mode = super::editor::read_mode(state)?;
    let disabled = bool::from_stack(state, 2)?;
    let mut sim = borrow_state_mut(state)?;
    let modes = &mut sim.housing.editor_observations.disabled_preview_modes;
    if disabled {
        modes.insert(mode);
    } else {
        modes.remove(&mode);
    }
    Ok(0)
}

fn supply_dye_removal_count(state: &mut LuaState) -> LuaResult<u32> {
    let count = u32::from_stack(state, 1)?;
    borrow_state_mut(state)?
        .housing
        .editor_observations
        .dye_removal_count = count;
    Ok(0)
}

fn supply_exterior_selection(state: &mut LuaState) -> LuaResult<u32> {
    let selected = bool::from_stack(state, 1)?;
    borrow_state_mut(state)?
        .housing
        .editor_observations
        .basic_exterior_selected = selected;
    Ok(0)
}

// VERIFIED: Retail HousingDecorUIDocumentation.lua:311–323,
// HousingCustomizeModeUIDocumentation.lua:124–131,
// HousingBasicModeUIDocumentation.lua:98–105.
pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    for (namespace, name, function) in [
        (
            "C_HousingDecor",
            "IsModeDisabledForPreviewState",
            preview_mode_disabled as rilua::RustFn,
        ),
        (
            "C_HousingCustomizeMode",
            "GetNumDyesToRemoveOnSelectedDecor",
            dye_removal_count,
        ),
        (
            "C_HousingBasicMode",
            "IsHouseExteriorSelected",
            exterior_selected,
        ),
    ] {
        let table = ensure_namespace(state, namespace)?;
        table_set_rust_fn_static(state, table, name, function)?;
    }
    Ok(())
}

fn preview_mode_disabled(state: &mut LuaState) -> LuaResult<u32> {
    let mode = super::editor::read_mode(state)?;
    let disabled = borrow_state(state)?
        .housing
        .editor_observations
        .disabled_preview_modes
        .contains(&mode);
    state.push(Val::Bool(disabled));
    Ok(1)
}

fn dye_removal_count(state: &mut LuaState) -> LuaResult<u32> {
    let count = borrow_state(state)?
        .housing
        .editor_observations
        .dye_removal_count;
    state.push(Val::Num(f64::from(count)));
    Ok(1)
}

fn exterior_selected(state: &mut LuaState) -> LuaResult<u32> {
    let selected = borrow_state(state)?
        .housing
        .editor_observations
        .basic_exterior_selected;
    state.push(Val::Bool(selected));
    Ok(1)
}

fn supply_preview_dyes(state: &mut LuaState) -> LuaResult<u32> {
    let json = String::from_stack(state, 1)?;
    let rows = serde_json::from_str(&json)
        .map_err(|err| rilua::runtime_error(format!("SetHousingPreviewDyes: {err}")))?;
    borrow_state_mut(state)?
        .housing
        .editor_observations
        .preview_dyes = rows;
    Ok(0)
}

fn supply_recent_dyes(state: &mut LuaState) -> LuaResult<u32> {
    let json = String::from_stack(state, 1)?;
    let ids = serde_json::from_str(&json)
        .map_err(|err| rilua::runtime_error(format!("SetHousingRecentDyes: {err}")))?;
    borrow_state_mut(state)?
        .housing
        .editor_observations
        .recent_dyes = ids;
    Ok(0)
}

fn supply_door_attachment(state: &mut LuaState) -> LuaResult<u32> {
    let attached = bool::from_stack(state, 1)?;
    borrow_state_mut(state)?
        .housing
        .editor_observations
        .door_has_attached_decor = attached;
    Ok(0)
}
