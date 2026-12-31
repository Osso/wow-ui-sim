//! The time in the cooldown texts of tooltips. VERIFIED on Retail and Mists (clean room answer 312).
//! Items and toys have two units (A and B, `docs/specs/tooltip-item-use-line.md`). Spells have one
//! unit with its own global string (C and D, `docs/specs/tooltip-spell-composition.md`).

use super::builders::format_text;
use super::item_detail_lines::required_text;
use super::{format_global_numeric, global_text};
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::methods::create_string;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

const SECONDS: &str = "SECONDS_ABBR";
/// Milliseconds of each unit, and the global string of its text.
const UNITS: [(u64, &str); 4] = [
    (86_400_000, "DAYS_ABBR"),
    (3_600_000, "HOURS_ABBR"),
    (60_000, "MINUTES_ABBR"),
    (1_000, SECONDS),
];

/// The global string `format` with the time in the place of `%s`.
pub(super) fn cooldown_text(
    state: &mut LuaState,
    format: &str,
    milliseconds: u64,
) -> Option<String> {
    // INFERRED: PTR and Forever do as Retail, the original clients as Mists.
    let shows_cut_seconds = ACTIVE.shares_retail_12_api();
    let mut parts = Vec::new();
    for (count, unit) in cooldown_units(milliseconds, shows_cut_seconds) {
        parts.push(global_text(state, unit)?.replacen("%d", &count.to_string(), 1));
    }
    let time = parts.join(&global_text(state, "TIME_UNIT_DELIMITER")?);
    Some(global_text(state, format)?.replacen("%s", &time, 1))
}

/// The seconds of each unit of a spell text, and the end of the name of its global string.
const SPELL_UNITS: [(u32, &str); 4] = [
    (86_400, "_DAYS"),
    (3_600, "_HOURS"),
    (60, "_MIN"),
    (1, "_SEC"),
];

/// The full cooldown of a spell in one decimal unit; none without a cooldown. `name` is the global
/// string without its unit.
pub(super) fn total_time_text(
    state: &mut LuaState,
    name: &str,
    seconds: f64,
) -> LuaResult<Option<String>> {
    if seconds <= 0.0 {
        return Ok(None);
    }
    // VERIFIED: the stock `GlobalStrings.lua` of Wrath has this text only in seconds and minutes.
    let has_long_units = ACTIVE != ClientProfile::Wrath;
    let (size, unit) = total_time_unit(seconds, has_long_units);
    let count = seconds / f64::from(size);
    format_global_numeric(state, &format!("{name}{unit}"), count).map(Some)
}

/// The largest unit that fits in the time, or seconds. INFERRED: without the long units, minutes
/// show the longer times.
fn total_time_unit(seconds: f64, has_long_units: bool) -> (u32, &'static str) {
    let units = if has_long_units {
        &SPELL_UNITS[..]
    } else {
        &SPELL_UNITS[2..]
    };
    let largest = units.iter().find(|(size, _)| seconds >= f64::from(*size));
    *largest.unwrap_or(&SPELL_UNITS[3])
}

/// The time that is left for a spell in one whole unit, rounded up.
pub(super) fn time_left_text(state: &mut LuaState, name: &str, seconds: f64) -> LuaResult<String> {
    let (count, unit) = time_left_unit(seconds, client_limits());
    format_global_numeric(state, &format!("{name}{unit}"), f64::from(count))
}

/// The temporary enchantment `name` with the time that is left. VERIFIED (clean room answer 627): the
/// unit follows the rule of `time_left_text`.
pub(super) fn enchant_time_text(
    state: &mut LuaState,
    name: &str,
    seconds: f64,
) -> LuaResult<String> {
    let (count, unit) = time_left_unit(seconds, client_limits());
    let format = required_text(state, &format!("ITEM_ENCHANT_TIME_LEFT{unit}"))?;
    let name = create_string(state, name);
    format_text(state, &format, &[name, Val::Num(f64::from(count))])
}

/// INFERRED: PTR and Forever do as Retail, the original clients as Mists.
fn client_limits() -> UnitLimits {
    if ACTIVE.shares_retail_12_api() {
        RETAIL_LIMITS
    } else {
        MISTS_LIMITS
    }
}

/// The last whole second that shows as hours, as minutes and as seconds.
type UnitLimits = [u32; 3];
const RETAIL_LIMITS: UnitLimits = [129_600, 5_400, 90];
const MISTS_LIMITS: UnitLimits = [82_800, 3_540, 59];

