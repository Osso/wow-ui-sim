//! Retail 70783 SpellEffect, SpellMisc and SpellDuration rows (R88h154).
use serde::Deserialize;
use std::{collections::HashMap, sync::LazyLock};

#[derive(Deserialize)]
struct ComparisonSpell {
    aura_description: Option<String>,
}

#[derive(Deserialize)]
struct ComparisonCatalog {
    spells: HashMap<u32, ComparisonSpell>,
}

// INFERRED (R88h253): identical retained 70448 and 70961 rows bracket 70783.
// Live amounts and current effect links are UNKNOWN.
static COMPARISON: LazyLock<ComparisonCatalog> = LazyLock::new(|| {
    serde_json::from_str(include_str!(
        "../../data/spell-catalog/retail-aura-description-comparison.json"
    ))
    .expect("valid retained Retail comparison data")
});

pub(super) fn aura_description(spell_id: u32) -> Option<&'static str> {
    COMPARISON
        .spells
        .get(&spell_id)?
        .aura_description
        .as_deref()
}

pub(super) const FROST_STRIKE_VARIABLES: &[(&str, &str)] = &[
    // SpellXDescriptionVariables 879 links Frost Strike to SpellDescriptionVariables 609.
    ("2hDamage", "$325464s1"),
    ("dualWieldDamage", "$222026s1+$66196s1"),
];
