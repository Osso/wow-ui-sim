//! Where a received item goes: the stacks with room, then the free slots, backpack first. This
//! order is a choice of the simulator, not a client fact: the server decides it (clean room
//! answer 287, part 5).
//! No stack exceeds the limit of the item, and no other item loses its slot.

use super::container_inventory::matching_stack_room;
use crate::lua_api::SimState;
use sim_inventory::BagItem;
use std::ops::RangeInclusive;

type BagSlot = (i32, i32);

/// The slots that take a received item, with the count for each.
pub(crate) struct Placement {
    item: BagItem,
    parts: Vec<(BagSlot, i32)>,
}

/// The slots of `bags` for `count` of a new item, or `None` without room for all of them.
/// Only a general bag gives a free slot.
pub(crate) fn plan_placement(
    sim: &SimState,
    bags: RangeInclusive<i32>,
    item_id: u32,
    count: i32,
) -> Option<Placement> {
    let free_slots = sim
        .inventory()
        .free_general_bag_slots()
        .filter(|(bag, _)| bags.contains(bag));
    place_in(sim, &bags, free_slots, item_id, count)
}

/// The slots of the one bag that the player chose. Each free slot counts, as for a moved item
/// (`cursor_hold::drop_in_bag`): the simulator has no bag family of an item.
pub(crate) fn plan_placement_in_bag(
    sim: &SimState,
    bag: i32,
    item_id: u32,
    count: i32,
) -> Option<Placement> {
    let free_slots = (1..=sim.inventory().bag_num_slots(bag))
        .map(|slot| (bag, slot))
        .filter(|slot| !sim.bag_items.contains_key(slot));
    place_in(sim, &(bag..=bag), free_slots, item_id, count)
}

/// Fills the stacks of `bags`, then `free_slots`. An item without a record does not stack.
fn place_in(
    sim: &SimState,
    bags: &RangeInclusive<i32>,
    free_slots: impl Iterator<Item = BagSlot>,
    item_id: u32,
    count: i32,
) -> Option<Placement> {
    let item = BagItem {
        item_id,
        stack_count: count,
        hyperlink: None,
        durability: None,
        applied_transmog: None,
        owned_identity: None,
    };
    let limit = sim
        .item_info(item_id)
        .map_or(1, |info| info.stackable as i32);
    let mut left = count;
    let mut parts = Vec::new();
    for (slot, room) in stacks_with_room(sim, bags, &item)
        .into_iter()
        .chain(free_slots.map(|slot| (slot, limit.max(1))))
    {
        if left <= 0 {
            break;
        }
        let part = room.min(left);
        parts.push((slot, part));
        left -= part;
    }
    (left <= 0).then_some(Placement { item, parts })
}

fn stacks_with_room(
    sim: &SimState,
    bags: &RangeInclusive<i32>,
    item: &BagItem,
) -> Vec<(BagSlot, i32)> {
    let mut stacks: Vec<_> = sim
        .bag_items
        .iter()
        .filter(|((bag, _), _)| bags.contains(bag))
        .filter_map(|(&slot, stack)| Some((slot, matching_stack_room(sim, item, stack)?)))
        .filter(|&(_, room)| room > 0)
        .collect();
    stacks.sort_unstable();
    stacks
}

impl Placement {
    /// Puts the item into its slots, which are new then, and returns them.
    pub(crate) fn store(self, sim: &mut SimState) -> Vec<BagSlot> {
        let mut slots = Vec::new();
        for (slot, count) in self.parts {
            if let Some(stack) = sim.bag_items.get_mut(&slot) {
                stack.stack_count += count;
                sim.new_bag_items.insert(slot);
            } else {
                let mut stack = self.item.clone();
                stack.stack_count = count;
                sim.inventory_mut().insert_new_bag_item(slot, stack);
            }
            slots.push(slot);
        }
        slots
    }
}
