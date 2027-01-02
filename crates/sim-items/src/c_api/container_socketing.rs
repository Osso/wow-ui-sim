//! Owned-item socket selection and shared socket panel publication.
use super::item_descriptor::instance_socket_extra;
use super::item_location::ItemSlot;
use super::socket_types::socket_rows;
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::items::ItemInfo;
use crate::lua_api::globals::missing_surface::item_socket_info::ensure_socket_state_table;
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, create_string, create_table, table_set,
};
#[cfg(modern_retail_api)]
use crate::lua_api::methods::{call_function_state, table_get};
use crate::lua_api::state::EquippedItem;
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
use rilua::vm::{gc::arena::GcRef, state::LuaState, table::Table};
use rilua::{LuaResult, Val};
use sim_inventory::ItemSocketProjectionRow;

pub fn register(state: &mut LuaState, ns: GcRef<Table>) -> LuaResult<()> {
    if ACTIVE == ClientProfile::Wrath {
        return Ok(()); // Globals there: `wrath_item_socketing.rs`.
    }
    // Retail and Forever ContainerDocumentation.lua:534–547; Mists, Era and Anniversary :412.
    table_set_rust_fn_static(state, ns, "SocketContainerItem", socket_container_item)?;
    // Retail Mainline/PaperDollFrame.lua:1685 and Forever Camelot:2168
    // call the same equipment-slot global; so does Mists Cata/PaperDollFrame.lua:2627.
    table_set_rust_fn_static(
        state,
        state.global,
        "SocketInventoryItem",
        socket_inventory_item,
    )?;
    Ok(())
}

pub(crate) fn selected_item(
    state: &LuaState,
    bag: i32,
    slot: i32,
) -> LuaResult<Option<(u32, Vec<ItemSocketProjectionRow>)>> {
    let sim = borrow_state(state)?;
    let Some(item) = sim.bag_items.get(&(bag, slot)) else {
        return Ok(None);
    };
    let supplied = sim.inventory().owned_socket_rows(item.owned_identity);
    // Without supplied rows a bag item reads its record and link, as a worn one.
    if supplied.is_empty() {
        let link = super::item_spell::equipped_from_bag_item(item);
        let rows = sim
            .item_info(item.item_id)
            .and_then(|info| panel_socket_rows(info, &link));
        return Ok(rows.map(|rows| (item.item_id, rows)));
    }
    // INFERRED: an item with a supplied socket without a type is not eligible.
    let typed = supplied.iter().all(|row| row.socket_type.is_some());
    Ok(typed.then(|| (item.item_id, supplied.to_vec())))
}

pub(crate) fn socket_container_item(state: &mut LuaState) -> LuaResult<u32> {
    let bag = i32::from_stack(state, 1)?;
    let slot = i32::from_stack(state, 2)?;
    let item = borrow_state(state)?
        .bag_items
        .get(&(bag, slot))
        .map(|item| item.item_id);
    if open_artifact(state, item, false)? {
        state.push(Val::Bool(true));
        return Ok(1);
    }
    let Some((id, rows)) = selected_item(state, bag, slot)? else {
        state.push(Val::Bool(false));
        return Ok(1);
    };
    let location = ItemSlot::Bag(bag, slot);
    open_socket_panel(state, location, id, &rows)?;
    state.push(Val::Bool(true));
    Ok(1)
}

pub(crate) fn socket_inventory_item(state: &mut LuaState) -> LuaResult<u32> {
    let slot = i32::from_stack(state, 1)?;
    let item = borrow_state(state)?
        .player
        .equipped_items
        .get(&slot)
        .map(|item| item.item_id);
    if open_artifact(state, item, true)? {
        return Ok(0);
    }
    if let Some((id, rows)) = selected_equipped_item(state, slot)? {
        open_socket_panel(state, ItemSlot::Equipment(slot), id, &rows)?;
    }
    Ok(0)
}

/// VERIFIED (answer 688, Retail): the client opens the view of an artifact at once, with this event.
fn open_artifact(state: &mut LuaState, item: Option<u32>, equipped: bool) -> LuaResult<bool> {
    let view = {
        let sim = borrow_state(state)?;
        item.and_then(|id| crate::artifacts::view(id, sim.item_info(id)?, equipped))
    };
    let Some(view) = view else {
        return Ok(false);
    };
    borrow_state_mut(state)?.viewed_artifact = view;
    dispatch_event_now(state, "ARTIFACT_UPDATE", &[Val::Bool(true)])?;
    Ok(true)
}

pub(crate) fn selected_equipped_item(
    state: &LuaState,
    slot: i32,
) -> LuaResult<Option<(u32, Vec<ItemSocketProjectionRow>)>> {
    let sim = borrow_state(state)?;
    let Some(equipped) = sim.player.equipped_items.get(&slot) else {
        return Ok(None);
    };
    let Some(item) = sim.item_info(equipped.item_id) else {
        return Ok(None);
    };
    let rows = panel_socket_rows(item, equipped);
    Ok(rows.map(|rows| (equipped.item_id, rows)))
}

