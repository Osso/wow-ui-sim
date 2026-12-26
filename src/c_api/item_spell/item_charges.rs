//! The charges of owned items. See `docs/specs/item-use.md`.

use super::item_effects::selected_use_effect;
use super::item_equip::{find_identity_slot, forget_stack};
use crate::c_api::cursor_hold::take_from_slot;
use crate::c_api::item_location::ItemSlot;
use crate::item_use_data::item_use;
use crate::lua_api::game_data::CastItem;
use crate::lua_api::state::SimState;

/// `ItemEffect.Charges` of the use effect: the last charge of a negative count destroys the item,
/// and an item with a positive count stays. 0 is an item without charges.
pub(crate) fn full_charges(item_id: u32) -> i32 {
    selected_use_effect(item_id).map_or(0, |&(_, effect, ..)| item_use(effect).charges)
}

/// The charges that the item still has. Only the top piece of a stack has used charges.
pub(crate) fn charges_left(sim: &SimState, item_id: u32, identity: Option<u64>) -> u32 {
    let used = sim.item_equip.used_charges(identity);
    full_charges(item_id).unsigned_abs().saturating_sub(used)
}

/// Use one charge of the item of a finished cast. The last charge of a negative count takes one item
/// from its stack. Returns the place that changed.
///
/// UNKNOWN: the events of a charge that the item survives. The simulator reports the bag, and nothing
/// for a worn item.
pub(crate) fn spend_item_charge(sim: &mut SimState, item: &CastItem) -> Option<ItemSlot> {
    let identity = item.identity?;
    let slot = find_identity_slot(sim, identity)?;
    let left = charges_left(sim, item.item_id, item.identity);
    if left == 0 {
        return None;
    }
    if left == 1 && full_charges(item.item_id) < 0 {
        sim.item_equip.refill_charges(identity);
        let taken = take_from_slot(sim, slot, 1)?;
        forget_stack(sim, taken.owned_identity);
        return Some(slot);
    }
    sim.item_equip.use_charge(identity);
    matches!(slot, ItemSlot::Bag(..)).then_some(slot)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::c_api::item_spell::item_equip::merge_records;
    use crate::lua_api::state::BagItem;

    /// Ice Deflector has five charges on each client. The stack is a record of the test: the items
    /// with charges that stack are different on each client.
    const ITEM: CastItem = CastItem {
        item_id: 4386,
        identity: Some(7),
    };
    const SLOT: ItemSlot = ItemSlot::Bag(0, 1);

    fn sim_with_stack(stack_count: i32) -> SimState {
        let mut sim = SimState::default();
        sim.bag_items.clear();
        let stack = BagItem {
            owned_identity: ITEM.identity,
            item_id: ITEM.item_id,
            stack_count,
            hyperlink: None,
            durability: None,
            applied_transmog: None,
        };
        sim.bag_items.insert((0, 1), stack);
        sim
    }

    fn left(sim: &SimState) -> u32 {
        charges_left(sim, ITEM.item_id, ITEM.identity)
    }

    #[test]
    fn the_last_charge_takes_one_piece_and_the_next_piece_is_full() {
        let mut sim = sim_with_stack(2);
        for expected in [4, 3, 2, 1, 5] {
            assert_eq!(spend_item_charge(&mut sim, &ITEM), Some(SLOT));
            assert_eq!(left(&sim), expected);
        }
        assert_eq!(sim.bag_items[&(0, 1)].stack_count, 1);
    }

    #[test]
    fn used_charges_keep_stacks_apart_and_a_split_part_is_full() {
        let mut sim = sim_with_stack(2);
        assert!(merge_records(&sim, ITEM.identity) == merge_records(&sim, None));
        spend_item_charge(&mut sim, &ITEM);
        assert!(merge_records(&sim, ITEM.identity) != merge_records(&sim, None));

        let part = take_from_slot(&mut sim, SLOT, 1).unwrap();
        assert_eq!(charges_left(&sim, part.item_id, part.owned_identity), 5);
        assert_eq!(left(&sim), 4);
    }
}
