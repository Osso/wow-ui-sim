//! New decor that the player puts into the house, evidence: clean-room answer 579.

use super::catalog::{
    DECOR_ENTRY_TYPE, HousingCatalogEntryID, HousingCatalogEntryVariantID, HousingDecorDyeSlot,
    publish_storage_update,
};
use super::editing_input::editor_mode_is;
use super::editor::MODE_BASIC;
use super::service_requests::{Reply, request_reply};
use crate::c_api::helpers::ensure_namespace;
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string};
use crate::lua_api::state::HousingState;
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
use serde_json::{Value, json};
use sim_housing_state::placed_decor::PlacedDecor;

/// `Enum.HousingResult` values of a refused placement.
const TARGET_NOT_FOUND: f64 = 26.0;
const UNSUPPORTED_MODE: f64 = 81.0;
/// `Enum.HousingCatalogEntrySize.None`: the catalog of the host has no size.
const NO_SIZE: i32 = 0;

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    let namespace = ensure_namespace(state, "C_HousingBasicMode")?;
    table_set_rust_fn_static(state, namespace, "FinishPlacingNewDecor", finish)
}

/// VERIFIED: the call reports a refusal, and a success before it returns. INFERRED: the piece
/// exists with its GUID at the success event, because the stock decor list reads the name of the
/// new piece there. The answer found an empty GUID in that event; what Lua gets is UNKNOWN.
/// The simulator has no collision, thus each position is valid.
fn finish(state: &mut LuaState) -> LuaResult<u32> {
    if !editor_mode_is(&*borrow_state(state)?, MODE_BASIC) {
        return refuse(state, UNSUPPORTED_MODE);
    }
    let Some(placed) = place_pending(&mut borrow_state_mut(state)?.housing) else {
        return refuse(state, TARGET_NOT_FOUND);
    };
    let guid = create_string(state, &placed.guid);
    let payload = [
        guid,
        Val::Num(f64::from(NO_SIZE)),
        Val::Bool(true),
        Val::Bool(placed.variant.is_none()),
    ];
    dispatch_event_now(state, "HOUSING_DECOR_PLACE_SUCCESS", &payload)?;
    if let Some(variant) = placed.variant {
        let guid = placed.guid;
        request_reply(state, Reply::DecorPlaced { guid, variant })?;
    }
    Ok(0)
}

struct Placed {
    guid: String,
    /// What left the house chest. A preview takes nothing.
    variant: Option<HousingCatalogEntryVariantID>,
}

/// Ends the pending request and gives its piece. None without decor at the cursor.
fn place_pending(housing: &mut HousingState) -> Option<Placed> {
    if let Some(guid) = housing.pending_preview.take() {
        return Some(Placed {
            guid,
            variant: None,
        });
    }
    let variant = housing
        .pending_new_decor
        .take_if(|id| id.entry_type == DECOR_ENTRY_TYPE)?;
    let guid = place_from_chest(housing, &variant)?;
    Some(Placed {
        guid,
        variant: Some(variant),
    })
}

fn refuse(state: &mut LuaState, result: f64) -> LuaResult<u32> {
    dispatch_event_now(state, "HOUSING_DECOR_PLACE_FAILURE", &[Val::Num(result)])?;
    Ok(0)
}

/// VERIFIED: the count event comes before the completion event.
pub(super) fn complete(
    state: &mut LuaState,
    guid: &str,
    variant: &HousingCatalogEntryVariantID,
) -> LuaResult<()> {
    dispatch_event_now(state, "HOUSING_NUM_DECOR_PLACED_CHANGED", &[])?;
    let guid = create_string(state, guid);
    dispatch_event_now(state, "HOUSING_NEW_DECOR_PLACE_COMPLETE", &[guid])?;
    publish_storage_update(state, variant)
}

fn place_from_chest(
    housing: &mut HousingState,
    variant: &HousingCatalogEntryVariantID,
) -> Option<String> {
    take_from_chest(housing, variant)?;
    let entry_id = decor_entry(variant.record_id);
    let catalog = &housing.catalog;
    let name = catalog.entries.get(&entry_id).map(|row| row.name.clone());
    let presentation = catalog.presentations.get(&entry_id);
    let dye_slots = &catalog.variants.get(variant)?.dye_slots;
    let piece = NewPiece {
        decor_id: variant.record_id,
        name: name.unwrap_or_default(),
        can_customize: presentation.is_some_and(|row| row.can_customize),
        dye_slots: dye_slots.iter().map(dye_slot_data).collect(),
        is_preview: false,
    };
    Some(add_piece(housing, piece))
}

fn dye_slot_data(slot: &HousingDecorDyeSlot) -> Value {
    let mut data = json!({
        "ID": slot.id,
        "dyeColorCategoryID": slot.dye_color_category_id,
        "orderIndex": slot.order_index,
        "channel": slot.channel,
    });
    if let Some(color) = slot.dye_color_id {
        data["dyeColorID"] = json!(color);
    }
    if let Some(name) = &slot.dye_color_name {
        data["dyeColorName"] = json!(name);
    }
    data
}

pub(super) fn decor_entry(decor_id: i32) -> HousingCatalogEntryID {
    HousingCatalogEntryID {
        record_id: decor_id,
        entry_type: DECOR_ENTRY_TYPE,
    }
}

/// Moves one instance of the variant from the house chest to the placed ones. None without one.
pub(super) fn take_from_chest(
    housing: &mut HousingState,
    variant: &HousingCatalogEntryVariantID,
) -> Option<()> {
    let catalog = &mut housing.catalog;
    let stored = catalog.variants.get_mut(variant)?;
    if stored.num_stored <= 0 {
        return None;
    }
    stored.num_stored -= 1;
    if let Some(entry) = catalog.entries.get_mut(&decor_entry(variant.record_id)) {
        entry.total_num_stored = entry.total_num_stored.map(|count| count.saturating_sub(1));
        entry.total_num_placed = entry.total_num_placed.map(|count| count + 1);
    }
    Some(())
}

pub(super) struct NewPiece {
    pub(super) decor_id: i32,
    pub(super) name: String,
    pub(super) can_customize: bool,
    pub(super) dye_slots: Vec<Value>,
    pub(super) is_preview: bool,
}

/// Puts the piece into the house and gives its new GUID.
pub(super) fn add_piece(housing: &mut HousingState, piece: NewPiece) -> String {
    housing.pieces_added += 1;
    let guid = format!("Housing-Decor-{}", housing.pieces_added);
    housing.placed_decor.records.push(PlacedDecor {
        guid: guid.clone(),
        id: piece.decor_id,
        name: piece.name,
        is_locked: false,
        can_be_customized: piece.can_customize,
        can_be_removed: true,
        is_allowed_outdoors: true,
        is_allowed_indoors: true,
        is_refundable: false,
        dye_slots: piece.dye_slots,
        data_tags: serde_json::Map::new(),
        size: NO_SIZE,
        is_preview: piece.is_preview,
    });
    guid
}
