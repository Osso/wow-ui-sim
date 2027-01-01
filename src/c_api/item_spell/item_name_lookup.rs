//! The item that a name means: `GetItemInfo("Hearthstone")`, `/use Hearthstone`.
//!
//! INFERRED (clean room answer 129): a name searches the items that the player has, then the
//! toys, ignores ASCII case and takes the first match. It does not search all items. The answer
//! gives a name index of runtime item objects, then a toy index, which is not strictly a search of
//! the current possessions. INFERRED also: the order bags, equipment, bank, and only collected toys.

use crate::lua_api::SimState;

pub(crate) fn owned_item_id_by_name(sim: &SimState, name: &str) -> Option<u32> {
    owned_item_ids(sim)
        .into_iter()
        .find(|&id| {
            sim.item_info(id)
                .is_some_and(|item| item.name.eq_ignore_ascii_case(name))
        })
        .or_else(|| collected_toy_id(sim, name))
}

/// The first item that `accepts` with `part` in its name. VERIFIED for `SpellTargetItem` (clean room 541, 8): a
/// part of the name is enough. INFERRED: it ignores ASCII case, and the order of the items.
pub(super) fn owned_item_with_name_part(
    sim: &SimState,
    part: &str,
    accepts: impl Fn(u32) -> bool,
) -> Option<u32> {
    let part = part.to_ascii_lowercase();
    owned_item_ids(sim).into_iter().find(|&id| {
        let named = sim
            .item_info(id)
            .is_some_and(|item| item.name.to_ascii_lowercase().contains(&part));
        named && accepts(id)
    })
}

fn owned_item_ids(sim: &SimState) -> Vec<u32> {
    let mut stored: Vec<_> = sim
        .bag_items
        .iter()
        .map(|(&slot, item)| (slot, item.item_id))
        .collect();
    stored.sort_unstable();
    let (carried, banked): (Vec<_>, Vec<_>) = stored
        .into_iter()
        .partition(|((bag, _), _)| (0..=sim_inventory::LAST_CARRIED_BAG_ID).contains(bag));
    let mut equipped: Vec<_> = sim
        .player
        .equipped_items
        .iter()
        .map(|(&slot, item)| (slot, item.item_id))
        .collect();
    equipped.sort_unstable();
    let carried = carried.into_iter().map(|(_, id)| id);
    let equipped = equipped.into_iter().map(|(_, id)| id);
    let banked = banked.into_iter().map(|(_, id)| id);
    carried.chain(equipped).chain(banked).collect()
}

fn collected_toy_id(sim: &SimState, name: &str) -> Option<u32> {
    sim.world
        .toys
        .iter()
        .find(|toy| toy.is_collected && toy.name.eq_ignore_ascii_case(name))
        .map(|toy| toy.item_id)
}
