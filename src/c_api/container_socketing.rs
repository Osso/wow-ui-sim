//! Owned-item socket selection and shared socket panel publication.
use super::item_location::ItemSlot;
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::globals::missing_surface::item_socket_info::ensure_socket_state_table;
use crate::lua_api::methods::{borrow_state, create_string, create_table, table_set};
#[cfg(not(feature = "client-wrath"))]
use crate::lua_api::methods::{call_function_state, table_get};
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
use rilua::vm::{gc::arena::GcRef, state::LuaState, table::Table};
use rilua::{LuaResult, Val};
use sim_inventory::ItemSocketProjectionRow;

pub(crate) fn register(state: &mut LuaState, ns: GcRef<Table>) -> LuaResult<()> {
    if !matches!(
        crate::client_profile::ACTIVE,
        crate::client_profile::ClientProfile::Retail
            | crate::client_profile::ClientProfile::WowForever
    ) {
        return Ok(());
    }
    // Retail and Forever ContainerDocumentation.lua:534–547.
    table_set_rust_fn_static(state, ns, "SocketContainerItem", socket_container_item)?;
    // Retail Mainline/PaperDollFrame.lua:1685 and Forever Camelot:2168
    // call the same equipment-slot global.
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
    // Wrath has no supplied rows: a bag item reads its record and link, as a worn one.
    if ACTIVE == ClientProfile::Wrath {
        let gems = super::item_spell::equipped_from_bag_item(item).gem_ids();
        let rows = sim
            .item_info(item.item_id)
            .and_then(|info| equipped_socket_rows(info.socket_types, gems))
            .filter(|rows| !rows.is_empty());
        return Ok(rows.map(|rows| (item.item_id, rows)));
    }
    let rows = sim.inventory().owned_socket_rows(item.owned_identity);
    // INFERRED: only an owned item with supplied, typed sockets is eligible.
    if rows.is_empty() || rows.iter().any(|row| row.socket_type.is_none()) {
        return Ok(None);
    }
    Ok(Some((item.item_id, rows.to_vec())))
}

pub(crate) fn socket_container_item(state: &mut LuaState) -> LuaResult<u32> {
    let bag = i32::from_stack(state, 1)?;
    let slot = i32::from_stack(state, 2)?;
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
    if let Some((id, rows)) = selected_equipped_item(state, slot)? {
        open_socket_panel(state, ItemSlot::Equipment(slot), id, &rows)?;
    }
    Ok(0)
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
    let rows = equipped_socket_rows(item.socket_types, equipped.gem_ids());
    Ok(rows
        .filter(|rows| !rows.is_empty())
        .map(|rows| (equipped.item_id, rows)))
}

// VERIFIED: Forever ItemConstantsDocumentation.lua:550–580 declares these enum
// values; Blizzard_ItemSocketingUI.lua:7–26 supports the named subset below.
// INFERRED: reject a selection the original panel cannot display.
const PANEL_SOCKET_TYPES: [Option<&str>; 31] = [
    None,
    Some("Meta"),
    Some("Red"),
    Some("Yellow"),
    Some("Blue"),
    Some("Hydraulic"),
    Some("Cogwheel"),
    Some("Prismatic"),
    None,
    None,
    None,
    None,
    None,
    None,
    None,
    None,
    None,
    None,
    None,
    Some("PunchcardRed"),
    Some("PunchcardYellow"),
    Some("PunchcardBlue"),
    Some("Domination"),
    Some("Cypher"),
    Some("Tinker"),
    Some("Primordial"),
    Some("Fragrance"),
    Some("SingingThunder"),
    Some("SingingSea"),
    Some("SingingWind"),
    Some("Fiber"),
];

fn equipped_socket_rows(types: [u8; 3], gems: [u32; 3]) -> Option<Vec<ItemSocketProjectionRow>> {
    types
        .into_iter()
        .zip(gems)
        .filter(|(kind, _)| *kind != 0)
        .map(|(kind, gem)| {
            let socket_type = PANEL_SOCKET_TYPES
                .get(usize::from(kind))
                .copied()
                .flatten()?;
            Some(ItemSocketProjectionRow {
                socket_type: Some(socket_type.to_string()),
                gem_icon: None,
                gem_item_id: (gem != 0).then_some(gem),
            })
        })
        .collect()
}

fn open_socket_panel(
    state: &mut LuaState,
    location: ItemSlot,
    id: u32,
    rows: &[ItemSocketProjectionRow],
) -> LuaResult<()> {
    let level = owned_description_level(state, location)?;
    let root = ensure_socket_state_table(state);
    let info = item_info(state, id);
    if let Some(level) = level {
        table_set(state, info, "ownedItemLevel", Val::Num(f64::from(level)));
    }
    table_set(state, root, "itemInfo", info);
    publish_socket_rows(state, root, rows);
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

#[cfg(not(feature = "client-wrath"))]
fn show_socket_panel(state: &mut LuaState) -> LuaResult<()> {
    let show = table_get(state, Val::Table(state.global), "ShowItemSocketingFrame");
    call_function_state(state, show, &[])?;
    Ok(())
}

/// `FrameXML/UIParent.lua:990-994` loads and shows the panel on this event.
#[cfg(feature = "client-wrath")]
fn show_socket_panel(state: &mut LuaState) -> LuaResult<()> {
    crate::lua_api::globals::state_backed_queries::dispatch_event_now(
        state,
        "SOCKET_INFO_UPDATE",
        &[],
    )
}

// INFERRED (R88h247): snapshot the selected copy's level with the dialog.
fn owned_description_level(state: &LuaState, location: ItemSlot) -> LuaResult<Option<u32>> {
    Ok(super::item_upgrade_preview::owned_level(
        &*borrow_state(state)?,
        location,
    ))
}

pub(crate) fn item_info(state: &mut LuaState, id: u32) -> Val {
    let row = create_table(state);
    table_set(state, row, "itemID", Val::Num(f64::from(id)));
    if let Some(item) = crate::items::get_item(id) {
        let name = create_string(state, item.name);
        table_set(state, row, "name", name);
        table_set(
            state,
            row,
            "icon",
            Val::Num(f64::from(item.icon_file_data_id)),
        );
        table_set(state, row, "quality", Val::Num(f64::from(item.quality)));
    } else if let Some((name, quality)) = super::item_spell::lookup_gem(id) {
        // Gems without an item record still have a name in the gem table.
        let name = create_string(state, name);
        table_set(state, row, "name", name);
        table_set(state, row, "quality", Val::Num(f64::from(quality)));
    }
    if let Some(link) = super::item_spell::item_link_for_id(id) {
        let link = create_string(state, &link);
        table_set(state, row, "link", link);
    }
    row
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
) {
    let types = create_table(state);
    let gems = create_table(state);
    for (index, row) in rows.iter().enumerate() {
        let index = index as i64 + 1;
        if let Some(kind) = &row.socket_type {
            let kind = create_string(state, panel_socket_name(kind));
            super::helpers::set_table_array(state, types, index, kind);
        }
        if let Some(id) = row.gem_item_id {
            let gem = item_info(state, id);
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
}
