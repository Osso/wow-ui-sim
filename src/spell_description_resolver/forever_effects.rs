//! Durations of the starter spells and the Paladin auras of Forever. The amounts are in
//! `data/item_effect_texts/wowforever-amounts.tsv`.

// Selected 70685 rows checked against 70707.
const CACHE_SPELLS: &[u32] = &[
    // Water Breathing, Unending Breath, Greater Might, Prayers, Cenarion Favor.
    131, 5697, 25782, 25916, 27681, 27683, 30754,
    // Thorns, Battle Shout, Divine Spirit, Blessings and Prayer of Fortitude.
    467, 782, 1075, 8914, 9756, 9910, 5242, 6673, 6192, 11549, 11550, 11551, 25289, 14752, 14818,
    14819, 27841, 19740, 19834, 19835, 19836, 19837, 19838, 25291, 19742, 19850, 19852, 19853,
    19854, 25290, 21562, 21564,
];

/// `$d` uses the current spell. `$1248422d` uses the referenced buff.
pub(super) fn is_duration_token(current: u32, token: &str) -> bool {
    let (reference, digits) = super::parse_number_prefix(token);
    token[digits..].starts_with('d') && duration(super::token_spell(current, reference)).is_some()
}

pub(super) fn duration(spell_id: u32) -> Option<f64> {
    // Seconds join Camelot DurationIndex (hash-matched SpellMisc) to the
    // Retail 70783 SpellDuration table — INFERRED for Forever, not a
    // Forever table (revised R88h273 provenance). Index 28 = 5000 ms.
    match spell_id {
        116 => Some(5.0),        // SpellMisc 314147, DurationIndex 28.
        133 => Some(4.0),        // SpellMisc 314166 references SpellDuration 35.
        430 | 589 => Some(18.0), // DurationIndex 85 (Misc 314456/314213).
        467 | 782 | 976 | 10957 | 10958 => Some(600.0), // DurationIndex 6.
        5242 | 11549 | 11550 | 11551 | 25289 => Some(180.0), // DurationIndex 25.
        24705 => Some(7200.0),   // DurationIndex 367 (Misc 333166).
        1248422 => Some(900.0),  // DurationIndex 347 (Misc 802562).
        1243 | 1459 | 10157 => Some(3600.0), // DurationIndex 42.
        1244 | 1245 | 1460 | 1461 | 2791 | 10156 | 1038 | 1126 | 21562 | 23028 | 19742 | 19850
        | 19977 | 19978 | 19979 | 20217 | 21849 | 21850 | 25290 | 25890 | 25894 | 25895 | 25898
        | 25918 | 5232 | 5234 | 6756 | 8907 | 9884 | 9885 | 10937 | 10938 => {
            Some(3600.0) // DurationIndex 42 (audit-61 sweep).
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
    match crate::forever_spell_runtime::duration_index(spell_id)? {
        6 => Some(600.0),
        25 => Some(180.0),
        40 => Some(1200.0),
        42 => Some(3600.0),
        _ => None,
    }
}
