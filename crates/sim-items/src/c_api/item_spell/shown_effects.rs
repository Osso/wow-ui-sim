//! What the tooltip of an item says about its effects.
//! See `docs/specs/tooltip-item-use-line.md`.

use super::item_effects::ItemEffect;
pub(crate) use super::item_effects::LEARN_TRIGGER;
use super::item_effects::selected_use_effect;
use crate::client_profile::ACTIVE;
use crate::item_effect_texts::hides_total_cooldown;
use crate::item_use_data::item_use;
use crate::lua_api::globals::missing_surface::traits::player_spec_id;
use crate::lua_api::state::SimState;
use crate::spell_recovery::base_cooldown_ms;
use sim_data_profile::item_effects::ITEM_EFFECT_METADATA;

pub(crate) const USE_TRIGGER: i32 = 0;

pub struct ShownEffect {
    pub spell_id: u32,
    /// `ItemEffect.TriggerType`.
    pub trigger: i32,
    /// The description of the spell, or of the item that teaches it. Empty: the effect has no line.
    pub description: String,
    /// The spells whose tooltips the description adds to the tooltip of the item.
    pub added_spells: Vec<u32>,
    /// The item teaches a spell that creates an item.
    pub teaches_recipe: bool,
    /// 0: the line has no cooldown.
    pub total_cooldown_ms: u32,
    /// The charges that are left; none for an effect without charges.
    pub charges: Option<u32>,
}

/// VERIFIED (answer 310, E): an effect of another specialization is not shown.
pub fn fits_specialization(sim: &SimState, effect: u32) -> bool {
    let Ok(index) = ITEM_EFFECT_METADATA.binary_search_by_key(&effect, |row| row.0) else {
        return true;
    };
    let specialization = ITEM_EFFECT_METADATA[index].1;
    specialization == 0 || player_spec_id(sim) == Some(specialization)
}

/// VERIFIED on Retail and Mists (answers 310, D and 316): only a use effect shows it, and Retail not
/// for each spell. A category time of the item gives no text. This is not the cooldown that starts
/// (`CastTimes::of_effect`). INFERRED: PTR does as Retail.
pub fn total_cooldown_ms(effect: &ItemEffect) -> u32 {
    let spell_id = effect.2 as u32;
    if effect.3 != USE_TRIGGER || (ACTIVE.uses_retail_model() && hides_total_cooldown(spell_id)) {
        return 0;
    }
    let item = item_use(effect.1);
    match (item.cooldown_ms, item.category_cooldown_ms) {
        (own_ms @ 0.., _) => own_ms.unsigned_abs(),
        (_, 0..) => 0,
        _ => base_cooldown_ms(spell_id).0,
    }
}

/// VERIFIED on Retail and Mists (answer 309, B): no line if the full charges are 0 or -1.
pub fn shown_charges(effect: &ItemEffect, charges_left: Option<u32>) -> Option<u32> {
    let full = item_use(effect.1).charges;
    if matches!(full, 0 | -1) {
        return None;
    }
    let is_used = selected_use_effect(effect.0).is_some_and(|used| used.1 == effect.1);
    let left = charges_left.filter(|_| is_used);
    Some(left.unwrap_or(full.unsigned_abs()))
}
