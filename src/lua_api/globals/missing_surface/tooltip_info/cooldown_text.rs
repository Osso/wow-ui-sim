//! The time in the cooldown texts of items and toys. VERIFIED on Retail and Mists (clean room answer
//! 312, A and B). See `docs/specs/tooltip-item-use-line.md`.

use super::global_text;
use crate::client_profile::ACTIVE;
use rilua::vm::state::LuaState;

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
}
