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
                .or_else(|| audit61_effect(spell_id, index))
                .or_else(|| paladin_aura_effect(spell_id, index))
                .or_else(|| cache_effect(spell_id, index));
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

// Audit-61 ranks and sweep (R88h276 corrected to Forever 70707):
// hash-matched SpellEffect/SpellMisc rows in dots/forever-fix-63.
// Bases/per-level/periods are VERIFIED-as-exported; rendered scaling
// and durations (70783 join) are INFERRED. `$s`/`$w` bind the same
// effect index per R88h276; the letter is authored per text field.
fn audit61_effect(spell_id: u32, index: u32) -> Option<Effect> {
    audit61_buff_effect(spell_id, index)
        .or_else(|| audit61_wisdom_effect(spell_id, index))
        .or_else(|| audit61_shout_effect(spell_id, index))
        .or_else(|| audit61_base_effect(spell_id, index))
        .or_else(|| audit61_extra_effect(spell_id, index))
        .or_else(|| audit61_resist_effect(spell_id, index))
        .or_else(|| audit61_item_effect(spell_id, index))
}
fn audit61_buff_effect(spell_id: u32, index: u32) -> Option<Effect> {
    Some(match (spell_id, index) {
        (1244, 1) => Effect::base(10.0),  // 679752 idx0, Misc 314791
        (1245, 1) => Effect::base(26.0),  // 680285 idx0, Misc 315266
        (2791, 1) => Effect::base(42.0),  // 679835 idx0, Misc 314867
        (10937, 1) => Effect::base(56.0), // 689460 idx0, Misc 323133
        (10938, 1) => Effect::base(70.0), // 688768 idx0, Misc 322548
        (1460, 1) => Effect::base(7.0),   // 679857 idx0, Misc 314887
        (1461, 1) => Effect::base(15.0),  // 680341 idx0, Misc 315314
        (10156, 1) => Effect::base(22.0), // 688049 idx0, Misc 321950
        (21562, 1) => Effect::base(56.0), // 697664 idx0, Misc 329862
        (23028, 1) => Effect::base(31.0), // 700419 idx0, Misc 332051
        // Per-level growth is a separate VERIFIED field (R88h276);
        _ => return None,
    })
}
fn audit61_wisdom_effect(spell_id: u32, index: u32) -> Option<Effect> {
    Some(match (spell_id, index) {
        (19742, 1) => Effect {
            period: Some(5.0),
            ..Effect::base(12.0)
        }, // 697650 idx0, aura period 5000 ms, Misc 329851
        (19850, 1) => Effect {
            period: Some(5.0),
            ..Effect::base(18.0)
        }, // 697591 idx0, Misc 329802
        (25290, 1) => Effect {
            period: Some(5.0),
            ..Effect::base(40.0)
        }, // 702399 idx0, Misc 333613
        (25894, 1) => Effect {
            period: Some(5.0),
            ..Effect::base(36.0)
        }, // 703996 idx0, Misc 334876
        (25918, 1) => Effect {
            period: Some(5.0),
            ..Effect::base(40.0)
        }, // 702420 idx0, Misc 333631
        _ => return None,
    })
}

fn audit61_shout_effect(spell_id: u32, index: u32) -> Option<Effect> {
    Some(match (spell_id, index) {
        // rendering it per player level is INFERRED.
        (5242, 1) => Effect::per_level(21.0, 0.3), // 683198, RPL 0.30000001192
        (11549, 1) => Effect::per_level(51.0, 0.6), // 688665, Misc 322461
        (11550, 1) => Effect::per_level(78.0, 0.6), // 689577, Misc 323233
        (11551, 1) => Effect::per_level(111.0, 0.6), // 689517, Misc 323182
        (25289, 1) => Effect::per_level(139.0, 0.6), // 702382, Misc 333599
        _ => return None,
    })
}

fn audit61_base_effect(spell_id: u32, index: u32) -> Option<Effect> {
    Some(match (spell_id, index) {
        (467, 1) => Effect::base(3.0),     // 678994 idx0, Misc 314143
        (782, 1) => Effect::base(6.0),     // 679377 idx0, Misc 314469
        (1126, 1) => Effect::base(34.0),   // 680770 idx0, Misc 315710
        (5232, 1) => Effect::base(88.0),   // 683754 idx0, Misc 318352
        (5234, 1) => Effect::base(203.0),  // 684205 idx0, Misc 318743
        (6756, 1) => Effect::base(142.0),  // 684910 idx0, Misc 319344
        (8907, 1) => Effect::base(263.0),  // 687941 idx0, Misc 321867
        (9884, 1) => Effect::base(324.0),  // 688189 idx0, Misc 322069
        (9885, 1) => Effect::base(385.0),  // 688485 idx0, Misc 322313
        (21849, 1) => Effect::base(324.0), // 699597 idx0, Misc 331410
        (21850, 1) => Effect::base(385.0), // 698280 idx0, Misc 330354
        (976, 1) => Effect::base(30.0),    // 680197 idx0, Misc 315188
        (10957, 1) => Effect::base(45.0),  // 687826 idx0, Misc 321771
        (10958, 1) => Effect::base(60.0),  // 688001 idx0, Misc 321912
        (1038, 1) => Effect::base(-30.0),  // 680458 idx0 base -30, Misc 315424
        (25895, 1) => Effect::base(-30.0), // 702955 idx0, Misc 334046
        (20217, 1) => Effect::base(10.0),  // 696790 idx0, Misc 329147
        _ => return None,
    })
}

