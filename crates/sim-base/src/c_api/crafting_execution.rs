use sim_inventory::BagItem;
use std::collections::BTreeSet;

/// Takes the items from the stacks that the caller admits.
pub fn consume_item_stacks<'a>(
    stacks: impl Iterator<Item = (&'a (i32, i32), &'a mut BagItem)>,
    item_id: u32,
    mut needed: i32,
    affected_bags: &mut BTreeSet<i32>,
) {
    for ((bag_id, _), slot) in stacks {
        if slot.item_id != item_id || needed == 0 {
            continue;
        }
        let taken = needed.min(slot.stack_count);
        slot.stack_count -= taken;
        needed -= taken;
        affected_bags.insert(*bag_id);
    }
}
