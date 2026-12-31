//! Decor that the player tries in the house before he buys it.
//!
//! Evidence: clean-room answer 572 and the housing documentation of the clients.

use super::catalog::{
    DECOR_ENTRY_TYPE, HousingCatalogEntryID, HousingCatalogEntryVariantID, publish_storage_update,
};
use super::placed_decor::{TARGET_DECOR, drop_record, publish_lost_targets};
use super::service_requests::{Reply, request_reply};
use crate::c_api::helpers::ensure_namespace;
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string};
use crate::lua_api::state::HousingState;
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, RustFn, Val};

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    let functions: [(&str, &str, RustFn); 7] = [
        ("C_HousingDecor", "EnterPreviewState", enter),
        ("C_HousingDecor", "ExitPreviewState", exit),
        ("C_HousingDecor", "IsPreviewState", is_active),
        ("C_HousingDecor", "GetNumPreviewDecor", preview_count),
        ("C_HousingCatalog", "PromotePreviewDecor", promote),
        ("C_HousingCatalog", "DeletePreviewCartDecor", delete),
        (
            "C_HousingBasicMode",
            "StartPlacingPreviewDecor",
            start_placing,
        ),
    ];
    for (namespace, name, function) in functions {
        let namespace = ensure_namespace(state, namespace)?;
        table_set_rust_fn_static(state, namespace, name, function)?;
    }
    Ok(())
}

fn enter(state: &mut LuaState) -> LuaResult<u32> {
    borrow_state_mut(state)?.housing.preview_active = true;
    Ok(0)
}

fn exit(state: &mut LuaState) -> LuaResult<u32> {
    clear_session(&mut borrow_state_mut(state)?.housing);
    Ok(0)
}

/// The end of the preview state destroys the previews.
pub(super) fn clear_session(housing: &mut HousingState) {
    housing.preview_active = false;
    let records = &housing.placed_decor.records;
    let previews: Vec<String> = records
        .iter()
        .filter(|record| record.is_preview)
        .map(|record| record.guid.clone())
        .collect();
    for guid in previews {
        drop_record(housing, &guid);
    }
}

fn is_active(state: &mut LuaState) -> LuaResult<u32> {
    let active = borrow_state(state)?.housing.preview_active;
    state.push(Val::Bool(active));
    Ok(1)
}

fn preview_count(state: &mut LuaState) -> LuaResult<u32> {
    let count = {
        let sim = borrow_state(state)?;
        let records = &sim.housing.placed_decor.records;
        records.iter().filter(|record| record.is_preview).count()
    };
    state.push(Val::Num(count as f64));
    Ok(1)
}

/// Makes a preview a piece of the house, when the house chest has this decor.
fn promote(state: &mut LuaState) -> LuaResult<u32> {
    let decor_id = i32::from_stack(state, 1)?;
    let guid = String::from_stack(state, 2)?;
    let used = place_preview(&mut borrow_state_mut(state)?.housing, decor_id, &guid);
    if let Some(variant) = used {
        request_reply(state, Reply::PreviewPromoted(variant))?;
    }
    state.push(Val::Bool(used.is_some()));
    Ok(1)
}

/// INFERRED: the piece keeps its GUID, and it leaves the first variant that the chest has.
fn place_preview(
    housing: &mut HousingState,
    decor_id: i32,
    guid: &str,
) -> Option<HousingCatalogEntryVariantID> {
    let piece = housing.placed_decor.find_mut(guid)?;
    if !piece.is_preview || piece.id != decor_id {
        return None;
    }
    let (variant, stored) = housing
        .catalog
        .variants
        .iter_mut()
        .filter(|(id, _)| id.record_id == decor_id && id.entry_type == DECOR_ENTRY_TYPE)
        .filter(|(_, record)| record.num_stored > 0)
        .min_by_key(|(id, _)| id.variant_identifier)?;
    let variant = *variant;
    stored.num_stored -= 1;
    piece.is_preview = false;
    if let Some(entry) = housing.catalog.entries.get_mut(&decor_entry(decor_id)) {
        entry.total_num_stored = entry.total_num_stored.map(|count| count.saturating_sub(1));
        entry.total_num_placed = entry.total_num_placed.map(|count| count + 1);
    }
    Some(variant)
}

/// INFERRED: both events follow later. A storage event inside the call would start the pending
/// promotion of the shopping cart a second time.
pub(super) fn publish_promotion(
    state: &mut LuaState,
    variant: &HousingCatalogEntryVariantID,
) -> LuaResult<()> {
    dispatch_event_now(state, "HOUSING_NUM_DECOR_PLACED_CHANGED", &[])?;
    publish_storage_update(state, variant)
}

fn delete(state: &mut LuaState) -> LuaResult<u32> {
    let guid = String::from_stack(state, 1)?;
    if !is_preview(&borrow_state(state)?.housing, &guid) {
        return Ok(0);
    }
    let payload = create_string(state, &guid);
    dispatch_event_now(
        state,
        "HOUSING_DECOR_PREVIEW_LIST_REMOVE_FROM_WORLD",
        &[payload],
    )?;
    let targets = drop_record(&mut borrow_state_mut(state)?.housing, &guid);
    publish_lost_targets(state, targets)?;
    Ok(0)
}

fn is_preview(housing: &HousingState, guid: &str) -> bool {
    let piece = housing.placed_decor.find(guid);
    piece.is_some_and(|piece| piece.is_preview)
}

fn decor_entry(decor_id: i32) -> HousingCatalogEntryID {
    HousingCatalogEntryID {
        record_id: decor_id,
        entry_type: DECOR_ENTRY_TYPE,
    }
}

/// INFERRED: a decor is placeable when the catalog or the market has it. The piece itself
/// appears with the click into the world, which the host supplies.
fn start_placing(state: &mut LuaState) -> LuaResult<u32> {
    let decor_id = i32::from_stack(state, 1)?;
    Option::<i32>::from_stack(state, 2)?;
    {
        let mut sim = borrow_state_mut(state)?;
        let housing = &mut sim.housing;
        let known = housing.catalog.entries.contains_key(&decor_entry(decor_id))
            || housing.market_products.for_decor(decor_id).is_some();
        if !known {
            return Ok(0);
        }
        housing.pending_new_decor = Some(HousingCatalogEntryVariantID {
            record_id: decor_id,
            entry_type: DECOR_ENTRY_TYPE,
            variant_identifier: 0,
        });
    }
    let payload = [Val::Bool(true), Val::Num(TARGET_DECOR), Val::Bool(true)];
    dispatch_event_now(
        state,
        "HOUSING_BASIC_MODE_SELECTED_TARGET_CHANGED",
        &payload,
    )?;
    Ok(0)
}
