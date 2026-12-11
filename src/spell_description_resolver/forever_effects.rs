//! Camelot 70707 SpellEffect rows for starter and Paladin aura descriptions. See R88h156/R88h194.
use super::{SimState, effect::Effect};

fn effect(spell_id: u32, index: u32) -> Option<Effect> {
    Some(match (spell_id, index) {
        (1459, 1) => Effect::base(2.0),   // 70707 SpellEffect 679856
        (10157, 1) => Effect::base(31.0), // 70707 SpellEffect 688474
        (78, 1) => Effect::base(11.0),    // 679166: additive weapon damage.
        (133, 1) => Effect::scaled_by_spell_power(18.0, 0.42899999022), // 679020
        (133, 2) => Effect {
            period: Some(2.0),
            ..Effect::base(1.0)
        }, // 679021
        (331, 1) => Effect::scaled_by_spell_power(39.0, 0.42899999022), // 679574
        (585, 1) => Effect::scaled_by_spell_power(15.0, 0.42899999022), // 678981
        (686, 1) => Effect::scaled_by_spell_power(13.0, 0.48600000143), // 679275
        (1752, 1) => Effect::base(3.0),   // 680897: additive weapon damage.
        (1752, 2) => Effect::base(1.0),   // 680898: combo points.
        (5176, 1) => Effect::scaled_by_spell_power(15.0, 0.42899999022), // 683786
        // R88h269 VERIFIED (70707): Flash of Light Rank 1 first heal effect,
        // base 46 with bonus coefficient 0.42899999022; the rendered amount is
        // INFERRED via the same scaled-by-spell-power formula as Fireball.
        (19750, 1) => Effect::scaled_by_spell_power(46.0, 0.42899999022),
        // R88h271 VERIFIED (70707): Holy Shock 20473 references 25912 (damage,
        // row 703627, base 182) and 25914 (healing, row 703629, base 156),
        // both coefficient 0.429. Rendered amounts are INFERRED via the same
        // scaled-by-spell-power formula as Fireball.
        (25912, 1) => Effect::scaled_by_spell_power(182.0, 0.429),
        (25914, 1) => Effect::scaled_by_spell_power(156.0, 0.429),
        _ => return paladin_aura_effect(spell_id, index),
    })
}

fn paladin_aura_effect(spell_id: u32, index: u32) -> Option<Effect> {
    if index != 1 {
        return None;
    }
    // Same-build first-effect base points, with no scaling coefficients.
    let base = match spell_id {
        465 => 55.0,    // SpellEffect 679080
        643 => 275.0,   // SpellEffect 686403
        1032 => 505.0,  // SpellEffect 685608
        7294 => 5.0,    // SpellEffect 684603
        10290 => 160.0, // SpellEffect 689235
        10291 => 390.0, // SpellEffect 689013
        10292 => 620.0, // SpellEffect 688024
        10293 => 735.0, // SpellEffect 688025
        10298 => 8.0,   // SpellEffect 689481
        10299 => 12.0,  // SpellEffect 689482
        10300 => 16.0,  // SpellEffect 688045
        10301 => 20.0,  // SpellEffect 687971
        19746 => 35.0,  // SpellEffect 697291
        19876 => 30.0,  // SpellEffect 697294
        19888 => 30.0,  // SpellEffect 698033
        19891 => 30.0,  // SpellEffect 697556
        _ => return None,
    };
    Some(Effect::base(base))
}

pub(super) fn is_holy_shock_description(spell_id: u32) -> bool {
    spell_id == 20473
}

pub(super) fn holy_shock_description(sim: &SimState) -> String {
    let damage = amount(sim, 25912, 1).unwrap_or(182.0);
    let healing = amount(sim, 25914, 1).unwrap_or(156.0);
    format!(
        "Blasts the target with Holy energy, causing {} Holy damage to an enemy, or {} healing to an ally.",
        super::format_tooltip_value(damage),
        super::format_tooltip_value(healing)
    )
}

pub(super) fn amount(sim: &SimState, spell_id: u32, index: u32) -> Option<f64> {
    Some(effect(spell_id, index)?.amount(sim))
}

pub(super) fn periodic_total(sim: &SimState, spell_id: u32, index: u32) -> Option<f64> {
    effect(spell_id, index)?.periodic_total(sim, duration(spell_id)?)
}

pub(super) fn duration(spell_id: u32) -> Option<f64> {
    match spell_id {
        133 => Some(4.0),             // SpellMisc 314166 references SpellDuration 35.
        1459 | 10157 => Some(3600.0), // 70707 SpellMisc 314886/322306, SpellDuration 42.
        _ => None,
    }
}
