//! Shared bag/cursor/equipment transfers for C_Container and legacy globals.
//!
//! Bag payloads retain links and durability. Equipment enchants and gems are outside this transfer model.

use crate::c_api::classic_bag_slots;
use crate::c_api::cursor_hold;
use crate::c_api::item_location::{ItemSlot, location_number};
use crate::c_api::item_spell::item_equip::{is_selected_for_mail, merge_records};
use crate::c_api::item_spell::item_use_confirm::use_item_at;
use crate::lua_api::globals::combat_verbs::read_unit_argument;
use crate::lua_api::globals::combat_verbs::targeting_cursor;
use crate::lua_api::globals::real::merchant_purchases::{Destination, checkout_held_offer};
use crate::lua_api::globals::real::protected_globals::refused_inside;
use crate::lua_api::methods::borrow_state;
use crate::lua_api::state::classic_bag_layout;
use crate::lua_api::state::{EquippedItem, SimState};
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
    // VERIFIED (clean room 172): the amount is 1 to the full count, which is a normal pickup.
    let accepted = {
        let sim = borrow_state(state)?;
        sim.cursor_item.is_none()
            && sim
                .bag_items
                .get(&(bag, slot))
                .is_some_and(|item| (1..=item.stack_count).contains(&amount))
    };
    if accepted {
        cursor_hold::pick_up(state, ItemSlot::Bag(bag, slot), Some(amount))?;
    }
    Ok(0)
}

/// `/use 13` and `/use 0 3` give their numbers as text: Wrath `FrameXML/ChatFrame.lua:987-1007`,
/// other clients `Blizzard_ChatFrameBase/Shared/ChatFrameUtil.lua`.
fn read_use_argument(state: &LuaState, index: i32) -> Option<i32> {
    let number = location_number(state, stack_val(state, index))?;
    let in_range = number >= f64::from(i32::MIN) && number <= f64::from(i32::MAX);
    (in_range && number.fract() == 0.0).then_some(number as i32)
}

