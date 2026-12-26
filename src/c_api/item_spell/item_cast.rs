//! The use of an item: the checks of the item, the cast of its use spell, and its cooldown.
//! See `docs/specs/item-use.md`.

use super::item_charges::{charges_left, full_charges};
use super::item_effects::{ItemEffect, selected_item_spell, selected_use_effect};
use super::item_equip::{ensure_identity, identity_at, missing_requirement};
use crate::c_api::charge_state::spent_charge_recovery;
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

    pub(crate) fn of_item(item_id: u32, spell_id: u32) -> Self {
        match selected_use_effect(item_id) {
            Some(effect) => Self::of_effect(effect, spell_id),
            None => Self::of_spell(spell_id),
        }
    }

    /// VERIFIED on Retail and Mists (clean room answer 306, D): the item replaces each value of the
    /// spell separately. A time of 0 replaces it too; a negative time or a category of 0 does not.
    pub(super) fn of_effect(&(_, effect, ..): &ItemEffect, spell_id: u32) -> Self {
        let spell = Self::of_spell(spell_id);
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
    let effect = selected_use_effect(item_id);
    let global = effect
        .filter(|effect| use_spell_waits_for_global(spell_of(effect)))
        .and(sim.gcd)
        .filter(|&cooldown| is_running(sim, cooldown));
    let own = stored_cooldown(sim, item_id, effect);
    own.into_iter().chain(global).max_by(ends_later)
}

/// The same without the global cooldown.
pub(crate) fn item_cooldown_without_global(sim: &SimState, item_id: u32) -> Option<(f64, f64)> {
    stored_cooldown(sim, item_id, selected_use_effect(item_id))
}

/// The milliseconds until the cooldown of the item ends, without the global cooldown.
pub(crate) fn item_cooldown_left_ms(sim: &SimState, item_id: u32) -> Option<u64> {
    let (start, duration) = item_cooldown_without_global(sim, item_id)?;
    let seconds = start + duration - sim.clock_elapsed().as_secs_f64();
    Some((seconds * 1000.0).round() as u64).filter(|left| *left > 0)
}

/// The cooldown of the item, of its category, or of the charges of its use spell.
fn stored_cooldown(
    sim: &SimState,
    item_id: u32,
    effect: Option<&ItemEffect>,
) -> Option<(f64, f64)> {
    let pair = |cooldown: &SpellCooldownState| (cooldown.start, cooldown.duration);
    let own = sim.item_cooldowns.get(&item_id).map(pair);
    let shared = effect.and_then(|effect| {
        let category = CastTimes::of_effect(effect, spell_of(effect)).category;
        sim.category_cooldowns.get(&category).map(pair)
    });
    let charge = effect.and_then(|effect| spent_charge_recovery(sim, spell_of(effect)));
    [own, shared, charge]
        .into_iter()
        .flatten()
        .filter(|&cooldown| is_running(sim, cooldown))
        .max_by(ends_later)
}

fn is_running(sim: &SimState, (start, duration): (f64, f64)) -> bool {
    start + duration > sim.clock_elapsed().as_secs_f64()
}

/// The spell of a selected use effect, whose ID is above 0.
fn spell_of(&(_, _, spell, ..): &ItemEffect) -> u32 {
    spell as u32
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
    if refuse_without_charge(state, item_id, slot)? {
        return Ok(false);
    }
    let identity = ensure_identity(&mut *borrow_state_mut(state)?, slot);
    cast_item_spell(state, spell_id, CastItem { item_id, identity }, unit)?;
    Ok(true)
}

/// VERIFIED on Retail and Mists (clean room answer 309, C): an error and no cast event.
fn refuse_without_charge(state: &mut LuaState, item_id: u32, slot: ItemSlot) -> LuaResult<bool> {
    let refused = has_no_charge_left(&*borrow_state(state)?, item_id, slot);
    if refused {
        dispatch_named_game_error(
            state,
            "LE_GAME_ERR_SPELL_FAILED_S",
            "SPELL_FAILED_NO_CHARGES_REMAIN",
        )?;
    }
    Ok(refused)
}

/// Only an item that stays after its last charge can have none.
fn has_no_charge_left(sim: &SimState, item_id: u32, slot: ItemSlot) -> bool {
    full_charges(item_id) > 0 && charges_left(sim, item_id, identity_at(sim, slot)) == 0
}

/// Cast the use spell of a toy. A toy is in no bag, so the use takes no item.
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) fn cast_toy(state: &mut LuaState, item_id: u32) -> LuaResult<()> {
    let Some(spell_id) = selected_use_effect(item_id).map(spell_of) else {
        return Ok(());
    };
    let item = CastItem {
        item_id,
        identity: None,
    };
    cast_item_spell(state, spell_id, item, None)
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