fn time_left_unit(seconds: f64, limits: UnitLimits) -> (u32, &'static str) {
    /// The clients count in whole milliseconds.
    const MILLISECONDS: f64 = 1000.0;

    let seconds = ((seconds * MILLISECONDS).round() / MILLISECONDS).ceil() as u32;
    let index = limits.iter().filter(|&&limit| seconds <= limit).count();
    let (size, unit) = SPELL_UNITS[index];
    (seconds.div_ceil(size), unit)
}

/// The two largest units that are not 0; the rest is cut off. `shows_cut_seconds`: a single larger
/// unit gets 0 seconds if a part of a second is left.
fn cooldown_units(milliseconds: u64, shows_cut_seconds: bool) -> Vec<(u64, &'static str)> {
    let mut units = Vec::new();
    let mut rest = milliseconds;
    for (size, unit) in UNITS {
        if rest >= size {
            units.push((rest / size, unit));
        }
        rest %= size;
    }
    let is_one_larger_unit = matches!(units[..], [(_, unit)] if unit != SECONDS);
    if units.is_empty() || (shows_cut_seconds && rest > 0 && is_one_larger_unit) {
        units.push((0, SECONDS));
    }
    units.truncate(2);
    units
}

#[cfg(test)]
mod tests {
    use super::*;

    const DAYS: &str = "DAYS_ABBR";
    const HOURS: &str = "HOURS_ABBR";
    const MINUTES: &str = "MINUTES_ABBR";

    #[test]
    fn a_time_has_its_two_largest_units() {
        let cases: [(u64, &[(u64, &str)]); 8] = [
            (400, &[(0, SECONDS)]),
            (1_500, &[(1, SECONDS)]),
            (45_000, &[(45, SECONDS)]),
            (60_000, &[(1, MINUTES)]),
            (90_000, &[(1, MINUTES), (30, SECONDS)]),
            (3_630_000, &[(1, HOURS), (30, SECONDS)]),
            (129_600_000, &[(1, DAYS), (12, HOURS)]),
            (129_661_000, &[(1, DAYS), (12, HOURS)]),
        ];
        for (milliseconds, units) in cases {
            for shows_cut_seconds in [true, false] {
                assert_eq!(cooldown_units(milliseconds, shows_cut_seconds), units);
            }
        }
    }

    #[test]
    fn only_retail_shows_zero_seconds_after_a_larger_unit() {
        let retail = [(1, MINUTES), (0, SECONDS)];
        assert_eq!(cooldown_units(60_400, true), retail);
        assert_eq!(cooldown_units(60_400, false), [(1, MINUTES)]);
    }

    #[test]
    fn the_time_left_of_a_spell_has_one_whole_unit_rounded_up() {
        let cases = [
            (0.4, (1, "_SEC"), (1, "_SEC")),
            (59.0, (59, "_SEC"), (59, "_SEC")),
            (60.0, (60, "_SEC"), (1, "_MIN")),
            (89.4, (90, "_SEC"), (2, "_MIN")),
            (90.1, (2, "_MIN"), (2, "_MIN")),
            (3_540.0, (59, "_MIN"), (59, "_MIN")),
            (3_600.0, (60, "_MIN"), (1, "_HOURS")),
            (5_400.0, (90, "_MIN"), (2, "_HOURS")),
            (86_400.0, (24, "_HOURS"), (1, "_DAYS")),
            (129_600.0, (36, "_HOURS"), (2, "_DAYS")),
            (129_600.5, (2, "_DAYS"), (2, "_DAYS")),
        ];
        for (seconds, retail, mists) in cases {
            assert_eq!(time_left_unit(seconds, RETAIL_LIMITS), retail, "{seconds}");
            assert_eq!(time_left_unit(seconds, MISTS_LIMITS), mists, "{seconds}");
        }
    }

    #[test]
    fn the_full_cooldown_of_a_spell_uses_the_largest_unit_that_fits() {
        let cases = [
            (0.5, "_SEC", "_SEC"),
            (59.9, "_SEC", "_SEC"),
            (60.0, "_MIN", "_MIN"),
            (3_599.0, "_MIN", "_MIN"),
            (3_600.0, "_HOURS", "_MIN"),
            (86_400.0, "_DAYS", "_MIN"),
        ];
        for (seconds, unit, wrath) in cases {
            assert_eq!(total_time_unit(seconds, true).1, unit, "{seconds}");
            assert_eq!(total_time_unit(seconds, false).1, wrath, "{seconds}");
        }
    }
}
