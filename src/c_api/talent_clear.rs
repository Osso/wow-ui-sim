//! The reagent that clears one talent or one glyph of Mists (docs/specs/mists-talents.md).

use super::classic_professions::item_count;
use super::crafting_execution::consume_item_stacks;
use super::item_count::is_carried_container;
use super::new_items::publish_bag_updates;
use super::owned_stock::publish_bag_update_delayed;
use crate::lua_api::SimState;
use crate::lua_api::methods::{borrow_state, create_string};
use crate::spell_description_resolver::has_aura;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
use std::collections::BTreeSet;

/// One item for each cleared talent or glyph (SpellReagents of the clear spells).
const COST: u32 = 1;

/// Arena Preparation: a talent clears without a reagent.
const FREE_TALENT_AURA: u32 = 32727;

/// The clear spell and its reagent.
struct Clear {
    spell_id: u32,
    item_id: u32,
}

/// The player knows one clear spell. The levels are INFERRED from the item texts: up to 80, 81 to 85,
/// 86 and higher.
fn clear_of_level(level: i32) -> Clear {
    let (spell_id, item_id) = match level {
        ..=80 => (89964, 64670),   // Vanishing Powder
        81..=85 => (90647, 63388), // Dust of Disappearance
        _ => (111621, 79249),      // Tome of the Clear Mind
    };
    Clear { spell_id, item_id }
}

fn talent_cost(sim: &SimState) -> u32 {
    if has_aura(sim, FREE_TALENT_AURA) {
        0
    } else {
        COST
    }
}

pub(crate) fn get_talent_clear_info(state: &mut LuaState) -> LuaResult<u32> {
    let cost = talent_cost(&*borrow_state(state)?);
    push_clear_info(state, cost)
}

pub(crate) fn get_glyph_clear_info(state: &mut LuaState) -> LuaResult<u32> {
    push_clear_info(state, COST)
}

/// The item name, the carried count, the item icon, the clear spell and the cost.
fn push_clear_info(state: &mut LuaState, cost: u32) -> LuaResult<u32> {
    let (clear, item_name, count, icon) = {
        let sim = borrow_state(state)?;
        let clear = clear_of_level(sim.player.level);
        let Some(item) = sim.item_info(clear.item_id) else {
            return Ok(0);
        };
        let count = item_count(&sim, clear.item_id);
        let icon = sim.item_icon(clear.item_id);
        (clear, item.name, count, icon)
    };
    let name = create_string(state, item_name);
    state.push(name);
    for value in [Some(count), icon, Some(clear.spell_id), Some(cost)] {
        state.push(value.map_or(Val::Nil, |value| Val::Num(f64::from(value))));
    }
    Ok(5)
}

pub(crate) fn pay_for_talent(sim: &mut SimState) -> Option<BTreeSet<i32>> {
    let cost = talent_cost(sim);
    pay(sim, cost)
}

pub(crate) fn pay_for_glyph(sim: &mut SimState) -> Option<BTreeSet<i32>> {
    pay(sim, COST)
}

/// Takes the reagent. Returns its bags, or `None` if the player does not carry it.
fn pay(sim: &mut SimState, cost: u32) -> Option<BTreeSet<i32>> {
    let mut bags = BTreeSet::new();
    if cost == 0 {
        return Some(bags);
    }
    let item_id = clear_of_level(sim.player.level).item_id;
    if item_count(sim, item_id) < cost {
        return None;
    }
    let stacks = sim.bag_items.iter_mut();
    let carried = stacks.filter(|((bag, _), _)| is_carried_container(*bag));
    consume_item_stacks(carried, item_id, cost as i32, &mut bags);
    sim.bag_items.retain(|_, item| item.stack_count > 0);
    Some(bags)
}

pub(crate) fn publish(state: &mut LuaState, bags: BTreeSet<i32>) -> LuaResult<()> {
    if bags.is_empty() {
        return Ok(());
    }
    publish_bag_updates(state, bags)?;
    publish_bag_update_delayed(state)
}