/// VERIFIED: `Blizzard_ItemSocketingUI.lua:7-26` has no art for the relic types Iron to Holy.
/// INFERRED: a selection that the original panel cannot display does not open it.
fn panel_socket_rows(item: &ItemInfo, link: &EquippedItem) -> Option<Vec<ItemSocketProjectionRow>> {
    const RELIC_TYPES: std::ops::RangeInclusive<u8> = 8..=18;
    let has_relic = item
        .socket_types
        .iter()
        .any(|kind| RELIC_TYPES.contains(kind));
    let added = instance_socket_extra(0, link.enchant_id() as i32);
    let rows = socket_rows(item, link.gem_ids(), added);
    (!has_relic && !rows.is_empty()).then_some(rows)
}

fn open_socket_panel(
    state: &mut LuaState,
    location: ItemSlot,
    id: u32,
    rows: &[ItemSocketProjectionRow],
) -> LuaResult<()> {
    let level = owned_description_level(state, location)?;
    let root = ensure_socket_state_table(state);
    let info = item_info(state, id)?;
    if let Some(level) = level {
        table_set(state, info, "ownedItemLevel", Val::Num(f64::from(level)));
    }
    table_set(state, root, "itemInfo", info);
    publish_socket_rows(state, root, rows)?;
    table_set(state, root, "isOpen", Val::Bool(true));
    record_location(state, root, location);
    show_socket_panel(state)
}

/// Accepting sockets has to find the item again.
fn record_location(state: &mut LuaState, root: Val, location: ItemSlot) {
    let (equipment, bag, slot) = match location {
        ItemSlot::Equipment(slot) => (Val::Num(slot.into()), Val::Nil, Val::Nil),
        ItemSlot::Bag(bag, slot) => (Val::Nil, Val::Num(bag.into()), Val::Num(slot.into())),
    };
    table_set(state, root, "equipmentSlot", equipment);
    table_set(state, root, "bag", bag);
    table_set(state, root, "slot", slot);
}

#[cfg(modern_retail_api)]
fn show_socket_panel(state: &mut LuaState) -> LuaResult<()> {
    let show = table_get(state, Val::Table(state.global), "ShowItemSocketingFrame");
    call_function_state(state, show, &[])?;
    Ok(())
}

/// Wrath `FrameXML/UIParent.lua:990-994` and Mists `Mists/UIParent.lua:992-995` load and show
/// the panel on this event.
#[cfg(not(modern_retail_api))]
fn show_socket_panel(state: &mut LuaState) -> LuaResult<()> {
    dispatch_event_now(state, "SOCKET_INFO_UPDATE", &[])
}

// INFERRED (R88h247): snapshot the selected copy's level with the dialog.
fn owned_description_level(state: &LuaState, location: ItemSlot) -> LuaResult<Option<u32>> {
    Ok(super::item_upgrade_preview::owned_level(
        &*borrow_state(state)?,
        location,
    ))
}

pub(crate) fn item_info(state: &mut LuaState, id: u32) -> LuaResult<Val> {
    let row = create_table(state);
    table_set(state, row, "itemID", Val::Num(f64::from(id)));
    let (item, gem, link) = {
        let sim = borrow_state(state)?;
        let link = super::item_spell::item_link_for_id(&sim, id);
        (
            sim.item_info(id),
            super::item_spell::lookup_gem(&sim, id),
            link,
        )
    };
    if let Some((name, quality)) = gem {
        let name = create_string(state, name);
        table_set(state, row, "name", name);
        table_set(state, row, "quality", Val::Num(f64::from(quality)));
    }
    if let Some(item) = item {
        let icon = Val::Num(f64::from(item.icon_file_data_id));
        table_set(state, row, "icon", icon);
    }
    if let Some(link) = link {
        let link = create_string(state, &link);
        table_set(state, row, "link", link);
    }
    Ok(row)
}

/// Wrath `GEM_TYPE_INFO` names the prismatic socket "Socket".
fn panel_socket_name(kind: &str) -> &str {
    if cfg!(feature = "client-wrath") && kind == "Prismatic" {
        "Socket"
    } else {
        kind
    }
}

pub(crate) fn publish_socket_rows(
    state: &mut LuaState,
    root: Val,
    rows: &[ItemSocketProjectionRow],
) -> LuaResult<()> {
    let types = create_table(state);
    let gems = create_table(state);
    for (index, row) in rows.iter().enumerate() {
        let index = index as i64 + 1;
        if let Some(kind) = &row.socket_type {
            let kind = create_string(state, panel_socket_name(kind));
            super::helpers::set_table_array(state, types, index, kind);
        }
        if let Some(id) = row.gem_item_id {
            let gem = item_info(state, id)?;
            super::helpers::set_table_array(state, gems, index, gem);
        }
    }
    table_set(state, root, "numSockets", Val::Num(rows.len() as f64));
    table_set(state, root, "socketTypes", types);
    table_set(state, root, "existingSockets", gems);
    for key in ["newSockets", "clickProposals"] {
        let empty = create_table(state);
        table_set(state, root, key, empty);
    }
    table_set(state, root, "hasBoundGemProposed", Val::Bool(false));
    Ok(())
}
