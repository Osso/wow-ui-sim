//! Numbers in texts, with the rules of the client (clean room answers 317 and 319, VERIFIED on Retail,
//! Mists and Forever; INFERRED on Era and Anniversary). Wrath has no `breakUpLargeNumbers`, so its
//! numbers have plain digits (INFERRED).
use super::SimState;
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::global_strings::get_global_string;

const FIRST_GROUPED: f64 = 1_000.0;
const MILLION: i64 = 1_000_000;
/// The larger units first.
const SHORT_UNITS: [(i64, &str); 3] = [
    (1_000_000_000_000, "FOURTH_NUMBER"),
    (1_000_000_000, "THIRD_NUMBER"),
    (MILLION, "SECOND_NUMBER"),
];

/// An amount such as `$s1`: always a whole number, without its sign (VERIFIED, answer 320).
pub(crate) fn amount_text(sim: &SimState, value: f64) -> String {
    integer_text(sim, whole(value.abs()))
}

/// Cut, but less than 0.001 below a whole number gives that number.
fn whole(value: f64) -> i64 {
    let value = value as f32;
    let above = value.ceil();
    let whole = if above - value < 0.001 {
        above
    } else {
        value.trunc()
    };
    whole as i64
}

/// The form of amounts, and of `BreakUpLargeNumbers(value, true)`.
fn integer_text(sim: &SimState, value: i64) -> String {
    if !groups_digits(sim) {
        return value.to_string();
    }
    SHORT_UNITS
        .iter()
        .find(|(unit, _)| value >= *unit)
        .map_or_else(
            || grouped(value),
            |(unit, name)| short_text(value, *unit, name),
        )
}

/// The amount of an item stat line, with its sign: groups of digits from 1000 and no "million"
/// (clean-room answer 369, 5: VERIFIED on Mists, Retail and Forever).
pub fn stat_amount_text(sim: &SimState, amount: i32) -> String {
    let sign = if amount < 0 { '-' } else { '+' };
    let size = i64::from(amount).abs();
    if groups_digits(sim) {
        format!("{sign}{}", grouped(size))
    } else {
        format!("{sign}{size}")
    }
}

/// `BreakUpLargeNumbers(value, natural)`.
#[cfg(not(feature = "client-wrath"))]
pub fn large_number_text(sim: &SimState, value: f64, natural: bool) -> String {
    if natural {
        return integer_text(sim, value.trunc() as i64);
    }
    if !groups_digits(sim) {
        // The client loses the minus sign here.
        return with_one_decimal(value.abs());
    }
    if value.abs() >= FIRST_GROUPED {
        grouped(value.trunc() as i64)
    } else {
        with_one_decimal(value)
    }
}

#[cfg(not(feature = "client-wrath"))]
fn with_one_decimal(value: f64) -> String {
    if value.fract() == 0.0 {
        (value as i64).to_string()
    } else {
        format!("{value:.1}")
    }
}

/// Wrath has no such CVar and no string for a separator, also when an addon registers the name.
fn groups_digits(sim: &SimState) -> bool {
    ACTIVE != ClientProfile::Wrath && sim.cvars.get_bool("breakUpLargeNumbers")
}

/// The result of `${...}`, or of `${...}.N` with N decimals. 999.7 gives "1000". A negative result
/// has its sign and no groups (VERIFIED, answer 320).
pub fn expression_text(sim: &SimState, value: f64, decimals: usize) -> String {
    if value >= FIRST_GROUPED {
        integer_text(sim, value.trunc() as i64)
    } else {
        format!("{value:.decimals$}")
    }
}

/// `$t`: one decimal if the time is not whole in its largest unit, so 90 seconds give "90.0".
pub fn period_text(seconds: f64) -> String {
    let unit = [86_400.0, 3_600.0, 60.0]
        .into_iter()
        .find(|unit| seconds >= *unit)
        .unwrap_or(1.0);
    let decimals = usize::from((seconds / unit).fract() >= 0.01);
    format!("{seconds:.decimals$}")
}

