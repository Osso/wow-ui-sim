use crate::c_api::item_count::is_carried_container;
use crate::lua_api::state::SimState;
use std::collections::BTreeSet;

/// One selectable extended cost: an item stack or a currency amount.
#[derive(Clone, Copy)]
pub enum Cost {
    Item(u32, u32),
    Currency(u32, u32),
}

/// Items that can pay an offer: those that the character carries.
pub fn bag_item_count(sim: &SimState, item_id: u32) -> u64 {
    let stacks = sim
        .bag_items
        .iter()
        .filter(|((bag, _), item)| item.item_id == item_id && is_carried_container(*bag));
    stacks.map(|(_, item)| item.stack_count.max(0) as u64).sum()
}

pub fn currency_amount(sim: &SimState, currency_id: u32) -> u64 {
    let record = sim.currency_info.get(&(currency_id as i32));
    record.map_or(0, |record| record.quantity.max(0) as u64)
}

pub fn affordable(sim: &SimState, price: u64, costs: &[Cost], quantity: u64) -> bool {
    let money = u64::try_from(sim.player.money).unwrap_or(0) >= price * quantity;
    money
        && costs.iter().all(|cost| match *cost {
            Cost::Item(id, n) => bag_item_count(sim, id) >= u64::from(n) * quantity,
            Cost::Currency(id, n) => currency_amount(sim, id) >= u64::from(n) * quantity,
        })
}

/// Returns the changed bags.
fn take_bag_items(sim: &mut SimState, item_id: u32, mut needed: i32) -> BTreeSet<i32> {
    let mut locations: Vec<_> = sim
        .bag_items
        .iter()
        .filter(|((bag, _), item)| item.item_id == item_id && is_carried_container(*bag))
        .map(|(location, _)| *location)
        .collect();
    locations.sort();
    let mut bags = BTreeSet::new();
    for location in locations {
        let Some(item) = sim.bag_items.get_mut(&location) else {
            continue;
        };
        let taken = needed.min(item.stack_count);
        if taken > 0 {
            bags.insert(location.0);
        }
        item.stack_count -= taken;
        needed -= taken;
        if item.stack_count <= 0 {
            sim.inventory_mut().remove_bag_item(location);
        }
    }
    bags
}

/// Returns the bags of the paid items.
pub fn pay_costs(sim: &mut SimState, costs: &[Cost], quantity: u32) -> BTreeSet<i32> {
    let mut bags = BTreeSet::new();
    for cost in costs {
        match *cost {
            Cost::Item(id, n) => {
                bags.extend(take_bag_items(sim, id, (n * quantity) as i32));
            }
            Cost::Currency(id, n) => {
                if let Some(record) = sim.currency_info.get_mut(&(id as i32)) {
                    record.quantity -= (n * quantity) as i32;
                }
            }
        }
    }
    bags
}
