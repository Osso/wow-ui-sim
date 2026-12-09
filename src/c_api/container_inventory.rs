//! Shared bag/cursor/equipment transfers for C_Container and legacy globals.
//!
//! Bag payloads retain links and durability. Equipment enchants and gems are outside this transfer model.

use crate::c_api::container_actions::ContainerUseRequest;
use crate::c_api::item_location::ItemSlot;
use crate::c_api::item_upgrade_eligibility;
use crate::lua_api::globals::real::cursor_model;
use crate::lua_api::methods::borrow_state_mut;
use crate::lua_api::state::{BagItem, CursorInfo, CursorItemOrigin, EquippedItem, SimState};
use crate::lua_bridge::{stack_val, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    let container = super::ensure_namespace(state, "C_Container")?;
    table_set_rust_fn_static(
        state,
        container,
        "PickupContainerItem",
        pickup_container_item,
    )?;
    table_set_rust_fn_static(state, container, "SplitContainerItem", split_container_item)?;
    table_set_rust_fn_static(state, container, "UseContainerItem", use_container_item)
}

// Simulator-authored validation: finite integer arguments only; no coercion.
fn read_integer_argument(state: &LuaState, index: i32) -> Option<i32> {
    match stack_val(state, index) {
        Val::Num(value) => {
            let in_range = value >= i32::MIN as f64 && value <= i32::MAX as f64;
            (in_range && value.fract() == 0.0).then_some(value as i32)
        }
        _ => None,
    }
}

pub(crate) fn split_container_item(state: &mut LuaState) -> LuaResult<u32> {
    let (Some(bag), Some(slot), Some(amount)) = (
        read_integer_argument(state, 1),
        read_integer_argument(state, 2),
        read_integer_argument(state, 3),
    ) else {
        return Ok(0);
    };
    let item = split_bag_stack(&mut *borrow_state_mut(state)?, (bag, slot), amount);
    if let Some(item) = item {
        cursor_model::place_bag_item(state, item, bag, slot)?;
        if crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::Retail {
            super::new_items::publish_bag_receipt(state, bag)?;
        }
    }
    Ok(0)
}

fn split_bag_stack(sim: &mut SimState, source: (i32, i32), amount: i32) -> Option<BagItem> {
    if sim.cursor_item.is_some() {
        return None;
    }
    let item = sim.bag_items.get_mut(&source)?;
    if amount <= 0 || amount >= item.stack_count {
        return None;
    }
    item.stack_count -= amount;
    let split = BagItem {
        owned_identity: None,
        stack_count: amount,
        ..item.clone()
    };
    item_upgrade_eligibility::discard_cursor(sim);
    Some(split)
}

