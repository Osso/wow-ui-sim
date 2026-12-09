//! Retail 70783 SpellEffect, SpellMisc and SpellDuration rows (R88h154).
use super::{SimState, effect::Effect};
use serde::Deserialize;
use std::{collections::HashMap, sync::LazyLock};

#[derive(Deserialize)]
struct ComparisonEffect {
    base: f64,
    radius_index: u32,
}

#[derive(Deserialize)]
struct ComparisonSpell {
    aura_description: Option<String>,
    effects: HashMap<u32, ComparisonEffect>,
}

#[derive(Deserialize)]
struct ComparisonCatalog {
    spells: HashMap<u32, ComparisonSpell>,
    radii: HashMap<u32, f64>,
}

// INFERRED (R88h253): identical retained 70448 and 70961 rows bracket 70783.
// The radius table matches 70783; live amounts and current effect links are UNKNOWN.
static COMPARISON: LazyLock<ComparisonCatalog> = LazyLock::new(|| {
    serde_json::from_str(include_str!(
        "../../data/spell-catalog/retail-aura-description-comparison.json"
    ))
    .expect("valid retained Retail comparison data")
});

fn comparison_effect(spell_id: u32, index: u32) -> Option<&'static ComparisonEffect> {
    COMPARISON.spells.get(&spell_id)?.effects.get(&index)
}

pub(super) fn radius(spell_id: u32, index: u32) -> Option<f64> {
    let id = comparison_effect(spell_id, index)?.radius_index;
    COMPARISON.radii.get(&id).copied()
}

pub(super) fn aura_description(spell_id: u32) -> Option<&'static str> {
    COMPARISON
        .spells
        .get(&spell_id)?
        .aura_description
        .as_deref()
}

fn effect(spell_id: u32, index: u32) -> Option<Effect> {
    // Effect indexes in a description start at one. Pinned row IDs are listed below.
    Some(match (spell_id, index) {
        (356995, 1) => Effect {
            period: Some(1.0),
            ..Effect::scaled_by_spell_power(0.0, 1.58510005474)
        }, // 891202
        (370898, 1) => Effect::base(-50.0), // 982471
        (364343, 1) => Effect::scaled_by_spell_power(0.0, 2.40000009537), // 904256
        (364343, 2) => Effect::base(70.0),  // 904257
        (204021, 1) => Effect::base(40.0),  // 301059
        (204021, 2) => Effect::attack_power(4.15999984741), // 301062
        (207771, 5) => Effect {
            period: Some(1.0),
            ..Effect::attack_power(0.3219999969)
        }, // 1083817
        (325464, 1) => Effect::attack_power(1.98089003563), // 815761
        (222026, 1) => Effect::attack_power(1.39307999611), // 331347
        (66196, 1) => Effect::attack_power(1.39307999611), // 60368
        _ => Effect::base(comparison_effect(spell_id, index)?.base),
    })
}

pub(super) fn amount(sim: &SimState, spell_id: u32, index: u32) -> Option<f64> {
    Some(effect(spell_id, index)?.amount(sim))
}

pub(super) fn periodic_total(sim: &SimState, spell_id: u32, index: u32) -> Option<f64> {
    effect(spell_id, index)?.periodic_total(sim, duration(spell_id)?)
}

pub(super) fn duration(spell_id: u32) -> Option<f64> {
    match spell_id {
        356995 | 370898 => Some(3.0), // SpellDuration row 27
        207771 => Some(12.0),         // SpellDuration row 29
        _ => None,
    }
}

pub(super) const FROST_STRIKE_VARIABLES: &[(&str, &str)] = &[
    // SpellXDescriptionVariables 879 links Frost Strike to SpellDescriptionVariables 609.
    ("2hDamage", "$325464s1"),
    ("dualWieldDamage", "$222026s1+$66196s1"),
];

pub(super) fn has_offhand_weapon(sim: &SimState) -> bool {
    const OFFHAND_SLOT: i32 = 17;
    let Some(item) = sim.player.equipped_items.get(&OFFHAND_SLOT) else {
        return false;
    };
    const WEAPON_ITEM_CLASS: u8 = 2;
    sim.item_info(item.item_id)
        .is_some_and(|info| info.item_class == Some(WEAPON_ITEM_CLASS))
}