// A merchant or bank transfers the item and an equippable item is equipped; else its use spell is cast.
pub(crate) fn use_container_item(state: &mut LuaState) -> LuaResult<u32> {
    let (Some(bag), Some(slot)) = (read_use_argument(state, 1), read_use_argument(state, 2)) else {
        return Ok(0);
    };
    // VERIFIED (answer 260, Retail and Mists): an item on the cursor cannot be used; it stays held.
    // INFERRED: an item in the outgoing letter cannot be used, sold or banked.
    let reserved = {
        let sim = borrow_state(state)?;
        let slot = ItemSlot::Bag(bag, slot);
        is_selected_for_mail(&sim, slot) || cursor_hold::locks(&sim, slot)
    };
    if reserved {
        return Ok(0);
    }
    if give_to_waiting_spell(state, ItemSlot::Bag(bag, slot))?
        || classic_bag_slots::transfer_at_bank(state, bag, slot)?
    {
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
    end_spell_targeting(state)?;
    if crate::c_api::item_spell::item_equip::equip_used_bag_item(state, (bag, slot))? {
        return Ok(0);
    }
    let unit = read_unit_argument(state, 3);
    use_item_at(state, ItemSlot::Bag(bag, slot), unit.as_deref())?;
    Ok(0)
}

/// A spell that waits for an item takes the item of a use, and a worn item also from its pickup (VERIFIED for
/// the pickup, clean room 539). INFERRED: the use of an item asks the spell before all else.
fn give_to_waiting_spell(state: &mut LuaState, slot: ItemSlot) -> LuaResult<bool> {
    let item_id = slot.item_id(&*borrow_state(state)?);
    targeting_cursor::take_item(state, item_id)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn try_bank_or_letter_use(state: &mut LuaState, slot: (i32, i32)) -> LuaResult<bool> {
    let bank = read_integer_argument(state, 4);
    if super::forever_startup::bank_access::use_container_slot(state, slot, bank)? {
        return Ok(true);
    }
    crate::lua_api::globals::real::interaction_dialogs::open_copied_letter(state, slot)
}

/// `UseInventoryItem(slot, target)`.
pub(crate) fn use_inventory_item(state: &mut LuaState) -> LuaResult<u32> {
    if let Some(slot) = read_use_argument(state, 1) {
        // VERIFIED (answer 260, Retail and Mists): the cursor gives its payload back first, also
        // an item from a bag. The use then reads the lock of the slot.
        let holds_something = borrow_state(state)?.cursor_item.is_some();
        if holds_something {
            crate::lua_api::globals::inventory_verbs::cancel_cursor_payload(state)?;
        }
        if give_to_waiting_spell(state, ItemSlot::Equipment(slot))? {
            return Ok(0);
        }
        end_spell_targeting(state)?;
        // INFERRED: a use by slot asks the same prompts as a use from a bag.
        let unit = read_unit_argument(state, 2);
        use_item_at(state, ItemSlot::Equipment(slot), unit.as_deref())?;
    }
    Ok(0)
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
    pick_up_or_drop(state, ItemSlot::Bag(bag, slot))
}

fn pick_up_or_drop(state: &mut LuaState, slot: ItemSlot) -> LuaResult<()> {
    let holds_item = cursor_hold::held_item(&*borrow_state(state)?).is_some();
    if holds_item {
        cursor_hold::drop_on(state, slot)
    } else {
        if matches!(slot, ItemSlot::Bag(..)) {
            end_spell_targeting(state)?;
        } else if give_to_waiting_spell(state, slot)? {
            return Ok(());
        }
        cursor_hold::pick_up(state, slot, None)
    }
}

/// VERIFIED on Retail, PTR, Forever and Mists (clean room 539): the pickup of a bag item first cancels the
/// spell that waits for its target, also if the item is locked. The stock bag gives the item to a spell that
/// waits for one with `UseContainerItem`. The use of an item also cancels a spell that takes no item (VERIFIED,
/// clean room 657: a worn item on Retail and Forever, a bag item on Retail). INFERRED: the use then goes on.
fn end_spell_targeting(state: &mut LuaState) -> LuaResult<()> {
    if targeting_cursor::waiting_spell(state)?.is_some() {
        targeting_cursor::cancel(state)?;
    }
    Ok(())
}

/// INFERRED: available space for matching fungible payloads within the catalog limit.
pub(crate) fn matching_stack_room(
    sim: &SimState,
    incoming: &BagItem,
    dest: &BagItem,
) -> Option<i32> {
    let limit = sim.item_info(incoming.item_id)?.stackable as i32;
    if limit <= 1 || !stack_payloads_match(sim, incoming, dest) {
        return None;
    }
    Some(limit.saturating_sub(dest.stack_count).max(0))
}

/// An identity alone keeps no stacks apart (INFERRED: each native item has a GUID and stacks
/// merge). The records of the identity do.
fn stack_payloads_match(sim: &SimState, a: &BagItem, b: &BagItem) -> bool {
    a.item_id == b.item_id
        && merge_records(sim, a.owned_identity) == merge_records(sim, b.owned_identity)
        && a.hyperlink == b.hyperlink
        && a.durability == b.durability
        && a.applied_transmog == b.applied_transmog
}

/// The slots that the combat lockdown closes for add-on code (VERIFIED, clean room 554).
const WORN_SLOTS: std::ops::RangeInclusive<i32> = 0..=18;

pub(crate) fn pickup_inventory_item(state: &mut LuaState) -> LuaResult<u32> {
    let Some(slot) = read_slot_argument(state, 1) else {
        return Ok(0);
    };
    if WORN_SLOTS.contains(&slot) && refused_inside(state, "PickupInventoryItem")? {
        return Ok(0);
    }
    if super::merchant_repair::repair_equipped_click(state, slot)? {
        return Ok(0);
    }
    if checkout_held_offer(state, Destination::Equipment(slot))?
        || container_inventory_pickup(state, slot)?
    {
        return Ok(0);
    }
    pick_up_or_drop(state, ItemSlot::Equipment(slot))?;
    Ok(0)
}

/// Bag slots, and bank items and keys of the classic clients, are inventory slots too.
fn container_inventory_pickup(state: &mut LuaState, inventory_slot: i32) -> LuaResult<bool> {
    let mirrored =
        classic_bag_layout::layout().and_then(|layout| layout.mirrored_location(inventory_slot));
    if let Some((bag, slot)) = mirrored {
        transfer_bag_slot(state, bag, slot)?;
        return Ok(true);
    }
    let bag = classic_bag_slots::bag_of_slot(&*borrow_state(state)?, inventory_slot);
    if bag.is_some() {
        classic_bag_slots::pickup_bag_slot(state, inventory_slot)?;
    }
    Ok(bag.is_some())
}

pub(crate) fn equip_cursor_item(state: &mut LuaState) -> LuaResult<u32> {
    let Some(slot) = read_slot_argument(state, 1) else {
        return Ok(0);
    };
    if refused_inside(state, "EquipCursorItem")?
        || cursor_hold::held_item(&*borrow_state(state)?).is_none()
    {
        return Ok(0);
    }
    let bag_slot = classic_bag_slots::bag_of_slot(&*borrow_state(state)?, slot);
    if bag_slot.is_some() {
        classic_bag_slots::put_in_bag_slot(state, slot)?;
        return Ok(0);
    }
    cursor_hold::drop_on(state, ItemSlot::Equipment(slot))?;
    Ok(0)
}

pub(crate) fn auto_equip_cursor_item(state: &mut LuaState) -> LuaResult<u32> {
    let Some(slot) = crate::c_api::item_spell::cursor_slot_compatibility::auto_equip_slot(state)?
    else {
        return Ok(0);
    };
    cursor_hold::drop_on(state, ItemSlot::Equipment(slot))?;
    Ok(0)
}

pub(crate) fn equip_payload(sim: &mut SimState, slot: i32, item: BagItem) {
    if let Some(durability) = item.durability {
        sim.equipped_item_durability.insert(slot, durability);
    }
    let equipped = crate::c_api::item_spell::equipped_from_bag_item(&item);
    sim.player.equipped_items.insert(slot, equipped);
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