/// The two limits of an amount with a spread, or their average.
pub fn points_text(sim: &SimState, low: f64, high: f64) -> String {
    if shows_average(sim) {
        return amount_text(sim, (low + high) / 2.0);
    }
    filled(
        "INT_SPELL_POINTS_SPREAD_TEMPLATE",
        &[&amount_text(sim, low), &amount_text(sim, high)],
    )
}

/// VERIFIED (answer 360, c and d2): Retail shows the average and Mists both limits. On Forever and PTR a
/// setting selects it; its default is on for Forever and off for PTR.
fn shows_average(sim: &SimState) -> bool {
    match ACTIVE {
        ClientProfile::Retail => true,
        ClientProfile::WowForever | ClientProfile::Ptr => {
            !sim.cvars.get_bool("tooltipPointsShowMinAndMax")
        }
        _ => false,
    }
}

/// A whole number without an abbreviation (VERIFIED for a spell cost, answer 321, B1).
pub fn plain_integer_text(sim: &SimState, value: i32) -> String {
    if groups_digits(sim) {
        grouped(i64::from(value))
    } else {
        value.to_string()
    }
}

/// The limits of `$s`, `$m`, `$M`, `$o` or `$S` after their factor. VERIFIED (answers 320, 323): `$s`
/// moves a maximum that is not whole up to the next whole number, and then all numbers are cut.
/// `$S` shows such an average with one decimal. `tools/gen_item_effect_texts.py` has the same rules
/// for the amounts that do not depend on a level.
pub fn limits_text(sim: &SimState, letter: char, low: f32, high: f32) -> String {
    let average = f64::from(low + high) / 2.0;
    if letter == 'S' && !(is_whole(low) && is_whole(high)) && average.abs() < FIRST_GROUPED {
        return format!("{:.1}", average.abs());
    }
    if low == high {
        return amount_text(sim, low.into());
    }
    let high = if letter == 's' && !is_whole(high) {
        high.ceil()
    } else {
        high
    };
    points_text(sim, low.into(), high.into())
}

fn is_whole(value: f32) -> bool {
    (value - value.round()).abs() < 0.001
}

