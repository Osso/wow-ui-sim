//! The use of an item: the checks of the item, the cast of its use spell, its cooldown and its
//! stack. See `docs/specs/item-use.md`.

use super::item_effects::{selected_item_spell, selected_use_effect, selected_use_spell};
use super::item_equip::{ensure_identity, find_identity_slot, missing_requirement};
use crate::c_api::charge_state::spent_charge_recovery;
use crate::c_api::gem_socketing::use_up_one;
use crate::c_api::item_location::ItemSlot;
use crate::item_use_data::item_use;
use crate::lua_api::game_data::{CastItem, SpellCooldownState};
use crate::lua_api::globals::combat_verbs::cast_item_spell;
use crate::lua_api::globals::state_backed_queries::dispatch_named_game_error;
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_api::state::SimState;
use crate::spell_recovery::{category_cooldown_ms, own_cooldown_ms, use_spell_waits_for_global};
use rilua::LuaResult;
use rilua::vm::state::LuaState;

/// `ItemEffect.Charges` of an item that one use takes from its stack.
const TAKES_ONE: i32 = -1;

/// The cooldowns that a cast starts, in milliseconds; 0 is no cooldown and no category.
pub(crate) struct CastTimes {
    pub own_ms: u32,
    pub category: u32,
    pub category_ms: u32,
}

impl CastTimes {
    pub(crate) fn of_spell(spell_id: u32) -> Self {
        let (category, category_ms) = category_cooldown_ms(spell_id);
        Self {
            own_ms: own_cooldown_ms(spell_id),
            category,
            category_ms,
        }
    }

    /// VERIFIED on Retail and Mists (clean room answer 306, D): the item replaces each value of the
    /// spell separately. A time of 0 replaces it too; a negative time or a category of 0 does not.
    pub(crate) fn of_item(item_id: u32, spell_id: u32) -> Self {
        let spell = Self::of_spell(spell_id);
        let Some(&(_, effect, ..)) = selected_use_effect(item_id) else {
            return spell;
        };
        let item = item_use(effect);
        Self {
            own_ms: u32::try_from(item.cooldown_ms).unwrap_or(spell.own_ms),
            category: if item.category == 0 {
                spell.category
            } else {
                item.category
            },
            category_ms: u32::try_from(item.category_cooldown_ms).unwrap_or(spell.category_ms),
        }
    }
}

/// The start and the duration of the running cooldown of the item that ends last, as all cooldown
/// queries of items give it. VERIFIED on Mists (clean room answer 306, D), and on Retail except the
/// choice of the last end: with the global cooldown if the use spell waits for it.
pub(crate) fn running_item_cooldown(sim: &SimState, item_id: u32) -> Option<(f64, f64)> {
    let now = sim.clock_elapsed().as_secs_f64();
    let global = use_spell_id(item_id)
        .filter(|&spell| use_spell_waits_for_global(spell))
        .and(sim.gcd)
        .filter(|(start, duration)| start + duration > now);
    let own = item_cooldown_without_global(sim, item_id);
    own.into_iter().chain(global).max_by(ends_later)
}

/// The same without the global cooldown: the cooldown of the item, of its category, or of the
/// charges of its use spell.
pub(crate) fn item_cooldown_without_global(sim: &SimState, item_id: u32) -> Option<(f64, f64)> {
    let now = sim.clock_elapsed().as_secs_f64();
    let pair = |cooldown: &SpellCooldownState| (cooldown.start, cooldown.duration);
    let own = sim.item_cooldowns.get(&item_id).map(pair);
    let spell = use_spell_id(item_id);
    let shared = spell.and_then(|spell| {
        let category = CastTimes::of_item(item_id, spell).category;
        sim.category_cooldowns.get(&category).map(pair)
    });
    let charge = spell.and_then(|spell| spent_charge_recovery(sim, spell));
    [own, shared, charge]
        .into_iter()
        .flatten()
        .filter(|(start, duration)| start + duration > now)
        .max_by(ends_later)
}

fn use_spell_id(item_id: u32) -> Option<u32> {
    selected_use_spell(item_id).map(|(spell, _)| spell)
}

fn ends_later(a: &(f64, f64), b: &(f64, f64)) -> std::cmp::Ordering {
    (a.0 + a.1).total_cmp(&(b.0 + b.1))
}

/// Cast the use spell of the item at the slot. Returns whether the item reached the cast. An item
/// without a use spell ends silently (VERIFIED on Mists, INFERRED on the other clients).
pub(crate) fn submit_item_use(
    state: &mut LuaState,
    slot: ItemSlot,
    unit: Option<&str>,
) -> LuaResult<bool> {
    let Some(item_id) = slot.item_id(&*borrow_state(state)?) else {
        return Ok(false);
    };
    let Some((spell_id, _)) = selected_item_spell(state, item_id)? else {
        return Ok(false);
    };
    let missing = missing_requirement(&*borrow_state(state)?, item_id);
    if let Some(error) = missing {
        // VERIFIED on Retail and Mists (clean room answer 306, A): no cast event.
        dispatch_named_game_error(
            state,
            &format!("LE_GAME_ERR_{error}"),
            &format!("ERR_{error}"),
        )?;
        return Ok(false);
    }
    let identity = ensure_identity(&mut *borrow_state_mut(state)?, slot);
    cast_item_spell(state, spell_id, CastItem { item_id, identity }, unit)?;
    Ok(true)
}

/// Cast the use spell of a toy. A toy is in no bag, so the use takes no item.
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) fn cast_toy(state: &mut LuaState, item_id: u32) -> LuaResult<()> {
    let Some(spell_id) = use_spell_id(item_id) else {
        return Ok(());
    };
    let item = CastItem {
        item_id,
        identity: None,
    };
    cast_item_spell(state, spell_id, item, None)
}

/// Take the used item from its stack. Returns the bag that changed.
///
/// Items with more than one charge keep their count, and a worn item stays: the bag and equipment
/// records have no field for the charges.
pub(crate) fn take_used_item(sim: &mut SimState, item: &CastItem) -> Option<i32> {
    let &(_, effect, ..) = selected_use_effect(item.item_id)?;
    if item_use(effect).charges != TAKES_ONE {
        return None;
    }
    let ItemSlot::Bag(bag, slot) = find_identity_slot(sim, item.identity?)? else {
        return None;
    };
    use_up_one(sim, (bag, slot));
    Some(bag)
}

/// The error of an item that waits for its cooldown. VERIFIED on Retail and Mists (clean room answer
/// 306, A): the spell category selects the text. INFERRED: the categories, from their names.
pub(crate) fn cooldown_error(item: &CastItem, spell_id: u32) -> &'static str {
    match CastTimes::of_item(item.item_id, spell_id).category {
        // Combat potion, potion outside of combat.
        4 | 79 => "POTION_COOLDOWN",
        // Food, drink.
        11 | 59 => "FOOD_COOLDOWN",
        _ => "ITEM_COOLDOWN",
    }
}
