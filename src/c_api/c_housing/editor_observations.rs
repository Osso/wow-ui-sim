//! Supplied, independent House Editor presentation observations.
use crate::lua_api::methods::borrow_state_mut;
use crate::lua_bridge::{FromStack, TableBuilder};
use rilua::LuaResult;
use rilua::vm::state::LuaState;
use std::collections::BTreeSet;

#[derive(Clone, Debug, Default)]
pub struct EditorObservations {
    pub disabled_preview_modes: BTreeSet<i32>,
    pub dye_removal_count: u32,
    pub basic_exterior_selected: bool,
}

pub(super) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder
        .set_function("SetHousingPreviewModeDisabled", supply_preview_mode)?
        .set_function("SetHousingDyeRemovalCount", supply_dye_removal_count)?
        .set_function("SetHousingBasicExteriorSelected", supply_exterior_selection)
}

fn supply_preview_mode(state: &mut LuaState) -> LuaResult<u32> {
    let mode = i32::from_stack(state, 1)?;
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