/// Groups of three digits, with the sign.
fn grouped(value: i64) -> String {
    let separator = client_string("LARGE_NUMBER_SEPERATOR");
    let digits = value.unsigned_abs().to_string();
    let mut text = String::from(if value < 0 { "-" } else { "" });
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

/// The client string with its places filled in order. The numbers of the places (`%1$d`) are 1, 2 and so on.
pub fn filled(name: &str, values: &[&str]) -> String {
    let text = ["%1$", "%2$"]
        .iter()
        .fold(client_string(name).to_owned(), |text, place| {
            text.replace(place, "%")
        });
    let template = ["%lld", "%d", "%c", "%.1f", "%g"]
        .iter()
        .fold(text, |text, place| text.replace(place, "%s"));
    values
        .iter()
        .fold(template, |text, value| text.replacen("%s", value, 1))
        .replace("%%", "%")
}

pub fn client_string(name: &str) -> &'static str {
    get_global_string(name).unwrap_or_else(|| panic!("the client has no string {name}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The default of the setting is off on Era and Anniversary.
    #[cfg(not(feature = "client-wrath"))]
    fn sim_with(large_numbers: &str) -> SimState {
        let sim = SimState::default();
        sim.cvars
            .set_temporary("breakUpLargeNumbers", large_numbers);
        sim
    }

    #[cfg(not(feature = "client-wrath"))]
    #[test]
    fn amounts_are_whole_grouped_from_1000_and_short_from_a_million() {
        let sim = sim_with("1");
        for (value, text) in [
            (60.9, "60"),
            (69.99, "69"),
            (69.9995, "70"),
            (999.0, "999"),
            (1_000.0, "1,000"),
            (14_000.9, "14,000"),
            (-1_234.0, "1,234"),
            (999_999.0, "999,999"),
            (1_050_000.0, "1 million"),
            (1_234_567.0, "1.2 million"),
            (123_456_789.0, "123 million"),
            (2_500_000_000.0, "2.5 billion"),
        ] {
            assert_eq!(amount_text(&sim, value), text);
        }
    }

    #[cfg(not(feature = "client-wrath"))]
    #[test]
    fn a_stat_amount_has_its_sign_and_groups_of_digits() {
        let sim = sim_with("1");
        for (amount, text) in [
            (37, "+37"),
            (999, "+999"),
            (1_000, "+1,000"),
            (-1_234, "-1,234"),
            (1_234_567, "+1,234,567"),
        ] {
            assert_eq!(stat_amount_text(&sim, amount), text);
        }
    }

    #[test]
    fn without_the_setting_amounts_have_plain_digits() {
        let sim = SimState::default();
        #[cfg(not(feature = "client-wrath"))]
        sim.cvars.set_temporary("breakUpLargeNumbers", "0");
        assert_eq!(amount_text(&sim, 14_000.0), "14000");
        assert_eq!(amount_text(&sim, 1_234_567.0), "1234567");
        assert_eq!(expression_text(&sim, 14_000.5, 1), "14000");
        assert_eq!(stat_amount_text(&sim, 1_234), "+1234");
    }

    #[cfg(feature = "client-wrath")]
    #[test]
    fn a_setting_of_an_addon_does_not_group_the_digits() {
        let sim = SimState::default();
        sim.cvars.register("breakUpLargeNumbers", Some("1"));
        assert!(sim.cvars.get_bool("breakUpLargeNumbers"));
        assert_eq!(amount_text(&sim, 1_000.0), "1000");
        assert_eq!(amount_text(&sim, 1_234_567.0), "1234567");
        assert_eq!(expression_text(&sim, 1_234.5, 1), "1234");
        assert_eq!(plain_integer_text(&sim, 1_000), "1000");
    }

    #[cfg(not(feature = "client-wrath"))]
    #[test]
    fn an_expression_is_rounded_below_1000_and_cut_above() {
        let sim = sim_with("1");
        assert_eq!(expression_text(&sim, 151.2, 0), "151");
        assert_eq!(expression_text(&sim, 436.8, 0), "437");
        assert_eq!(expression_text(&sim, 2.5, 1), "2.5");
        assert_eq!(expression_text(&sim, 5.0, 1), "5.0");
        assert_eq!(expression_text(&sim, 999.7, 0), "1000");
        assert_eq!(expression_text(&sim, 1_234.5, 1), "1,234");
        assert_eq!(expression_text(&sim, 8_838.78, 0), "8,838");
        assert_eq!(expression_text(&sim, -1_500.0, 0), "-1500");
    }

    #[test]
    fn a_period_is_whole_in_its_largest_unit_or_has_one_decimal() {
        for (seconds, text) in [
            (0.5, "0.5"),
            (3.0, "3"),
            (5.2, "5.2"),
            (90.0, "90.0"),
            (120.0, "120"),
            (5_400.0, "5400.0"),
            (7_200.0, "7200"),
        ] {
            assert_eq!(period_text(seconds), text);
        }
    }

    #[cfg(not(any(feature = "client-wrath", feature = "client-retail")))]
    #[test]
    fn a_spread_shows_both_limits() {
        let sim = sim_with("1");
        #[cfg(feature = "client-ptr")]
        sim.cvars.set_temporary("tooltipPointsShowMinAndMax", "1");
        assert_eq!(points_text(&sim, 280.0, 360.0), "280 to 360");
        assert_eq!(points_text(&sim, 5_100.0, 6_900.0), "5,100 to 6,900");
    }

    #[cfg(any(feature = "client-wowforever", feature = "client-ptr"))]
    #[test]
    fn a_setting_shows_the_average() {
        let sim = sim_with("1");
        sim.cvars.set_temporary("tooltipPointsShowMinAndMax", "0");
        assert_eq!(points_text(&sim, 280.0, 360.0), "320");
        assert_eq!(points_text(&sim, 32.0, 46.0), "39");
        assert_eq!(points_text(&sim, 24.0, 31.0), "27");
    }
}
