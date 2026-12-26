//! Rilua A_Admin handlers — Crafting / profession seeding.
//!
//! Provides `LearnRecipe`, `UnlearnRecipe`, `ClearKnownRecipes`,
//! `SetSelectedProfession`, `UnlearnProfession`, `RelearnProfession`,
//! plus the higher-level reagent seeders `SetReagentCount` and
//! `SeedReagentsForRecipe` that bypass the per-`(bag, slot)` bookkeeping
//! the generic `A_Admin.AddBagItem` requires — the Professions crafting
//! page just needs "the player has N of item X", not a specific slot.

use crate::c_api::item_location::ItemSlot;
use crate::c_api::item_upgrade_eligibility::discard_location;
use crate::c_api::new_items::publish_bag_receipts;
use crate::lua_api::globals::missing_surface::professions::{
    abandon_profession_impl, relearn_profession_impl,
};
use crate::lua_api::globals::profession_data;
use crate::lua_api::methods::borrow_state_mut;
use crate::lua_api::script_helpers::fire_named_event_state;
use crate::lua_api::state::SimState;
use crate::lua_bridge::FromStack;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
use sim_inventory::BagItem;
use std::collections::{BTreeMap, BTreeSet};

pub(super) fn learn_recipe(state: &mut LuaState) -> LuaResult<u32> {
    let recipe_id = i32::from_stack(state, 1)?;
    if set_recipe_known(&mut *borrow_state_mut(state)?, recipe_id, true)
        && profession_data::get_recipe(recipe_id).is_some()
    {
        fire_named_event_state(state, "NEW_RECIPE_LEARNED", &[Val::Num(recipe_id.into())]);
    }
    Ok(0)
}

pub(super) fn unlearn_recipe(state: &mut LuaState) -> LuaResult<u32> {
    let recipe_id = i32::from_stack(state, 1)?;
    set_recipe_known(&mut *borrow_state_mut(state)?, recipe_id, false);
    Ok(0)
}

/// Whether this is a change. INFERRED: a change queues one update of the recipe list.
fn set_recipe_known(sim: &mut SimState, recipe_id: i32, known: bool) -> bool {
    let crafting = &mut sim.crafting;
    let changes = profession_data::is_recipe_known(crafting, recipe_id) != known;
    if changes {
        crafting.recipe_knowledge.insert(recipe_id, known);
        crafting.recipe_filter_update_pending = true;
    }
    changes
}

pub(super) fn clear_known_recipes(state: &mut LuaState) -> LuaResult<u32> {
    let mut sim = borrow_state_mut(state)?;
    let changed = sim.crafting.recipe_knowledge.keys().copied();
    let recipes: Vec<i32> = changed
        .chain(profession_data::get_all_recipe_ids())
        .collect();
    for recipe_id in recipes {
        set_recipe_known(&mut sim, recipe_id, false);
    }
    Ok(0)
}

pub(super) fn set_selected_profession(state: &mut LuaState) -> LuaResult<u32> {
    let val = Val::from_stack(state, 1)?;
    let id = match val {
        Val::Nil => None,
        Val::Num(n) => Some(n as i32),
        _ => None,
    };
    borrow_state_mut(state)?.crafting.selected_profession_id = id;
    Ok(0)
}

pub(super) fn unlearn_profession(state: &mut LuaState) -> LuaResult<u32> {
    let skill_line_id = i32::from_stack(state, 1)?;
    abandon_profession_impl(state, skill_line_id);
    fire_named_event_state(state, "SKILL_LINES_CHANGED", &[]);
    Ok(0)
}

pub(super) fn relearn_profession(state: &mut LuaState) -> LuaResult<u32> {
    let skill_line_id = i32::from_stack(state, 1)?;
    relearn_profession_impl(state, skill_line_id);
    fire_named_event_state(state, "SKILL_LINES_CHANGED", &[]);
    Ok(0)
}

/// `A_Admin.SetSpellReagent(spell_id, item_id, quantity)` — supply the one
/// reagent pair the native spell cast count reads (VERIFIED R88p.p3).
#[cfg(any(feature = "retail-12-0-5", feature = "client-wowforever"))]
pub(super) fn set_spell_reagent(state: &mut LuaState) -> LuaResult<u32> {
    let spell_id = u32::from_stack(state, 1)?;
    let item_id = i32::from_stack(state, 2)?;
    let quantity = i32::from_stack(state, 3)?;
    let mut sim = borrow_state_mut(state)?;
    sim.spell_reagent_pairs
        .insert(spell_id, vec![(item_id, quantity)]);
    sim.usability_watch.mark_dirty();
    Ok(0)
}

/// `A_Admin.SetReagentCount(item_id, qty)` — set the player's total
/// owned count of `item_id` across all bag slots to exactly `qty`. If
/// `qty == 0`, every slot holding that item is removed. Otherwise the
/// first existing slot with that item is replaced; if none exists, a
/// fresh slot is appended to bag 0 (lowest free slot).
pub(super) fn set_reagent_count(state: &mut LuaState) -> LuaResult<u32> {
    let item_id = u32::from_stack(state, 1)?;
    let qty = i32::from_stack(state, 2)?;
    let bags = apply_reagent_count(&mut *borrow_state_mut(state)?, item_id, qty);
    publish_bag_receipts(state, bags)?;
    Ok(0)
}

