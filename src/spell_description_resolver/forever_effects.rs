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
        // R88h269 VERIFIED base 46/coef 0.42899999022; rendering INFERRED.
        (19750, 1) => Effect::scaled_by_spell_power(46.0, 0.42899999022),
        // R88h271 VERIFIED bases 182/156, coef 0.429; rendering INFERRED.
        (25912, 1) => Effect::scaled_by_spell_power(182.0, 0.429),
        (25914, 1) => Effect::scaled_by_spell_power(156.0, 0.429),
        _ => {
            return audit60_effect(spell_id, index)
                .or_else(|| paladin_aura_effect(spell_id, index));
        }
    })
}

// Camelot 70707 SpellEffect rows (hash-matched per revised R88h273;
// source member forever-fix-3/db2/SpellEffect.csv in
// dots/forever-fix-3.tar.zst). Rendered scaling is INFERRED via the
// Fireball formula.
fn audit60_effect(spell_id: u32, index: u32) -> Option<Effect> {
    Some(match (spell_id, index) {
        (116, 1) => Effect::base(40.0), // 679000 idx0 slow, Misc 314147
        (116, 2) => Effect::scaled_by_spell_power(19.0, 0.40700000525), // 679001
        (589, 1) => Effect {
            period: Some(3.0),
            ..Effect::scaled_by_spell_power(5.0, 0.20000000298)
        }, // 679085 idx0, Misc 314213
        (1243, 1) => Effect::base(4.0), // 680205 idx0, Misc 315196
        (430, 1) => Effect {
            period: Some(5.0),
            ..Effect::base(42.0)
        }, // 679364 idx0, Misc 314456
        (434, 1) => Effect {
            period: Some(5.0),
            ..Effect::base(58.0)
        }, // 686231 idx0, Misc 320493
        (439, 1) => Effect::base(80.0), // 679187 idx0, Misc 314300
        (6262, 1) => Effect::base(120.0), // 683069 idx0, Misc 317770
        _ => return None,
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

pub(super) fn is_modeled_description(spell_id: u32) -> bool {
    matches!(spell_id, 116 | 434 | 439 | 589)
}

/// Drink's VERIFIED-as-exported 70707 Spell template (subset export,
/// revised R88h273 Q4). The shared expression resolver evaluates
/// `${($s1/5)*$d}` against the modeled effect amount and duration;
/// no tick count or English is duplicated here.
pub(super) const DRINK_TEMPLATE: &str =
    "Restores ${($s1/5)*$d} mana over $d.  Must remain seated while drinking.";

pub(super) fn modeled_description(sim: &SimState, spell_id: u32) -> String {
    let amount = |index| amount(sim, spell_id, index).unwrap_or(0.0);
    match spell_id {
        // Clauses follow the exported 70707 Spell templates (subset
        // export, VERIFIED-as-exported per revised R88h273). Frostbolt's
        // native template is min-to-max via $<frostdamage> (R88h273 Q1);
        // the single value here is simulator wording, not a native claim.
        // Values/durations follow the effect rows above (INFERRED rendering).
        116 => format!(
            "Launches a bolt of frost at the enemy, causing {} Frost damage and slowing movement speed by {}% for 5 sec.",
            super::format_tooltip_value(amount(2)),
            super::format_tooltip_value(amount(1))
        ),
        434 => format!(
            "Restores {} health over 21 sec. Must remain seated while eating.",
            super::format_tooltip_value(spell_periodic_total(sim, spell_id, 1))
        ),
        439 => format!(
            "Restores {} health.",
            super::format_tooltip_value(amount(1))
        ),
        589 => format!(
            "A word of darkness that causes {} Shadow damage over 18 sec.",
            super::format_tooltip_value(spell_periodic_total(sim, spell_id, 1))
        ),
        _ => String::new(),
    }
}

fn spell_periodic_total(sim: &SimState, spell_id: u32, index: u32) -> f64 {
    periodic_total(sim, spell_id, index)
        .unwrap_or_else(|| amount(sim, spell_id, index).unwrap_or(0.0))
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
    // Seconds join Camelot DurationIndex (hash-matched SpellMisc) to the
    // Retail 70783 SpellDuration table — INFERRED for Forever, not a
    // Forever table (revised R88h273 provenance). Index 28 = 5000 ms.
    match spell_id {
        116 => Some(5.0),                    // SpellMisc 314147, DurationIndex 28.
        133 => Some(4.0),                    // SpellMisc 314166 references SpellDuration 35.
        430 | 589 => Some(18.0),             // DurationIndex 85 (Misc 314456/314213).
        434 => Some(21.0),                   // DurationIndex 86 (Misc 320493).
        1243 | 1459 | 10157 => Some(3600.0), // DurationIndex 42.
        _ => None,
    }
}
