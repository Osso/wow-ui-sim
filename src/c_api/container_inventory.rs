//! Shared bag/cursor/equipment transfers for C_Container and legacy globals.
//!
//! Bag payloads retain links and durability. Equipment enchants and gems are outside this transfer model.

use crate::c_api::classic_bag_slots;
use crate::c_api::cursor_hold;
use crate::c_api::item_location::ItemSlot;
use crate::c_api::item_spell::item_equip::is_selected_for_mail;
use crate::c_api::item_spell::item_use_confirm::use_item_at;
use crate::lua_api::globals::combat_verbs::read_unit_argument;
use crate::lua_api::globals::combat_verbs::targeting_cursor;
use crate::lua_api::globals::real::merchant_purchases::{Destination, checkout_held_offer};
use crate::lua_api::globals::real::protected_globals::refused_inside;
use crate::lua_api::methods::borrow_state;
use crate::lua_api::state::classic_bag_layout;
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::LuaResult;
use rilua::vm::state::LuaState;
use sim_base::c_api::ammo_slot::{self, is_ammo_slot};
use sim_items::c_api::container_inventory::WORN_SLOTS;
use sim_items::c_api::container_inventory::end_spell_targeting;
use sim_items::c_api::container_inventory::read_slot_argument;
use sim_items::c_api::container_inventory::read_use_argument;
pub(crate) use sim_items::c_api::container_inventory::split_container_item;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
use sim_items::c_api::container_inventory::try_bank_or_letter_use;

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

/// `UseInventoryItem(slot, target)`.
pub(crate) fn use_inventory_item(state: &mut LuaState) -> LuaResult<u32> {
    if let Some(slot) = read_use_argument(state, 1).filter(|slot| !is_ammo_slot(*slot)) {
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

pub(crate) fn pickup_inventory_item(state: &mut LuaState) -> LuaResult<u32> {
    let Some(slot) = read_slot_argument(state, 1) else {
        return Ok(0);
    };
    if is_ammo_slot(slot) {
        ammo_slot::click(state)?;
        return Ok(0);
    }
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
    if is_ammo_slot(slot) {
        let ammo = ammo_slot::cursor_ammo(&*borrow_state(state)?);
        return match ammo {
            Some(_) => ammo_slot::select_from_cursor(state).map(|()| 0),
            None => auto_equip_cursor_item(state),
        };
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
