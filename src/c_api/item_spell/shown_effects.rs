//! What the tooltip of an item says about its effects.
//! See `docs/specs/tooltip-item-use-line.md`.

use super::item_effects::ItemEffect;
pub(crate) use super::item_effects::LEARN_TRIGGER;
use super::item_effects::effects_of;
use crate::item_effect_texts::learn_description;
use crate::items::ItemInfo;
use crate::lua_api::state::SimState;
use crate::spell_amounts::ItemKind;
use crate::spell_description_resolver::{SpellText, resolve_item_spell_description};
pub(crate) use sim_items::c_api::item_spell::shown_effects::ShownEffect;
use sim_items::c_api::item_spell::shown_effects::fits_specialization;
use sim_items::c_api::item_spell::shown_effects::shown_charges;
use sim_items::c_api::item_spell::shown_effects::total_cooldown_ms;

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
        let description = SpellText {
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
