use super::item_effects::ItemEffect;
use super::item_effects::selected_use_effect;
use crate::c_api::charge_state::spent_charge_recovery;
use crate::item_use_data::item_use;
use crate::lua_api::game_data::{CastItem, SpellCooldownState};
use crate::lua_api::state::SimState;
use crate::spell_recovery::{category_cooldown_ms, global_cooldown_ms, own_cooldown_ms};

/// The cooldowns that a cast starts, in milliseconds; 0 is no cooldown and no category.
pub struct CastTimes {
    pub own_ms: u32,
    pub category: u32,
    pub category_ms: u32,
}

impl CastTimes {
    pub fn of_spell(spell_id: u32) -> Self {
        let (category, category_ms) = category_cooldown_ms(spell_id);
        Self {
            own_ms: own_cooldown_ms(spell_id),
            category,
            category_ms,
        }
    }

    pub fn of_item(item_id: u32, spell_id: u32) -> Self {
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
pub fn running_item_cooldown(sim: &SimState, item_id: u32) -> Option<(f64, f64)> {
    let effect = selected_use_effect(item_id);
    let global = effect
        .filter(|effect| global_cooldown_ms(spell_of(effect)).is_some())
        .and(sim.gcd)
        .filter(|&cooldown| is_running(sim, cooldown));
    let own = cooldown_without_global(sim, item_id, effect);
    own.into_iter().chain(global).max_by(ends_later)
}

/// The cooldown of the item, of its category, or of the charges of its use spell.
fn cooldown_without_global(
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
pub fn spell_of(&(_, _, spell, ..): &ItemEffect) -> u32 {
    spell as u32
}

fn ends_later(a: &(f64, f64), b: &(f64, f64)) -> std::cmp::Ordering {
    (a.0 + a.1).total_cmp(&(b.0 + b.1))
}

/// The error of an item that waits for its cooldown. VERIFIED on Retail and Mists (clean room answer
/// 306, A): the spell category selects the text. INFERRED: the categories, from their names.
pub fn cooldown_error(item: &CastItem, spell_id: u32) -> &'static str {
    match CastTimes::of_item(item.item_id, spell_id).category {
        // Combat potion, potion outside of combat.
        4 | 79 => "POTION_COOLDOWN",
        // Food, drink.
        11 | 59 => "FOOD_COOLDOWN",
        _ => "ITEM_COOLDOWN",
    }
}
