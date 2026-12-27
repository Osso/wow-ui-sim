//! Retail 70783 SpellEffect, SpellMisc and SpellDuration rows (R88h154).
use super::SimState;
use serde::Deserialize;
use std::{collections::HashMap, sync::LazyLock};

#[derive(Deserialize)]
struct ComparisonEffect {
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
    // VERIFIED (R88h270/R88h253): radius index 23 is 40 yards (max 40).
    if (spell_id, index) == (183435, 1) || (spell_id, index) == (465, 1) {
        return Some(40.0);
    }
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

pub(super) fn duration(spell_id: u32) -> Option<f64> {
    // VERIFIED (R88h270): SpellMisc DurationIndex -> SpellDuration seconds.
    match spell_id {
        356995 | 370898 => Some(3.0),                   // SpellDuration row 27
        207771 => Some(12.0),                           // SpellDuration row 29
        498 | 205708 => Some(8.0),                      // Misc row 31
        45438 | 190319 => Some(10.0),                   // Misc row 1
        41425 | 195181 | 392503 | 404996 => Some(30.0), // Misc row 9
        183435 => Some(1.0),                            // Misc row 36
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