fn audit61_resist_effect(spell_id: u32, index: u32) -> Option<Effect> {
    Some(match (spell_id, index) {
        (25898, 1) => Effect::base(10.0),  // 702574 idx0, Misc 333748
        (19977, 1) => Effect::base(210.0), // 696370 idx0, Misc 328816
        (19978, 1) => Effect::base(300.0), // 697371 idx0, Misc 329633
        (19979, 1) => Effect::base(400.0), // 696709 idx0, Misc 329086
        (25890, 1) => Effect::base(400.0), // 703951 idx0, Misc 334838
        (24705, 1) => Effect::base(25.0),  // 701836 idx0, Misc 333166
        (25890, 2) => Effect::base(115.0), // 703952 idx1
        (24705, 2) => Effect::base(25.0),  // 701837 idx1
        _ => return None,
    })
}

fn audit61_extra_effect(spell_id: u32, index: u32) -> Option<Effect> {
    Some(match (spell_id, index) {
        (5232, 2) => Effect::base(3.0),    // 683755 idx1
        (5234, 2) => Effect::base(8.0),    // 684206 idx1
        (5234, 3) => Effect::base(7.0),    // 684207 idx2
        (6756, 2) => Effect::base(5.0),    // 684911 idx1
        (8907, 2) => Effect::base(11.0),   // 687942 idx1
        (8907, 3) => Effect::base(14.0),   // 687943 idx2
        (9884, 2) => Effect::base(14.0),   // 688190 idx1
        (9884, 3) => Effect::base(20.0),   // 688191 idx2
        (9885, 2) => Effect::base(16.0),   // 688486 idx1
        (9885, 3) => Effect::base(27.0),   // 688487 idx2
        (21849, 2) => Effect::base(14.0),  // 699598 idx1
        (21849, 3) => Effect::base(20.0),  // 699599 idx2
        (21850, 2) => Effect::base(16.0),  // 698281 idx1
        (21850, 3) => Effect::base(27.0),  // 698282 idx2
        (19977, 2) => Effect::base(60.0),  // 696371 idx1
        (19978, 2) => Effect::base(85.0),  // 697372 idx1
        (19979, 2) => Effect::base(115.0), // 696710 idx1
        _ => return None,
    })
}

