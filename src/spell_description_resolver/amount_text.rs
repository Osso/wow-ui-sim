//! Amounts in spell texts, with the rules of the client (clean room answer 317, VERIFIED on Retail,
//! Mists and Forever; INFERRED on the other clients).
use super::{SimState, format_number};
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::global_strings::get_global_string;

const FIRST_GROUPED: i64 = 1_000;
const MILLION: i64 = 1_000_000;
/// The larger units first.
const SHORT_UNITS: [(i64, &str); 3] = [
    (1_000_000_000_000, "FOURTH_NUMBER"),
    (1_000_000_000, "THIRD_NUMBER"),
    (MILLION, "SECOND_NUMBER"),
];

/// An amount such as `$s1`: its fraction is cut from 1000 on.
pub(super) fn amount_text(sim: &SimState, value: f64) -> String {
    let whole = value.trunc() as i64;
    if whole.abs() < FIRST_GROUPED {
        return format_number(value);
    }
    if !sim.cvars.get_bool("breakUpLargeNumbers") {
        return whole.to_string();
    }
    let sign = if whole < 0 { "-" } else { "" };
    format!("{sign}{}", broken_up(whole.abs()))
}

/// The result of `${...}`, or of `${...}.N` with N decimals.
pub(super) fn expression_text(sim: &SimState, value: f64, decimals: usize) -> String {
    if value.abs() >= FIRST_GROUPED as f64 {
        amount_text(sim, value)
    } else {
        format!("{value:.decimals$}")
    }
}

/// The two limits of an amount with a spread. On Forever a setting shows the average instead.
pub(super) fn points_text(sim: &SimState, low: f64, high: f64) -> String {
    if ACTIVE == ClientProfile::WowForever && !sim.cvars.get_bool("tooltipPointsShowMinAndMax") {
        return amount_text(sim, ((low + high) / 2.0).round());
    }
    filled(
        "INT_SPELL_POINTS_SPREAD_TEMPLATE",
        &[&amount_text(sim, low), &amount_text(sim, high)],
    )
}

fn broken_up(value: i64) -> String {
    SHORT_UNITS
        .iter()
        .find(|(unit, _)| value >= *unit)
        .map_or_else(
            || grouped(value),
            |(unit, name)| short_text(value, *unit, name),
        )
}

fn grouped(value: i64) -> String {
    let separator = client_string("LARGE_NUMBER_SEPERATOR");
    let digits = value.to_string();
    let mut text = String::new();
    for (index, digit) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index).is_multiple_of(3) {
            text.push_str(separator);
        }
        text.push(digit);
    }
    text
}

/// "1.2 million": one decimal, cut, and only after a whole part of one or two digits.
fn short_text(value: i64, unit: i64, unit_name: &str) -> String {
    let whole = value / unit;
    let tenths = value % unit / (unit / 10);
    let name = client_string(unit_name);
    if whole < 100 && tenths > 0 {
        filled(
            "NATURAL_ABBREVIATION_FORMAT_SEPARATOR",
            &[&whole.to_string(), &tenths.to_string(), name],
        )
    } else {
        filled("NATURAL_ABBREVIATION_FORMAT", &[&whole.to_string(), name])
    }
}

/// The client string with its `%s` and `%lld` places filled in order.
fn filled(name: &str, values: &[&str]) -> String {
    let template = client_string(name).replace("%lld", "%s");
    values
        .iter()
        .fold(template, |text, value| text.replacen("%s", value, 1))
}

fn client_string(name: &str) -> &'static str {
    get_global_string(name).unwrap_or_else(|| panic!("the client has no string {name}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The default of the setting is off on Era and Anniversary.
    fn grouping_sim() -> SimState {
        let sim = SimState::default();
        sim.cvars.set_temporary("breakUpLargeNumbers", "1");
        sim
    }

    #[test]
    fn amounts_are_grouped_from_1000_and_short_from_a_million() {
        let sim = grouping_sim();
        for (value, text) in [
            (999.0, "999"),
            (60.9, "60.9"),
            (1_000.0, "1,000"),
            (14_000.9, "14,000"),
            (-1_234.0, "-1,234"),
            (999_999.0, "999,999"),
            (1_050_000.0, "1 million"),
            (1_234_567.0, "1.2 million"),
            (123_456_789.0, "123 million"),
            (2_500_000_000.0, "2.5 billion"),
        ] {
            assert_eq!(amount_text(&sim, value), text);
        }
    }

    #[test]
    fn the_setting_turns_grouping_and_short_text_off() {
        let sim = grouping_sim();
        sim.cvars.set_temporary("breakUpLargeNumbers", "0");
        assert_eq!(amount_text(&sim, 14_000.0), "14000");
        assert_eq!(amount_text(&sim, 1_234_567.0), "1234567");
    }

    #[test]
    fn an_expression_has_its_decimals_only_below_1000() {
        let sim = grouping_sim();
        assert_eq!(expression_text(&sim, 151.2, 0), "151");
        assert_eq!(expression_text(&sim, 2.5, 1), "2.5");
        assert_eq!(expression_text(&sim, 5.0, 1), "5.0");
        assert_eq!(expression_text(&sim, 1_234.5, 1), "1,234");
    }

    #[test]
    fn a_spread_shows_both_limits() {
        let sim = grouping_sim();
        assert_eq!(points_text(&sim, 280.0, 360.0), "280 to 360");
        assert_eq!(points_text(&sim, 5_100.0, 6_900.0), "5,100 to 6,900");
    }

    #[cfg(feature = "client-wowforever")]
    #[test]
    fn a_forever_setting_shows_the_average() {
        let sim = grouping_sim();
        sim.cvars.set_temporary("tooltipPointsShowMinAndMax", "0");
        assert_eq!(points_text(&sim, 280.0, 360.0), "320");
    }
}
