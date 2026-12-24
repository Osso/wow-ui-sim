//! INFERRED R88dx: count known sellable poor-quality units in carried slots.

#[cfg(feature = "client-wowforever")]
use crate::c_api::item_spell::{BAG_SLOT_FLAG_EXCLUDE_JUNK_SELL, bag_slot_flag_is_set};
use crate::items::ItemInfo;
use crate::lua_api::globals::real::merchant_purchases::sell_stack;
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_api::state::SimState;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
use sim_inventory::CARRIED_BAG_IDS;
use std::collections::BTreeSet;

/// Count known sellable junk units in one slot without changing inventory.
/// Unknown catalog entries cannot establish eligibility; positive cases are
/// tested with concrete metadata fixtures until the live catalog contains junk.
pub fn junk_stack_quantity(
    (bag, slot): (i32, i32),
    quantity: i32,
    item: Option<&ItemInfo>,
    excluded: bool,
    capacity: i32,
) -> u64 {
    if excluded
        || !CARRIED_BAG_IDS.contains(&bag)
        || !(1..=capacity).contains(&slot)
        || quantity <= 0
    {
        return 0;
    }
    match item {
        Some(item) if item.quality == 0 && item.sell_price > 0 => quantity as u64,
        _ => 0,
    }
}

#[cfg(feature = "client-wowforever")]
fn excluded_bags(state: &mut LuaState) -> [bool; 6] {
    std::array::from_fn(|bag| {
        bag_slot_flag_is_set(state, bag as i32, BAG_SLOT_FLAG_EXCLUDE_JUNK_SELL)
    })
}

#[cfg(feature = "retail-12-1-5")]
fn excluded_bags(_state: &mut LuaState) -> [bool; 6] {
    [false; 6]
}

pub(super) fn get_num_junk_items(state: &mut LuaState) -> LuaResult<u32> {
    let excluded = excluded_bags(state);
    let count = {
        let sim = borrow_state(state)?;
        junk_stacks(&sim, &excluded)
            .map(|(_, count)| count)
            .sum::<u64>()
    };
    state.push(Val::Num(count as f64));
    Ok(1)
}

fn junk_stacks<'a>(
    sim: &'a SimState,
    excluded: &'a [bool; 6],
) -> impl Iterator<Item = ((i32, i32), u64)> + 'a {
    sim.bag_items
        .iter()
        .filter_map(move |(&(bag, slot), stack)| {
            let excluded = usize::try_from(bag)
                .ok()
                .and_then(|bag| excluded.get(bag))
                .copied()
                .unwrap_or(false);
            let count = junk_stack_quantity(
                (bag, slot),
                stack.stack_count,
                sim.item_info(stack.item_id),
                excluded,
                sim.inventory().bag_num_slots(bag),
            );
            (count > 0).then_some(((bag, slot), count))
        })
}

pub(super) fn sell_all_junk(state: &mut LuaState) -> LuaResult<u32> {
    let excluded = excluded_bags(state);
    let changed_bags = sell_junk_stacks(&mut *borrow_state_mut(state)?, &excluded);
    if !changed_bags.is_empty() {
        dispatch_event_now(state, "PLAYER_MONEY", &[])?;
        for bag in changed_bags {
            dispatch_event_now(state, "BAG_UPDATE", &[Val::Num(f64::from(bag))])?;
        }
        dispatch_event_now(state, "MERCHANT_UPDATE", &[])?;
    }
    Ok(0)
}

fn sell_junk_stacks(sim: &mut SimState, excluded: &[bool; 6]) -> BTreeSet<i32> {
    if !sim.merchant_frame_open || !sim.merchant_sell_all_junk_feature_enabled {
        return BTreeSet::new();
    }
    let mut slots: Vec<_> = junk_stacks(sim, excluded).map(|(slot, _)| slot).collect();
    slots.sort_unstable();
    slots
        .into_iter()
        .filter_map(|slot| sell_stack(sim, slot).map(|()| slot.0))
        .collect()
}
