//! Decor that the player tries in the house before he buys it.
//!
//! Evidence: clean-room answer 572, the housing documentation and the stock shopping cart.

use super::catalog::{
    DECOR_ENTRY_TYPE, HousingCatalogEntryID, HousingCatalogEntryVariantID, publish_storage_update,
};
use super::placed_decor::{TARGET_DECOR, drop_record, publish_lost_targets};
use super::service_requests::{Reply, request_reply};
use crate::c_api::helpers::{allocate_lua_value_from_json, ensure_namespace};
use crate::lua_api::SimState;
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string};
use crate::lua_api::state::HousingState;
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, RustFn, Val};
use serde_json::{Value, json};
use sim_housing_state::placed_decor::PlacedDecor;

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
    housing.pending_preview = None;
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
    remove_from_world(state, &guid)?;
    Ok(0)
}

fn remove_from_world(state: &mut LuaState, guid: &str) -> LuaResult<()> {
    if !is_preview(&borrow_state(state)?.housing, guid) {
        return Ok(());
    }
    let payload = create_string(state, guid);
    dispatch_event_now(
        state,
        "HOUSING_DECOR_PREVIEW_LIST_REMOVE_FROM_WORLD",
        &[payload],
    )?;
    let targets = drop_record(&mut borrow_state_mut(state)?.housing, guid);
    publish_lost_targets(state, targets)
}

/// INFERRED: a placement that the player cancels takes its preview out of the world.
pub(super) fn cancel_placement(state: &mut LuaState) -> LuaResult<()> {
    let pending = borrow_state_mut(state)?.housing.pending_preview.take();
    match pending {
        Some(guid) => remove_from_world(state, &guid),
        None => Ok(()),
    }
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

fn start_placing(state: &mut LuaState) -> LuaResult<u32> {
    let decor_id = i32::from_stack(state, 1)?;
    let bundle_id = Option::<i32>::from_stack(state, 2)?;
    let Some(item) = preview_item(&*borrow_state(state)?, decor_id, bundle_id) else {
        return Ok(0);
    };
    cancel_placement(state)?;
    let guid = add_piece(&mut borrow_state_mut(state)?.housing, &item);
    let item = allocate_lua_value_from_json(state, &item.event_data(&guid));
    dispatch_event_now(state, "HOUSING_DECOR_ADD_TO_PREVIEW_LIST", &[item])?;
    let target = [Val::Bool(true), Val::Num(TARGET_DECOR), Val::Bool(true)];
    dispatch_event_now(state, "HOUSING_BASIC_MODE_SELECTED_TARGET_CHANGED", &target)?;
    Ok(0)
}

struct PreviewItem {
    decor_id: i32,
    item_id: i32,
    name: String,
    icon: i32,
    can_customize: bool,
    offer: Offer,
}

/// How the shop sells the decor of a preview.
enum Offer {
    Bundle(i32),
    Product {
        id: i32,
        price: f64,
        original_price: Option<f64>,
    },
}

/// INFERRED: a decor is placeable when the catalog has its item and the shop sells it, alone or
/// in the given bundle.
fn preview_item(sim: &SimState, decor_id: i32, bundle_id: Option<i32>) -> Option<PreviewItem> {
    let catalog = &sim.housing.catalog;
    let entry = catalog.entries.get(&decor_entry(decor_id))?;
    let presentation = catalog.presentations.get(&decor_entry(decor_id))?;
    let offer = match bundle_id {
        Some(id) => {
            let bundles = sim.housing_bundles.ids_with_decor(decor_id);
            Offer::Bundle(bundles.contains(&id).then_some(id)?)
        }
        None => {
            let product = sim.housing.market_products.for_decor(decor_id)?;
            Offer::Product {
                id: product.product_id,
                price: product.price,
                original_price: product.original_price,
            }
        }
    };
    Some(PreviewItem {
        decor_id,
        item_id: entry.item_id?,
        name: entry.name.clone(),
        icon: presentation.icon_texture,
        can_customize: presentation.can_customize,
        offer,
    })
}

impl PreviewItem {
    /// `HousingPreviewItemData`. The prices follow the rows that the stock cart makes: a bundle
    /// child costs nothing, and a discounted product has its original price as `price`.
    fn event_data(&self, guid: &str) -> Value {
        let mut data = json!({
            "decorGUID": guid,
            "isBundleParent": false,
            "isBundleChild": matches!(self.offer, Offer::Bundle(_)),
            "id": self.item_id,
            "decorID": self.decor_id,
            "name": self.name,
            "icon": self.icon,
        });
        match self.offer {
            Offer::Bundle(id) => {
                data["bundleCatalogShopProductID"] = json!(id);
                data["price"] = json!(0);
            }
            Offer::Product {
                id,
                price,
                original_price,
            } => {
                data["productID"] = json!(id);
                data["price"] = json!(original_price.unwrap_or(price));
                if original_price.is_some() {
                    data["salePrice"] = json!(price);
                }
            }
        }
        data
    }
}

/// Puts the piece at the cursor. INFERRED: it has its GUID from the start of the placement.
fn add_piece(housing: &mut HousingState, item: &PreviewItem) -> String {
    housing.previews_started += 1;
    let guid = format!("Housing-Preview-{}", housing.previews_started);
    housing.placed_decor.records.push(PlacedDecor {
        guid: guid.clone(),
        id: item.decor_id,
        name: item.name.clone(),
        is_locked: false,
        can_be_customized: item.can_customize,
        can_be_removed: true,
        is_allowed_outdoors: true,
        is_allowed_indoors: true,
        is_refundable: false,
        dye_slots: Vec::new(),
        data_tags: serde_json::Map::new(),
        size: 0,
        is_preview: true,
    });
    housing.pending_preview = Some(guid.clone());
    guid
}
