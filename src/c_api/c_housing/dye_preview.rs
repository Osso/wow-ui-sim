//! Dyes that the customize mode shows on the selected decor before they are saved.
//!
//! Evidence: clean-room answers 508 B11 and 573, and HousingCustomizeModeUIDocumentation.lua.

use super::editor::MODE_CUSTOMIZE;
use super::recently_used::remember;
use super::service_requests::{Reply, request_reply};
use crate::c_api::helpers::{ensure_namespace, set_table_array};
use crate::lua_api::SimState;
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, create_string, create_table, table_set_static,
};
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, RustFn, Val};
use sim_housing_state::placed_decor::NO_DYE;

#[derive(Clone, Debug, PartialEq, Eq, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PreviewDye {
    #[serde(rename = "dyeSlotID")]
    pub slot_id: u32,
    #[serde(rename = "dyeColorID")]
    pub color_id: u32,
}

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    let customize = ensure_namespace(state, "C_HousingCustomizeMode")?;
    let functions: [(&str, RustFn); 4] = [
        ("GetPreviewDyesOnSelectedDecor", preview_dyes),
        ("ApplyDyeToSelectedDecor", apply_dye),
        ("ClearDyesForSelectedDecor", clear_dyes),
        ("CommitDyesForSelectedDecor", commit_dyes),
    ];
    for (name, function) in functions {
        table_set_rust_fn_static(state, customize, name, function)?;
    }
    Ok(())
}

#[cfg(modern_retail_api)]
pub(super) fn supply_preview_dyes(state: &mut LuaState) -> LuaResult<u32> {
    let json = String::from_stack(state, 1)?;
    let rows = serde_json::from_str(&json)
        .map_err(|err| rilua::runtime_error(format!("SetHousingPreviewDyes: {err}")))?;
    borrow_state_mut(state)?.housing.preview_dyes = rows;
    Ok(0)
}

fn preview_dyes(state: &mut LuaState) -> LuaResult<u32> {
    let dyes = borrow_state(state)?.housing.preview_dyes.clone();
    let result = create_table(state);
    state.push(result);
    for (index, dye) in dyes.iter().enumerate() {
        let row = create_table(state);
        state.push(row);
        table_set_static(state, row, "dyeSlotID", Val::Num(f64::from(dye.slot_id)));
        table_set_static(state, row, "dyeColorID", Val::Num(f64::from(dye.color_id)));
        set_table_array(state, result, (index + 1) as i64, row);
        state.top -= 1;
    }
    Ok(1)
}

/// The selected decor, when the customize mode is active and the decor takes dyes.
fn dyeable_decor(sim: &SimState) -> Option<&super::decor_instance::PlacedDecor> {
    let placed = &sim.housing.placed_decor;
    let selected = placed.find(placed.selected.as_deref()?)?;
    let dyeable =
        sim.housing.active_house_editor_mode == MODE_CUSTOMIZE && selected.can_be_customized;
    dyeable.then_some(selected)
}

fn has_dye_slot(decor: &super::decor_instance::PlacedDecor, slot_id: u32) -> bool {
    let mut slots = decor.dye_slots.iter();
    slots.any(|slot| slot["ID"].as_u64() == Some(u64::from(slot_id)))
}

fn apply_dye(state: &mut LuaState) -> LuaResult<u32> {
    let slot_id = u32::from_stack(state, 1)?;
    let color_id = Option::<u32>::from_stack(state, 2)?.unwrap_or(NO_DYE);
    let decor_guid = dyeable_decor(&*borrow_state(state)?)
        .filter(|decor| has_dye_slot(decor, slot_id))
        .map(|decor| decor.guid.clone());
    let Some(decor_guid) = decor_guid else {
        return Ok(0);
    };
    {
        let mut sim = borrow_state_mut(state)?;
        let dyes = &mut sim.housing.preview_dyes;
        dyes.retain(|dye| dye.slot_id != slot_id);
        dyes.push(PreviewDye { slot_id, color_id });
    }
    publish_change(state, &decor_guid)
}

fn clear_dyes(state: &mut LuaState) -> LuaResult<u32> {
    let decor_guid = dyeable_decor(&*borrow_state(state)?).map(|decor| decor.guid.clone());
    let Some(decor_guid) = decor_guid else {
        return Ok(0);
    };
    let dyes = std::mem::take(&mut borrow_state_mut(state)?.housing.preview_dyes);
    if dyes.is_empty() {
        return Ok(0);
    }
    publish_change(state, &decor_guid)
}

/// True when a preview has a color, also the present one. The previews stay until the reply
/// (clean-room answer 573).
fn commit_dyes(state: &mut LuaState) -> LuaResult<u32> {
    let request = {
        let sim = borrow_state(state)?;
        dyeable_decor(&sim).map(|decor| SavedDyes {
            decor_guid: decor.guid.clone(),
            dyes: sim.housing.preview_dyes.clone(),
        })
    };
    let dyes = request.as_ref().map_or(&[][..], |request| &request.dyes);
    let colors = dyes.iter().map(|dye| dye.color_id);
    let colors: Vec<u32> = colors.filter(|&color| color != NO_DYE).collect();
    if let Some(request) = request.filter(|request| !request.dyes.is_empty()) {
        request_reply(state, Reply::DyesSaved(request))?;
    }
    for &color in &colors {
        let observations = &mut borrow_state_mut(state)?.housing.editor_observations;
        remember(&mut observations.recent_dyes, color);
    }
    state.push(Val::Bool(!colors.is_empty()));
    Ok(1)
}

/// The dyes that a commit sends to the housing service.
#[derive(Clone, Debug)]
pub(super) struct SavedDyes {
    decor_guid: String,
    dyes: Vec<PreviewDye>,
}

/// INFERRED: the service accepts each save, and the accepted previews end with the reply.
pub(super) fn complete_save(state: &mut LuaState, saved: &SavedDyes) -> LuaResult<()> {
    {
        let mut sim = borrow_state_mut(state)?;
        let housing = &mut sim.housing;
        let placed = &mut housing.placed_decor;
        let Some(decor) = placed.find_mut(&saved.decor_guid) else {
            return Ok(());
        };
        for dye in &saved.dyes {
            decor.save_dye(dye.slot_id, dye.color_id);
        }
        if placed.selected.as_ref() == Some(&saved.decor_guid) {
            housing.preview_dyes.retain(|dye| !saved.dyes.contains(dye));
        }
    }
    publish_change(state, &saved.decor_guid)?;
    Ok(())
}

/// INFERRED: the customization event follows each change of the preview and a save.
fn publish_change(state: &mut LuaState, decor_guid: &str) -> LuaResult<u32> {
    let guid = create_string(state, decor_guid);
    dispatch_event_now(state, "HOUSING_DECOR_CUSTOMIZATION_CHANGED", &[guid])?;
    Ok(0)
}
