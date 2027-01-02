use crate::lua_api::methods::borrow_state_mut;
use crate::lua_api::state::SimState;
use crate::lua_api::state::classic_bag_layout::BANK_BAG_CONTAINER;
use crate::lua_api::state::classic_bag_layout::BANK_CONTAINER;
use crate::lua_api::state::classic_bag_layout::FIRST_BANK_BAG;
use crate::lua_api::state::classic_bag_layout::layout;
use rilua::LuaResult;
use rilua::vm::state::LuaState;
pub(crate) use sim_base::c_api::classic_bag_slots::bag_count;
pub(crate) use sim_base::c_api::classic_bag_slots::bag_of_slot;
pub(crate) use sim_base::c_api::classic_bag_slots::bag_slot_count;
pub(crate) use sim_base::c_api::classic_bag_slots::mirrored_item;
pub(crate) use sim_base::c_api::classic_bag_slots::publish_slot_change;
pub(crate) use sim_base::c_api::classic_bag_slots::slot_bag_item;
pub(crate) use sim_base::c_api::classic_bag_slots::take_bag;
use sim_inventory::BagItem;

/// Container -4 reads the bags of the bank bag slots.
pub(crate) fn bank_bag_item(sim: &SimState, container: i32, slot: i32) -> Option<BagItem> {
    let layout = layout()?;
    let in_range = (1..=layout.bank_bag_slots).contains(&slot);
    (container == BANK_BAG_CONTAINER && in_range)
        .then(|| slot_bag_item(sim, FIRST_BANK_BAG + slot - 1))?
}

pub fn is_unbought(sim: &SimState, bag: i32) -> bool {
    layout()
        .and_then(|layout| layout.bank_bag_index(bag))
        .is_some_and(|index| index > sim.bank_purchased_slots)
}

/// Slots on the other side of the bank from a container, in order of use.
fn containers_across_the_bank(bag: i32) -> Option<Vec<i32>> {
    let layout = layout()?;
    let carried = sim_inventory::CARRIED_BAG_IDS;
    let bank_bags = FIRST_BANK_BAG..FIRST_BANK_BAG + layout.bank_bag_slots;
    if carried.contains(&bag) {
        return Some(std::iter::once(BANK_CONTAINER).chain(bank_bags).collect());
    }
    let in_bank = bag == BANK_CONTAINER || layout.bank_bag_index(bag).is_some();
    in_bank.then(|| carried.collect())
}

fn move_across_the_bank(sim: &mut SimState, source: (i32, i32)) -> Option<(i32, i32)> {
    if !sim.bank_frame_open || !sim.bag_items.contains_key(&source) {
        return None;
    }
    let target = containers_across_the_bank(source.0)?
        .into_iter()
        .flat_map(|bag| (1..=sim.inventory().bag_num_slots(bag)).map(move |slot| (bag, slot)))
        .find(|target| !sim.bag_items.contains_key(target))?;
    let item = sim.inventory_mut().remove_bag_item(source)?;
    sim.inventory_mut().insert_new_bag_item(target, item);
    Some(target)
}

/// Right click at an open bank: the item moves to the other side of the bank.
pub fn transfer_at_bank(state: &mut LuaState, bag: i32, slot: i32) -> LuaResult<bool> {
    let target = move_across_the_bank(&mut *borrow_state_mut(state)?, (bag, slot));
    let Some((target_bag, target_slot)) = target else {
        return Ok(false);
    };
    publish_slot_change(state, bag, slot)?;
    publish_slot_change(state, target_bag, target_slot)?;
    Ok(true)
}
