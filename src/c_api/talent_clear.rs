//! The reagent that clears one talent or one glyph of Mists (docs/specs/mists-talents.md).

use super::classic_professions::item_count;
use super::crafting_execution::consume_item_stacks;
use super::item_count::is_carried_container;
use super::new_items::publish_bag_updates;
use super::owned_stock::publish_bag_update_delayed;
use crate::lua_api::SimState;
use crate::lua_api::methods::{borrow_state, create_string};
use crate::spell_lookup::{get_spell_icon, get_spell_name};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
use std::collections::BTreeSet;

/// One item for each cleared talent or glyph (SpellReagents of the clear spells).
const COST: u32 = 1;

/// The clear spell and its reagent.
struct Clear {
    spell_id: u32,
    item_id: u32,
}

/// The levels are INFERRED from the item texts: up to 80, 81 to 85, 86 and higher.
fn clear_of_level(level: i32) -> Clear {
    let (spell_id, item_id) = match level {
        ..=80 => (89964, 64670),   // Vanishing Powder
        81..=85 => (90647, 63388), // Dust of Disappearance
        _ => (111621, 79249),      // Tome of the Clear Mind
    };
    Clear { spell_id, item_id }
}

/// `GetTalentClearInfo()` and `GetGlyphClearInfo()`: name, carried count, icon, spell, cost.
pub(crate) fn get_clear_info(state: &mut LuaState) -> LuaResult<u32> {
    let (clear, count) = {
        let sim = borrow_state(state)?;
        let clear = clear_of_level(sim.player.level);
        let count = item_count(&sim, clear.item_id);
        (clear, count)
    };
    let name = create_string(state, get_spell_name(clear.spell_id).unwrap_or_default());
    state.push(name);
    let icon = get_spell_icon(clear.spell_id).unwrap_or_default();
    for value in [count, icon, clear.spell_id, COST] {
        state.push(Val::Num(f64::from(value)));
    }
    Ok(5)
}

/// Takes the reagent. Returns its bags, or `None` if the player does not carry it.
pub(crate) fn pay(sim: &mut SimState) -> Option<BTreeSet<i32>> {
    let item_id = clear_of_level(sim.player.level).item_id;
    if item_count(sim, item_id) < COST {
        return None;
    }
    let mut bags = BTreeSet::new();
    let stacks = sim.bag_items.iter_mut();
    let carried = stacks.filter(|((bag, _), _)| is_carried_container(*bag));
    consume_item_stacks(carried, item_id, COST as i32, &mut bags);
    sim.bag_items.retain(|_, item| item.stack_count > 0);
    Some(bags)
}

pub(crate) fn publish(state: &mut LuaState, bags: BTreeSet<i32>) -> LuaResult<()> {
    publish_bag_updates(state, bags)?;
    publish_bag_update_delayed(state)
}
