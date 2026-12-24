//! Shared bag/cursor/equipment transfers for C_Container and legacy globals.
//!
//! Bag payloads retain links and durability. Equipment enchants and gems are outside this transfer model.

use crate::c_api::c_challenge_mode::KeystoneLocation;
use crate::c_api::classic_bag_slots;
use crate::c_api::container_actions::{ContainerUseRequest, EquippedUseRequest};
use crate::c_api::item_location::{ItemSlot, location_number};
use crate::c_api::item_spell::item_equip::is_selected_for_mail;
use crate::c_api::item_spell::item_use_confirm::use_item_at;
use crate::c_api::item_upgrade_eligibility;
use crate::lua_api::globals::real::cursor_model;
use crate::lua_api::globals::real::merchant_purchases::{Destination, checkout_held_offer};
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_api::state::classic_bag_layout;
use crate::lua_api::state::{CursorInfo, CursorItemOrigin, EquippedItem, SimState};
use crate::lua_bridge::{stack_val, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
use sim_inventory::BagItem;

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
        if crate::client_profile::ACTIVE.uses_retail_model()
            || classic_bag_layout::layout().is_some()
        {
            classic_bag_slots::publish_slot_change(state, bag, slot)?;
        }
    }
    Ok(0)
}

fn split_bag_stack(sim: &mut SimState, source: (i32, i32), amount: i32) -> Option<BagItem> {
    if sim.cursor_item.is_some() {
        return None;
    }
    #[cfg(feature = "retail-12-1-5")]
    if super::scenario_observations::mount_equipment::locked_at_source(sim, source) {
        return None;
    }
    if is_selected_for_mail(sim, ItemSlot::Bag(source.0, source.1)) {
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

/// `/use 13` and `/use 0 3` give their numbers as text: Wrath `FrameXML/ChatFrame.lua:987-1007`,
/// other clients `Blizzard_ChatFrameBase/Shared/ChatFrameUtil.lua`.
fn read_use_argument(state: &LuaState, index: i32) -> Option<i32> {
    let number = location_number(state, stack_val(state, index))?;
    let in_range = number >= f64::from(i32::MIN) && number <= f64::from(i32::MAX);
    (in_range && number.fract() == 0.0).then_some(number as i32)
}

// A merchant or bank transfers the item and an equippable item is equipped; else a use request.
pub(crate) fn use_container_item(state: &mut LuaState) -> LuaResult<u32> {
    let (Some(bag), Some(slot)) = (read_use_argument(state, 1), read_use_argument(state, 2)) else {
        return Ok(0);
    };
    // INFERRED: an item in the outgoing letter cannot be used, sold or banked.
    if is_selected_for_mail(&*borrow_state(state)?, ItemSlot::Bag(bag, slot)) {
        return Ok(0);
    }
    if classic_bag_slots::transfer_at_bank(state, bag, slot)? {
        return Ok(0);
    }
    if crate::lua_api::globals::real::merchant_purchases::sell_player_bag_slot(state, (bag, slot))?
    {
        return Ok(0);
    }
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    {
        if try_bank_or_letter_use(state, (bag, slot))? {
            return Ok(0);
        }
    }
    if crate::lua_api::globals::real::legacy_auction::use_bag_item(state, (bag, slot))? {
        return Ok(0);
    }
    if crate::c_api::item_spell::item_equip::equip_used_bag_item(state, (bag, slot))? {
        return Ok(0);
    }
    use_item_at(state, ItemSlot::Bag(bag, slot))?;
    Ok(0)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn try_bank_or_letter_use(state: &mut LuaState, slot: (i32, i32)) -> LuaResult<bool> {
    let bank = read_integer_argument(state, 4);
    if super::forever_startup::bank_access::use_container_slot(state, slot, bank)? {
        return Ok(true);
    }
    crate::lua_api::globals::real::interaction_dialogs::open_copied_letter(state, slot)
}

/// `UseInventoryItem(slot, target)`. The target is not modeled.
pub(crate) fn use_inventory_item(state: &mut LuaState) -> LuaResult<u32> {
    if let Some(slot) = read_use_argument(state, 1) {
        // INFERRED: a use by slot asks the same prompts as a use from a bag.
        use_item_at(state, ItemSlot::Equipment(slot))?;
    }
    Ok(0)
}

/// Record an accepted use of a carried or equipped item.
pub(crate) fn submit_item_use(sim: &mut SimState, slot: ItemSlot) {
    match slot {
        ItemSlot::Bag(bag, index) => submit_container_use(sim, bag, index),
        ItemSlot::Equipment(index) => submit_equipped_use(sim, index),
    }
}

fn submit_equipped_use(sim: &mut SimState, slot: i32) {
    let Some(item_id) = sim
        .player
        .equipped_items
        .get(&slot)
        .map(|item| item.item_id)
    else {
        return;
    };
    if sim.container_actions.usable_items.contains(&item_id) {
        sim.container_actions
            .equipped_use_requests
            .push(EquippedUseRequest { slot, item_id });
    }
}

/// Record an accepted use of the item at a container slot.
fn submit_container_use(sim: &mut SimState, bag: i32, slot: i32) {
    try_submit_container_use(sim, bag, slot);
}

pub(crate) fn try_submit_container_use(sim: &mut SimState, bag: i32, slot: i32) -> bool {
    let Some((item_id, count)) = sim.inventory().get_bag_item(bag, slot) else {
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
    if is_selected_for_mail(&*borrow_state(state)?, ItemSlot::Bag(bag, slot)) {
        return Ok(0);
    }
    super::c_challenge_mode::lift_cursor_keystone(state)?;
    #[cfg(feature = "retail-12-1-5")]
    if super::scenario_observations::mount_equipment::locked_at_source(
        &*borrow_state(state)?,
        (bag, slot),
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
    if super::merchant_repair::repair_bag_click(state, (bag, slot))? {
        return Ok(0);
    }
    transfer_bag_slot(state, bag, slot)?;
    Ok(0)
}

fn transfer_bag_slot(state: &mut LuaState, bag: i32, slot: i32) -> LuaResult<()> {
    if checkout_held_offer(state, Destination::BagSlot(bag, slot))? {
        return Ok(());
    }
    let refused = refuses_held_item(&*borrow_state(state)?, bag);
    if refused || try_merge_bag_stack(state, bag, slot)? {
        return Ok(());
    }
    let (dropping, displaced) = swap_bag_slot_and_cursor(&mut *borrow_state_mut(state)?, bag, slot);
    if let Some(item) = displaced {
        place_displaced_item(state, item, CursorItemOrigin::Bag { bag, slot })?;
    } else if dropping {
        cursor_model::clear(state)?;
    } else {
        return Ok(());
    }
    // INFERRED: notify observers after inventory and cursor settle.
    classic_bag_slots::publish_slot_change(state, bag, slot)
}

/// INFERRED: a displaced item belongs in the bag slot that the dropped item left.
/// Without that free slot it keeps the slot that it was displaced from.
fn place_displaced_item(
    state: &mut LuaState,
    item: BagItem,
    displaced_from: CursorItemOrigin,
) -> LuaResult<()> {
    let origin = {
        let mut sim = borrow_state_mut(state)?;
        let origin = freed_bag_slot(&sim, &item).unwrap_or(displaced_from);
        item_upgrade_eligibility::set_cursor_origin(&mut sim, origin);
        origin
    };
    cursor_model::place_owned_item(state, item, origin)
}

fn freed_bag_slot(sim: &SimState, item: &BagItem) -> Option<CursorItemOrigin> {
    let (origin, _) = super::cursor_return::extracted_item(sim)?;
    let CursorItemOrigin::Bag { bag, slot } = origin else {
        return None;
    };
    let free = !sim.bag_items.contains_key(&(bag, slot));
    (free && classic_bag_slots::accepts_item(sim, bag, item.item_id)).then_some(origin)
}

fn refuses_held_item(sim: &SimState, bag: i32) -> bool {
    read_cursor_bag_item(sim)
        .is_some_and(|held| !classic_bag_slots::accepts_item(sim, bag, held.item_id))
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
        classic_bag_slots::publish_slot_change(state, bag, slot)?;
    }
    Ok(true)
}

fn merge_bag_stack(sim: &mut SimState, slot: (i32, i32)) -> Option<(i32, bool)> {
    let held = read_cursor_bag_item(sim)?;
    let room = matching_stack_room(sim, &held, sim.bag_items.get(&slot)?)?;
    let dest = sim.bag_items.get_mut(&slot)?;
    let moved = held.stack_count.min(room);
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
pub(crate) fn matching_stack_room(
    sim: &SimState,
    incoming: &BagItem,
    dest: &BagItem,
) -> Option<i32> {
    let limit = sim.item_info(incoming.item_id)?.stackable as i32;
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

pub(super) fn swap_bag_slot_and_cursor(
    sim: &mut SimState,
    bag: i32,
    slot: i32,
) -> (bool, Option<BagItem>) {
    let held = read_cursor_bag_item(sim);
    let dropping = held.is_some();
    item_upgrade_eligibility::swap_with_cursor(sim, ItemSlot::Bag(bag, slot));
    let displaced = match held {
        Some(item) => sim.inventory_mut().insert_new_bag_item((bag, slot), item),
        None => sim.inventory_mut().remove_bag_item((bag, slot)),
    };
    (dropping, displaced)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) fn bag_item_on_cursor_at(sim: &SimState, bag: i32, slot: i32) -> Option<BagItem> {
    let CursorInfo::Item { origin, .. } = sim.cursor_item.as_ref()? else {
        return None;
    };
    if *origin != (CursorItemOrigin::Bag { bag, slot }) {
        return None;
    }
    read_cursor_bag_item(sim)
}

/// The held item that a drop may store. A merchant offer still belongs to the
/// merchant, and a staged item or a removed keystone is still in its slot, so a drop
/// would double them.
pub(crate) fn read_cursor_bag_item(sim: &SimState) -> Option<BagItem> {
    if sim.item_equip.staged.is_some() {
        return None;
    }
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
    // While an attach announces itself, the letter already owns the item in its slot.
    match *origin {
        CursorItemOrigin::Merchant { .. } => return None,
        CursorItemOrigin::Bag { bag, slot }
            if is_selected_for_mail(sim, ItemSlot::Bag(bag, slot))
                || sim.keystone.cursor_location == Some(KeystoneLocation::Bag(bag, slot)) =>
        {
            return None;
        }
        _ => {}
    }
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
    if super::merchant_repair::repair_equipped_click(state, slot)? {
        return Ok(0);
    }
    if checkout_held_offer(state, Destination::Equipment(slot))?
        || container_inventory_pickup(state, slot)?
    {
        return Ok(0);
    }
    let next = swap_equipped_item_from_cursor(&mut *borrow_state_mut(state)?, slot, true);
    publish_equipment_swap(state, slot, next)?;
    Ok(0)
}

/// Return the cursor item to the equipment slot it was picked up from.
pub(crate) fn restore_cursor_to_equipment_slot(state: &mut LuaState, slot: i32) -> LuaResult<bool> {
    let next = swap_equipped_item_from_cursor(&mut *borrow_state_mut(state)?, slot, false);
    let restored = next.is_some();
    publish_equipment_swap(state, slot, next)?;
    Ok(restored)
}

/// Bag slots, and bank items and keys of the classic clients, are inventory slots too.
fn container_inventory_pickup(state: &mut LuaState, inventory_slot: i32) -> LuaResult<bool> {
    let mirrored =
        classic_bag_layout::layout().and_then(|layout| layout.mirrored_location(inventory_slot));
    if let Some((bag, slot)) = mirrored {
        transfer_bag_slot(state, bag, slot)?;
        return Ok(true);
    }
    let holds_bag = classic_bag_slots::bag_of_slot(&*borrow_state(state)?, inventory_slot);
    if holds_bag.is_some() {
        classic_bag_slots::pickup_bag_slot(state, inventory_slot)?;
    }
    Ok(holds_bag.is_some())
}

pub(crate) fn equip_cursor_item(state: &mut LuaState) -> LuaResult<u32> {
    let Some(slot) = read_slot_argument(state, 1) else {
        return Ok(0);
    };
    if read_cursor_bag_item(&*borrow_state(state)?).is_none() {
        return Ok(0);
    }
    let bag_slot = classic_bag_slots::bag_of_slot(&*borrow_state(state)?, slot);
    if bag_slot.is_some() {
        classic_bag_slots::put_in_bag_slot(state, slot)?;
        return Ok(0);
    }
    let next = swap_equipped_item_from_cursor(&mut *borrow_state_mut(state)?, slot, false);
    publish_equipment_swap(state, slot, next)?;
    Ok(0)
}

pub(crate) fn auto_equip_cursor_item(state: &mut LuaState) -> LuaResult<u32> {
    let Some(slot) = crate::c_api::item_spell::cursor_slot_compatibility::auto_equip_slot(state)?
    else {
        return Ok(0);
    };
    let next = swap_equipped_item_from_cursor(&mut *borrow_state_mut(state)?, slot, false);
    publish_equipment_swap(state, slot, next)?;
    Ok(0)
}

/// Outer None means no equipment write; inner None means an empty resulting cursor.
pub(super) fn swap_equipped_item_from_cursor(
    sim: &mut SimState,
    slot: i32,
    allow_pickup: bool,
) -> Option<Option<BagItem>> {
    let held = read_cursor_bag_item(sim);
    if held.is_none() && !(allow_pickup && sim.player.equipped_items.contains_key(&slot)) {
        return None;
    }
    // An equipment slot holds one item, so it cannot take a stack without a loss.
    if held.as_ref().is_some_and(|held| held.stack_count > 1) {
        return None;
    }
    item_upgrade_eligibility::swap_with_cursor(sim, ItemSlot::Equipment(slot));
    let durability = sim.equipped_item_durability.remove(&slot);
    let displaced = sim.player.equipped_items.remove(&slot);
    if let Some(item) = held {
        equip_payload(sim, slot, item);
    }
    Some(displaced.map(|item| equipped_cursor_payload(item, durability)))
}

fn equip_payload(sim: &mut SimState, slot: i32, item: BagItem) {
    if let Some(durability) = item.durability {
        sim.equipped_item_durability.insert(slot, durability);
    }
    let equipped = crate::c_api::item_spell::equipped_from_bag_item(&item);
    sim.player.equipped_items.insert(slot, equipped);
}

fn publish_equipment_swap(
    state: &mut LuaState,
    slot: i32,
    next: Option<Option<BagItem>>,
) -> LuaResult<()> {
    let Some(displaced) = next else { return Ok(()) };
    if let Some(item) = displaced {
        place_displaced_item(state, item, CursorItemOrigin::Equipped { slot })?;
    } else {
        cursor_model::clear(state)?;
    }
    publish_inventory_alerts(state)
}

/// INFERRED (R88h247): refresh the Retail alert after the inventory and cursor agree.
pub(super) fn publish_inventory_alerts(state: &mut LuaState) -> LuaResult<()> {
    if crate::client_profile::ACTIVE.uses_retail_model() {
        use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
        dispatch_event_now(state, "UPDATE_INVENTORY_ALERTS", &[])?;
    }
    Ok(())
}

pub(crate) fn equipped_cursor_payload(
    item: EquippedItem,
    durability: Option<(u32, u32)>,
) -> BagItem {
    BagItem {
        item_id: item.item_id,
        stack_count: 1,
        hyperlink: item.hyperlink,
        durability,
        applied_transmog: item.applied_transmog,
        owned_identity: item.owned_identity,
    }
}
