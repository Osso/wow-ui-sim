//! Inventory slots that hold a bag (carried bags of all clients, bank bags of the
//! classic ones) or show a container slot (classic bank items and keyring). The
//! contents stay in `SimState::bag_items` and `SimState::bag_info`.

use crate::c_api::cursor_hold;
use crate::c_api::item_location::ItemSlot;
use crate::lua_api::globals::real::merchant_purchases::{Destination, checkout_held_offer};
use crate::lua_api::methods::borrow_state;
use rilua::LuaResult;
use rilua::vm::state::LuaState;
pub(crate) use sim_base::c_api::classic_bag_slots::bag_of_slot;
pub(crate) use sim_base::c_api::classic_bag_slots::is_bag;
pub(crate) use sim_base::c_api::classic_bag_slots::is_empty_bag;
use sim_items::c_api::classic_bag_slots::is_unbought;
pub(crate) use sim_items::c_api::classic_bag_slots::transfer_at_bank;

/// `PutItemInBag(invSlot)`: a held bag goes into the slot, another held item into
/// the bag of that slot. A merchant offer is bought into that bag. Returns whether the
/// cursor held an item or an offer.
pub(crate) fn put_in_bag_slot(state: &mut LuaState, inventory_slot: i32) -> LuaResult<bool> {
    let bag = bag_of_slot(&*borrow_state(state)?, inventory_slot);
    if let Some(bag) = bag
        && checkout_held_offer(state, Destination::Bag(bag))?
    {
        return Ok(true);
    }
    let (held, unbought) = {
        let sim = borrow_state(state)?;
        let unbought = bag.is_some_and(|bag| is_unbought(&sim, bag));
        (cursor_hold::held_item(&sim), unbought)
    };
    let (Some(held), Some(bag)) = (held, bag) else {
        return Ok(false);
    };
    if unbought {
        return Ok(true);
    }
    let slot = ItemSlot::Equipment(inventory_slot);
    let is_own_slot = cursor_hold::held_slot(&*borrow_state(state)?) == Some(slot);
    if is_own_slot || is_bag(held.item_id) {
        cursor_hold::drop_on(state, slot)?;
    } else {
        cursor_hold::drop_in_bag(state, bag)?;
    }
    Ok(true)
}

/// Pick a bag up from its slot, or drop the held item there. INFERRED: a bag with contents
/// stays in its slot.
pub(crate) fn pickup_bag_slot(state: &mut LuaState, inventory_slot: i32) -> LuaResult<()> {
    if put_in_bag_slot(state, inventory_slot)? {
        return Ok(());
    }
    let is_empty = {
        let sim = borrow_state(state)?;
        bag_of_slot(&sim, inventory_slot).is_some_and(|bag| is_empty_bag(&sim, bag))
    };
    if is_empty {
        cursor_hold::pick_up(state, ItemSlot::Equipment(inventory_slot), None)?;
    }
    Ok(())
}
