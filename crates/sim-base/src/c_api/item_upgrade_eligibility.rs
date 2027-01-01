//! Supplied item observations, not an upgrade-policy or currency model.

use std::collections::HashMap;

use crate::c_api::item_location::ItemSlot;
use crate::lua_api::state::SimState;

#[derive(Debug, Clone, Copy)]
pub struct Observation {
    pub item_id: u32,
    pub eligible: bool,
}

#[derive(Debug, Default)]
pub struct ItemUpgradeEligibility {
    pub locations: HashMap<ItemSlot, Observation>,
}

pub fn take_location_observation(sim: &mut SimState, slot: ItemSlot) -> Option<Observation> {
    let item_id = slot.item_id(sim);
    sim.item_upgrade_eligibility
        .locations
        .remove(&slot)
        .filter(|observation| Some(observation.item_id) == item_id)
}

pub fn swap_locations(sim: &mut SimState, source: ItemSlot, target: ItemSlot) {
    let a = take_location_observation(sim, source);
    let b = take_location_observation(sim, target);
    if let Some(value) = a {
        sim.item_upgrade_eligibility.locations.insert(target, value);
    }
    if let Some(value) = b {
        sim.item_upgrade_eligibility.locations.insert(source, value);
    }
}

pub fn discard_location(sim: &mut SimState, slot: ItemSlot) {
    sim.item_upgrade_eligibility.locations.remove(&slot);
}
