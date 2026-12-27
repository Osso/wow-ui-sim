//! What the tooltip of an item says about its effects.
//! See `docs/specs/tooltip-item-use-line.md`.

pub(crate) use super::item_effects::LEARN_TRIGGER;
use super::item_effects::{ItemEffect, effects_of, selected_use_effect};
use crate::client_profile::ACTIVE;
use crate::item_effect_texts::{hides_total_cooldown, learn_description};
use crate::item_use_data::item_use;
use crate::items::ItemInfo;
use crate::lua_api::globals::missing_surface::traits::player_spec_id;
use crate::lua_api::state::SimState;
use crate::spell_amounts::ItemKind;
use crate::spell_description_resolver::{TooltipDescription, resolve_item_spell_description};
use crate::spell_recovery::base_cooldown_ms;
use sim_data_profile::item_effects::ITEM_EFFECT_METADATA;

pub(crate) const USE_TRIGGER: i32 = 0;

pub(crate) struct ShownEffect {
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

/// The effects that the tooltip shows, in slot order. VERIFIED on Retail, INFERRED on the other
/// clients (clean room answer 310, C). `item` gives its level to the texts (VERIFIED on Retail, answer
/// 322, D5). `charges_left` is for an owned item.
pub(crate) fn shown_effects(
    sim: &SimState,
    item_id: u32,
    item: &ItemInfo,
    charges_left: Option<u32>,
) -> Vec<ShownEffect> {
    let level = (
        u32::from(item.item_level),
        ItemKind::of_inventory_type(item.inventory_type),
    );
    let mut effects: Vec<_> = effects_of(item_id)
        .iter()
        .filter(|effect| effect.2 > 0 && fits_specialization(sim, effect.1))
        .collect();
    effects.sort_by_key(|effect| (effect.4, effect.1));
    // VERIFIED (answer 310, A): only the first learn effect gives the item description.
    let mut has_learn_line = false;
    effects.retain(|effect| {
        effect.3 != LEARN_TRIGGER || !std::mem::replace(&mut has_learn_line, true)
    });
    effects
        .into_iter()
        .map(|effect| shown_effect(sim, effect, level, charges_left))
        .collect()
}

fn shown_effect(
    sim: &SimState,
    effect: &ItemEffect,
    item: (u32, ItemKind),
    charges_left: Option<u32>,
) -> ShownEffect {
    let &(item_id, _, spell, trigger, _) = effect;
    let spell_id = spell as u32;
    let (description, teaches_recipe) = if trigger == LEARN_TRIGGER {
        let (text, teaches_recipe) = learn_description(item_id).unwrap_or_default();
        let description = TooltipDescription {
            text: text.to_owned(),
            ..Default::default()
        };
        (description, teaches_recipe)
    } else {
        (resolve_item_spell_description(sim, spell_id, item), false)
    };
    ShownEffect {
        spell_id,
        trigger,
        description: description.text,
        added_spells: description.added_spells,
        teaches_recipe,
        total_cooldown_ms: total_cooldown_ms(effect),
        charges: shown_charges(effect, charges_left),
    }
}

/// VERIFIED (answer 310, E): an effect of another specialization is not shown.
fn fits_specialization(sim: &SimState, effect: u32) -> bool {
    let Ok(index) = ITEM_EFFECT_METADATA.binary_search_by_key(&effect, |row| row.0) else {
        return true;
    };
    let specialization = ITEM_EFFECT_METADATA[index].1;
    specialization == 0 || player_spec_id(sim) == Some(specialization)
}

/// VERIFIED on Retail and Mists (answers 310, D and 316): only a use effect shows it, and Retail not
/// for each spell. A category time of the item gives no text. This is not the cooldown that starts
/// (`CastTimes::of_effect`). INFERRED: PTR does as Retail.
fn total_cooldown_ms(effect: &ItemEffect) -> u32 {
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
fn shown_charges(effect: &ItemEffect, charges_left: Option<u32>) -> Option<u32> {
    let full = item_use(effect.1).charges;
    if matches!(full, 0 | -1) {
        return None;
    }
    let is_used = selected_use_effect(effect.0).is_some_and(|used| used.1 == effect.1);
    let left = charges_left.filter(|_| is_used);
    Some(left.unwrap_or(full.unsigned_abs()))
}
