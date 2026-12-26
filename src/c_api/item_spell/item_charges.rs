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

/// Whether the item goes with its last charge.
pub(crate) fn last_charge_destroys(item_id: u32) -> bool {
    full_charges(item_id) < 0
}

/// The charges that the item still has. All pieces of a stack share one value (VERIFIED, clean room
/// answer 309, E).
pub(crate) fn charges_left(sim: &SimState, item_id: u32, identity: Option<u64>) -> u32 {
    let used = sim.item_equip.used_charges(identity);
    full_charges(item_id).unsigned_abs().saturating_sub(used)
}

/// What the use of an item changed. The two changes have different events.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum UsedItem {
    /// The item stays with one charge less.
    Charge,
    /// One piece left the stack in this place.
    Piece(ItemSlot),
}

/// Use one charge of the item of a finished cast. The last charge of a negative count takes one item
/// from its stack. Our choice: the rest of that stack is full again.
pub(crate) fn spend_item_charge(sim: &mut SimState, item: &CastItem) -> Option<UsedItem> {
    let identity = item.identity?;
    let slot = find_identity_slot(sim, identity)?;
    let left = charges_left(sim, item.item_id, item.identity);
    if left == 0 {
        return None;
    }
    if left == 1 && last_charge_destroys(item.item_id) {
        sim.item_equip.refill_charges(identity);
        let taken = take_from_slot(sim, slot, 1)?;
        forget_stack(sim, taken.owned_identity);
        return Some(UsedItem::Piece(slot));
    }
    sim.item_equip.use_charge(identity);
    Some(UsedItem::Charge)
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
    fn the_last_charge_takes_one_piece_and_the_rest_is_full() {
        let mut sim = sim_with_stack(2);
        for expected in [4, 3, 2, 1] {
            assert_eq!(spend_item_charge(&mut sim, &ITEM), Some(UsedItem::Charge));
            assert_eq!(left(&sim), expected);
        }
        assert_eq!(
            spend_item_charge(&mut sim, &ITEM),
            Some(UsedItem::Piece(SLOT))
        );
        assert_eq!(left(&sim), 5);
        assert_eq!(sim.bag_items[&(0, 1)].stack_count, 1);
    }

    #[test]
    fn a_split_part_has_the_charges_of_its_stack_and_joins_only_an_equal_one() {
        let mut sim = sim_with_stack(2);
        assert!(merge_records(&sim, ITEM.identity) == merge_records(&sim, None));
        spend_item_charge(&mut sim, &ITEM);
        assert!(merge_records(&sim, ITEM.identity) != merge_records(&sim, None));

        let part = take_from_slot(&mut sim, SLOT, 1).unwrap();
        assert_ne!(part.owned_identity, ITEM.identity);
        assert_eq!(charges_left(&sim, part.item_id, part.owned_identity), 4);
        assert!(merge_records(&sim, ITEM.identity) == merge_records(&sim, part.owned_identity));

        spend_item_charge(&mut sim, &ITEM);
        assert_eq!(left(&sim), 3);
        assert_eq!(charges_left(&sim, part.item_id, part.owned_identity), 4);
    }
}