/// `A_Admin.SeedReagentsForRecipe(recipe_id, count)` — bulk-seed every
/// reagent in `recipe_id` at `required_count * count`, so the recipe
/// becomes craftable exactly `count` times. Dependent reagents declared
/// on each slot (e.g. a Spark of Omens required alongside a Crest) are
/// seeded too — without them, `HasMissingDependentReagents` would still
/// block crafting. Returns `true` on success; `false` (no-op) when
/// `recipe_id` is unknown to `profession_data`.
pub(super) fn seed_reagents_for_recipe(state: &mut LuaState) -> LuaResult<u32> {
    let recipe_id = i32::from_stack(state, 1)?;
    let count = i32::from_stack(state, 2)?.max(0);
    let recipe = profession_data::get_recipe(recipe_id);
    let Some(recipe) = recipe else {
        state.push(Val::Bool(false));
        return Ok(1);
    };
    let mut plan = BTreeMap::new();
    for r in &recipe.reagents {
        seed_reagent_plan(&mut plan, r, count);
    }
    let mut bags = BTreeSet::new();
    for (item_id, qty) in plan {
        bags.extend(apply_reagent_count(
            &mut *borrow_state_mut(state)?,
            item_id,
            qty,
        ));
    }
    publish_bag_receipts(state, bags)?;
    state.push(Val::Bool(true));
    Ok(1)
}

fn seed_reagent_plan(
    plan: &mut BTreeMap<u32, i32>,
    reagent: &profession_data::ReagentSlot,
    count: i32,
) {
    *plan.entry(reagent.item_id).or_insert(0) += reagent.quantity * count;
    for dep in reagent.dependent_reagents {
        seed_reagent_plan(plan, dep, count);
    }
}

/// Returns the changed bags.
fn apply_reagent_count(sim: &mut SimState, item_id: u32, qty: i32) -> BTreeSet<i32> {
    let slots = collect_slots_for_item(sim, item_id);
    let mut bags: BTreeSet<i32> = slots.iter().map(|&(bag, _)| bag).collect();
    sim.usability_watch.mark_dirty();
    // The first stack holds the new total.
    let kept = slots.first().filter(|_| qty > 0);
    for &slot in slots.iter().skip(usize::from(kept.is_some())) {
        remove_reagent_slot(sim, slot);
    }
    if let Some(stack) = kept.and_then(|slot| sim.bag_items.get_mut(slot)) {
        stack.stack_count = qty;
    } else if qty > 0 {
        insert_reagent_stack(sim, item_id, qty);
        bags.insert(0);
    }
    bags
}

fn remove_reagent_slot(sim: &mut SimState, key: (i32, i32)) {
    discard_location(sim, ItemSlot::Bag(key.0, key.1));
    sim.inventory_mut().remove_bag_item(key);
}

fn insert_reagent_stack(sim: &mut SimState, item_id: u32, qty: i32) {
    let next_slot = next_free_slot_in_bag(sim, 0);
    let key = (0, next_slot);
    discard_location(sim, ItemSlot::Bag(key.0, key.1));
    sim.inventory_mut().insert_new_bag_item(
        key,
        BagItem {
            item_id,
            stack_count: qty,
            hyperlink: None,
            durability: None,
            applied_transmog: None,
            owned_identity: None,
        },
    );
}

fn collect_slots_for_item(sim: &SimState, item_id: u32) -> Vec<(i32, i32)> {
    let mut keys: Vec<(i32, i32)> = sim
        .bag_items
        .iter()
        .filter_map(|(key, item)| (item.item_id == item_id).then_some(*key))
        .collect();
    keys.sort();
    keys
}

fn next_free_slot_in_bag(sim: &crate::lua_api::state::SimState, bag: i32) -> i32 {
    let mut taken: Vec<i32> = sim
        .bag_items
        .keys()
        .filter_map(|(b, slot)| (*b == bag).then_some(*slot))
        .collect();
    taken.sort();
    let mut next = 1;
    for slot in taken {
        if slot == next {
            next += 1;
        } else if slot > next {
            break;
        }
    }
    next
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seed_reagent_plan_recurses_and_aggregates() {
        static GRANDCHILD: &[profession_data::ReagentSlot] = &[profession_data::ReagentSlot {
            item_id: 3,
            quantity: 4,
            dependent_reagents: &[],
        }];
        static CHILD_A: &[profession_data::ReagentSlot] = &[profession_data::ReagentSlot {
            item_id: 2,
            quantity: 3,
            dependent_reagents: GRANDCHILD,
        }];
        static CHILD_B: &[profession_data::ReagentSlot] = &[profession_data::ReagentSlot {
            item_id: 2,
            quantity: 1,
            dependent_reagents: &[],
        }];
        let reagent = profession_data::ReagentSlot {
            item_id: 1,
            quantity: 2,
            dependent_reagents: CHILD_A,
        };
        let mut plan = BTreeMap::new();
        seed_reagent_plan(&mut plan, &reagent, 5);
        seed_reagent_plan(
            &mut plan,
            &profession_data::ReagentSlot {
                item_id: 4,
                quantity: 1,
                dependent_reagents: CHILD_B,
            },
            5,
        );
        assert_eq!(plan.get(&1), Some(&10));
        assert_eq!(plan.get(&2), Some(&20));
        assert_eq!(plan.get(&3), Some(&20));
        assert_eq!(plan.get(&4), Some(&5));
    }
}