fn audit61_item_effect(spell_id: u32, index: u32) -> Option<Effect> {
    Some(match (spell_id, index) {
        // Item spells (70707 VERIFIED rows). Food 433/435: period
        // field is 0 (VERIFIED, R88h279); the 5 s divisor below is
        // the single modeled INFERRED rule (Drink divisor, Food 434
        // precedent) — no verified native zero-period policy exists.
        (433, 1) => Effect {
            period: Some(5.0),
            ..Effect::base(17.0)
        }, // 679026 idx0, Misc 314169
        (435, 1) => Effect {
            period: Some(5.0),
            ..Effect::base(115.0)
        }, // 679367 idx0, Misc 314459
        (440, 1) => Effect::base(160.0), // 679188 idx0, Misc 314301
        (441, 1) => Effect::base(320.0), // 679189 idx0, Misc 314302
        (1248384, 2) => Effect::base(3.0), // 1251279, not the triggered spell's 1251341.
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

/// Default index-0 effect read from the selected Forever cache
/// (`1.60.1.70685`, SHA-256 `baafb936…`). Base, per-level growth and period
/// are VERIFIED as exported; rendering them is INFERRED (preview.tsv).
/// Rows carrying a nonzero bonus coefficient (`Coefficient`,
/// `EffectBonusCoefficient`, or `BonusCoefficientFromAP`) need scaling
/// this resolver does not model, so they stay unresolved rather than
/// misrender. The radius path is untouched: `EffectRadiusIndex_0` is
/// not decoded.
fn cache_effect(spell_id: u32, index: u32) -> Option<Effect> {
    if index != 1 || !CACHE_SPELLS.contains(&spell_id) {
        return None;
    }
    let row = crate::forever_spell_runtime::effect_row(spell_id)?;
    if row.coefficient != 0.0
        || row.bonus_coefficient != 0.0
        || row.bonus_coefficient_from_ap != 0.0
    {
        return None;
    }
    Some(Effect {
        base: row.base,
        points_per_level: row.points_per_level,
        period: (row.period_ms > 0).then_some(row.period_ms as f64 / 1000.0),
        ..Effect::base(row.base)
    })
}

// Selected 70685 rows checked against 70707. Duration lookup is independent
// of amount scaling: Greater Might has a known duration but an unmodeled bonus.
const CACHE_SPELLS: &[u32] = &[
    // Water Breathing, Unending Breath, Greater Might, Prayers, Cenarion Favor.
    131, 5697, 25782, 25916, 27681, 27683, 30754,
    // Thorns, Battle Shout, Divine Spirit, Blessings and Prayer of Fortitude.
    467, 782, 1075, 8914, 9756, 9910, 5242, 6673, 6192, 11549, 11550, 11551, 25289, 14752, 14818,
    14819, 27841, 19740, 19834, 19835, 19836, 19837, 19838, 25291, 19742, 19850, 19852, 19853,
    19854, 25290, 21562, 21564,
];

pub(super) fn is_holy_shock_description(spell_id: u32) -> bool {
    spell_id == 20473
}

pub(super) fn is_modeled_description(spell_id: u32) -> bool {
    matches!(spell_id, 116 | 433 | 434 | 435 | 439 | 440 | 441 | 589)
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
        433 => format!(
            "Restores {} health over 18 sec. Must remain seated while eating.",
            super::format_tooltip_value(spell_periodic_total(sim, spell_id, 1))
        ),
        434 => format!(
            "Restores {} health over 21 sec. Must remain seated while eating.",
            super::format_tooltip_value(spell_periodic_total(sim, spell_id, 1))
        ),
        435 => format!(
            "Restores {} health over 24 sec. Must remain seated while eating.",
            super::format_tooltip_value(spell_periodic_total(sim, spell_id, 1))
        ),
        439 => format!(
            "Restores {} health.",
            super::format_tooltip_value(amount(1))
        ),
        440 => format!(
            "Restores {} health.",
            super::format_tooltip_value(amount(1))
        ),
        441 => format!(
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

/// Evidenced aura tick interval in seconds, for the Forever `$t` token.
/// (Food totals instead use the explicit INFERRED 5 s divisor above;
/// R88h279: native zero-period behavior is UNKNOWN.)
/// Wisdom rows store 5000 ms (VERIFIED); presenting it in seconds is
/// INFERRED (R88h276, /1000). `None` drops the token on Forever.
pub(super) fn tick_period(spell_id: u32, index: u32) -> Option<f64> {
    effect(spell_id, index)?.period
}

/// `$d` uses the current spell. `$1248422d` uses the referenced buff.
pub(super) fn is_duration_token(current: u32, token: &str) -> bool {
    let Some(prefix) = token.strip_suffix('d') else {
        return false;
    };
    let id = if prefix.is_empty() {
        Some(current)
    } else {
        prefix.parse().ok()
    };
    id.and_then(duration).is_some()
}

pub(super) fn duration(spell_id: u32) -> Option<f64> {
    // Seconds join Camelot DurationIndex (hash-matched SpellMisc) to the
    // Retail 70783 SpellDuration table — INFERRED for Forever, not a
    // Forever table (revised R88h273 provenance). Index 28 = 5000 ms.
    match spell_id {
        116 => Some(5.0),              // SpellMisc 314147, DurationIndex 28.
        133 => Some(4.0),              // SpellMisc 314166 references SpellDuration 35.
        430 | 433 | 589 => Some(18.0), // DurationIndex 85 (Misc 314456/314169/314213).
        434 => Some(21.0),             // DurationIndex 86 (Misc 320493).
        435 => Some(24.0),             // DurationIndex 106 (Misc 314459).
        467 | 782 | 976 | 10957 | 10958 => Some(600.0), // DurationIndex 6.
        5242 | 11549 | 11550 | 11551 | 25289 => Some(180.0), // DurationIndex 25.
        24705 => Some(7200.0),         // DurationIndex 367 (Misc 333166).
        1248422 => Some(900.0),        // DurationIndex 347 (Misc 802562).
        1243 | 1459 | 10157 => Some(3600.0), // DurationIndex 42.
        1244 | 1245 | 1460 | 1461 | 2791 | 10156 | 1038 | 1126 | 21562 | 23028 | 19742 | 19850
        | 19977 | 19978 | 19979 | 20217 | 21849 | 21850 | 25290 | 25890 | 25894 | 25895 | 25898
        | 25918 | 5232 | 5234 | 6756 | 8907 | 9884 | 9885 | 10937 | 10938 => {
            Some(3600.0) // DurationIndex 42 (audit-61 sweep; Misc rows in audit61_effect).
        }
        _ => cache_duration(spell_id),
    }
}

/// Seconds joined to Retail 70783 `SpellDuration` (INFERRED for Forever).
/// Index 21 has negative duration; Cenarion Favor has no `$d` token.
fn cache_duration(spell_id: u32) -> Option<f64> {
    if !CACHE_SPELLS.contains(&spell_id) {
        return None;
    }
    match crate::forever_spell_runtime::effect_row(spell_id)?.duration_index {
        6 => Some(600.0),
        25 => Some(180.0),
        40 => Some(1200.0),
        42 => Some(3600.0),
        _ => None,
    }
}
