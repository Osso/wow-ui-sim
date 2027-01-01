use crate::lua_api::SimState;
pub(crate) use sim_base::c_api::bag_placement::Placement;
use sim_base::c_api::bag_placement::place_in;
pub(crate) use sim_base::c_api::bag_placement::plan_placement;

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