// An ordinary use records a request; a merchant or bank can instead settle a transfer.
pub(crate) fn use_container_item(state: &mut LuaState) -> LuaResult<u32> {
    let (Some(bag), Some(slot)) = (
        read_integer_argument(state, 1),
        read_integer_argument(state, 2),
    ) else {
        return Ok(0);
    };
    #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
    {
        use crate::lua_api::globals::real::merchant_purchases::sell_player_bag_slot;
        if sell_player_bag_slot(state, (bag, slot))? {
            return Ok(0);
        }
    }
    #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
    {
        if try_bank_or_letter_use(state, (bag, slot))? {
            return Ok(0);
        }
    }
    submit_container_use(&mut *borrow_state_mut(state)?, bag, slot);
    Ok(0)
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn try_bank_or_letter_use(state: &mut LuaState, slot: (i32, i32)) -> LuaResult<bool> {
    let bank = read_integer_argument(state, 4);
    if super::forever_startup::bank_access::use_container_slot(state, slot, bank)? {
        return Ok(true);
    }
    crate::lua_api::globals::real::interaction_dialogs::open_copied_letter(state, slot)
}

/// Record an accepted use of the item at a container slot.
pub(crate) fn submit_container_use(sim: &mut SimState, bag: i32, slot: i32) {
    try_submit_container_use(sim, bag, slot);
}

pub(crate) fn try_submit_container_use(sim: &mut SimState, bag: i32, slot: i32) -> bool {
    let Some((item_id, count)) = sim.get_bag_item(bag, slot) else {
        return false;
    };
    if count <= 0 || !sim.container_actions.usable_items.contains(&item_id) {
        return false;
    }
    sim.container_actions
        .use_requests
        .push(ContainerUseRequest { bag, slot, item_id });
    true
}

fn read_slot_argument(state: &LuaState, index: i32) -> Option<i32> {
    match stack_val(state, index) {
        Val::Num(value) => Some(value as i32),
        _ => None,
    }
}

pub(crate) fn pickup_container_item(state: &mut LuaState) -> LuaResult<u32> {
    let (Some(bag), Some(slot)) = (read_slot_argument(state, 1), read_slot_argument(state, 2))
    else {
        return Ok(0);
    };
    #[cfg(feature = "client-retail")]
    if super::item_spell::item_equip::is_selected_for_mail(
        &*crate::lua_api::methods::borrow_state(state)?,
        ItemSlot::Bag(bag, slot),
    ) {
        return Ok(0);
    }
    #[cfg(feature = "client-wowforever")]
    if super::item_spell::item_equip::is_locked_at(
        &*crate::lua_api::methods::borrow_state(state)?,
        ItemSlot::Bag(bag, slot),
    ) {
        return Ok(0);
    }
    #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
    if super::merchant_repair::repair_bag_click(state, (bag, slot))? {
        return Ok(0);
    }
    transfer_bag_slot(state, bag, slot)?;
    Ok(0)
}

fn transfer_bag_slot(state: &mut LuaState, bag: i32, slot: i32) -> LuaResult<()> {
    #[cfg(feature = "client-retail")]
    if crate::lua_api::globals::real::merchant_purchases::checkout_held_offer_at(
        state,
        (bag, slot),
    )? {
        return Ok(());
    }
    if try_merge_bag_stack(state, bag, slot)? {
        return Ok(());
    }
    let (dropping, displaced) = swap_bag_slot_and_cursor(&mut *borrow_state_mut(state)?, bag, slot);
    if let Some(item) = displaced {
        cursor_model::place_bag_item(state, item, bag, slot)?;
    } else if dropping {
        cursor_model::clear(state)?;
    } else {
        return Ok(());
    }
    // INFERRED: notify observers after inventory and cursor settle.
    super::new_items::publish_bag_receipt(state, bag)
}

// INFERRED: identical fungible payloads merge within the catalog stack limit.
fn try_merge_bag_stack(state: &mut LuaState, bag: i32, slot: i32) -> LuaResult<bool> {
    let merged = merge_bag_stack(&mut *borrow_state_mut(state)?, (bag, slot));
    let Some((moved, exhausted)) = merged else {
        return Ok(false);
    };
    if exhausted {
        cursor_model::clear(state)?;
    }
    if moved > 0 {
        super::new_items::publish_bag_receipt(state, bag)?;
    }
    Ok(true)
}

fn merge_bag_stack(sim: &mut SimState, slot: (i32, i32)) -> Option<(i32, bool)> {
    let held = read_cursor_bag_item(sim)?;
    let dest = sim.bag_items.get_mut(&slot)?;
    let moved = held.stack_count.min(matching_stack_room(&held, dest)?);
    dest.stack_count += moved;
    let exhausted = moved == held.stack_count;
    if exhausted {
        item_upgrade_eligibility::discard_cursor(sim);
    } else if let Some(CursorInfo::Item { stack_count, .. }) = &mut sim.cursor_item {
        *stack_count -= moved;
    }
    Some((moved, exhausted))
}

/// INFERRED: available space for matching fungible payloads within the catalog limit.
pub(crate) fn matching_stack_room(incoming: &BagItem, dest: &BagItem) -> Option<i32> {
    let limit = crate::items::get_item(incoming.item_id)?.stackable as i32;
    if limit <= 1 || !stack_payloads_match(incoming, dest) {
        return None;
    }
    Some(limit.saturating_sub(dest.stack_count).max(0))
}

fn stack_payloads_match(a: &BagItem, b: &BagItem) -> bool {
    a.item_id == b.item_id
        && a.owned_identity.is_none()
        && b.owned_identity.is_none()
        && a.hyperlink == b.hyperlink
        && a.durability == b.durability
        && a.applied_transmog == b.applied_transmog
}

/// INFERRED (R88h237 pending): return the held units to their source if they fit.
/// A staged pickup has no bag details and leaves the original record in place.
#[cfg(feature = "client-retail")]
pub(crate) fn return_bag_cursor_to_source(sim: &mut SimState) -> Result<Option<i32>, ()> {
    let Some(details) = sim.cursor_storage.bag_details.as_ref() else {
        return Ok(None);
    };
    let CursorItemOrigin::Bag { bag, slot } = details.origin else {
        return Ok(None);
    };
    let Some(held) = read_cursor_bag_item(sim) else {
        return Ok(None);
    };
    let source = (bag, slot);
    if let Some(item) = sim.bag_items.get_mut(&source) {
        if !matching_stack_room(&held, item).is_some_and(|room| room >= held.stack_count) {
            return Err(());
        }
        item.stack_count += held.stack_count;
    } else {
        swap_bag_slot_and_cursor(sim, bag, slot);
    }
    Ok(Some(bag))
}

pub(crate) fn restore_cursor_to_empty_bag_slot(
    state: &mut LuaState,
    bag: i32,
    slot: i32,
) -> LuaResult<bool> {
    {
        let mut sim = borrow_state_mut(state)?;
        if sim.bag_items.contains_key(&(bag, slot)) || read_cursor_bag_item(&sim).is_none() {
            return Ok(false);
        }
        swap_bag_slot_and_cursor(&mut sim, bag, slot);
    }
    Ok(true)
}

fn swap_bag_slot_and_cursor(sim: &mut SimState, bag: i32, slot: i32) -> (bool, Option<BagItem>) {
    let held = read_cursor_bag_item(sim);
    let dropping = held.is_some();
    item_upgrade_eligibility::swap_with_cursor(sim, ItemSlot::Bag(bag, slot));
    let displaced = match held {
        Some(item) => sim.insert_new_bag_item((bag, slot), item),
        None => sim.remove_bag_item((bag, slot)),
    };
    (dropping, displaced)
}

#[cfg(feature = "client-wowforever")]
pub(crate) fn bag_item_on_cursor_at(sim: &SimState, bag: i32, slot: i32) -> Option<BagItem> {
    let CursorInfo::Item { origin, .. } = sim.cursor_item.as_ref()? else {
        return None;
    };
    if *origin != (CursorItemOrigin::Bag { bag, slot }) {
        return None;
    }
    read_cursor_bag_item(sim)
}

/// Apply a transfer's resulting cursor through the shared clear/place model.
fn apply_cursor(state: &mut LuaState, next: Option<CursorInfo>) -> LuaResult<()> {
    match next {
        Some(cursor) => cursor_model::place(state, cursor),
        None => cursor_model::clear(state),
    }
}

pub(crate) fn read_cursor_bag_item(sim: &SimState) -> Option<BagItem> {
    let CursorInfo::Item {
        item_id,
        stack_count,
        applied_transmog,
        owned_identity,
        origin,
    } = sim.cursor_item.as_ref()?
    else {
        return None;
    };
    let details = sim
        .cursor_storage
        .bag_details
        .as_ref()
        .filter(|details| details.origin == *origin && details.item_id == *item_id);
    Some(BagItem {
        item_id: *item_id,
        stack_count: *stack_count,
        hyperlink: details.and_then(|details| details.hyperlink.clone()),
        durability: details.and_then(|details| details.durability),
        applied_transmog: *applied_transmog,
        owned_identity: *owned_identity,
    })
}

pub(crate) fn pickup_inventory_item(state: &mut LuaState) -> LuaResult<u32> {
    let Some(slot) = read_slot_argument(state, 1) else {
        return Ok(0);
    };
    #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
    if super::merchant_repair::repair_equipped_click(state, slot)? {
        return Ok(0);
    }
    let next = {
        let mut sim = borrow_state_mut(state)?;
        if matches!(sim.cursor_item, Some(CursorInfo::Item { .. })) {
            equip_held_item(&mut sim, slot)
        } else if sim.player.equipped_items.contains_key(&slot) {
            item_upgrade_eligibility::swap_with_cursor(&mut sim, ItemSlot::Equipment(slot));
            let item = sim
                .player
                .equipped_items
                .remove(&slot)
                .expect("checked equipment");
            clear_equipped_bag_identity(&mut sim, slot, &item);
            Some(Some(create_equipped_cursor(item, slot)))
        } else {
            None
        }
    };
    if let Some(next) = next {
        apply_cursor(state, next)?;
    }
    Ok(0)
}

pub(crate) fn equip_cursor_item(state: &mut LuaState) -> LuaResult<u32> {
    let Some(slot) = read_slot_argument(state, 1) else {
        return Ok(0);
    };
    let next = equip_held_item(&mut *borrow_state_mut(state)?, slot);
    if let Some(next) = next {
        apply_cursor(state, next)?;
    }
    Ok(0)
}

pub(crate) fn auto_equip_cursor_item(state: &mut LuaState) -> LuaResult<u32> {
    let Some(slot) = crate::c_api::item_spell::cursor_slot_compatibility::auto_equip_slot(state)?
    else {
        return Ok(0);
    };
    let next = equip_held_item(&mut *borrow_state_mut(state)?, slot);
    if let Some(next) = next {
        apply_cursor(state, next)?;
    }
    Ok(0)
}

// Existing EquipCursorItem swap operation, also used by PickupInventoryItem
// when a cursor item is held (Camelot PaperDollFrame's auto-equip path).
// Returns the resulting cursor, or None when no item is held.
fn equip_held_item(sim: &mut SimState, slot: i32) -> Option<Option<CursorInfo>> {
    let Some(CursorInfo::Item {
        item_id,
        applied_transmog,
        owned_identity,
        ..
    }) = &sim.cursor_item
    else {
        return None;
    };
    let incoming = EquippedItem {
        item_id: *item_id,
        enchant_id: 0,
        gem_ids: [0; 3],
        applied_transmog: *applied_transmog,
        owned_identity: *owned_identity,
    };
    item_upgrade_eligibility::swap_with_cursor(sim, ItemSlot::Equipment(slot));
    let incoming_id = incoming.item_id;
    let incoming_identity = incoming.owned_identity;
    let displaced = sim.player.equipped_items.insert(slot, incoming);
    if let Some(item) = &displaced {
        clear_equipped_bag_identity(sim, slot, item);
    }
    if let Some(bag) = sim
        .bag_info
        .values_mut()
        .find(|bag| bag.inventory_slot == Some(slot) && bag.item_id == Some(incoming_id))
    {
        bag.owned_identity = incoming_identity;
    }
    Some(displaced.map(|item| create_equipped_cursor(item, slot)))
}

fn clear_equipped_bag_identity(sim: &mut SimState, slot: i32, item: &EquippedItem) {
    if let Some(identity) = item.owned_identity {
        if let Some(bag) = sim.bag_info.values_mut().find(|bag| {
            bag.inventory_slot == Some(slot)
                && bag.item_id == Some(item.item_id)
                && bag.owned_identity == Some(identity)
        }) {
            bag.owned_identity = None;
        }
    }
}

fn create_equipped_cursor(item: EquippedItem, slot: i32) -> CursorInfo {
    CursorInfo::Item {
        owned_identity: item.owned_identity,
        item_id: item.item_id,
        stack_count: 1,
        origin: CursorItemOrigin::Equipped { slot },
        applied_transmog: item.applied_transmog,
    }
}
