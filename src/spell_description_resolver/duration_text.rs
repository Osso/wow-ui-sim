//! The text of `$d`. VERIFIED on Retail, PTR, Forever and Mists (clean room answer 394); INFERRED on Wrath, Era
//! and Anniversary. `tools/spell_durations.py` has the same rules for the generated texts.
use super::amount_text::client_string;

const UNITS: [(i64, &str); 4] = [(86_400, "DAYS"), (3_600, "HOURS"), (60, "MIN"), (1, "SEC")];

/// The largest unit that is not above `seconds`.
fn unit_of(seconds: f32) -> (i64, &'static str) {
    let is_reached = |(unit, _): &&(i64, &str)| seconds >= *unit as f32;
    *UNITS.iter().find(is_reached).unwrap_or(&UNITS[3])
}

/// `|4hour:hrs;` stays in the text: the font string selects the form.
pub(super) fn duration_text(seconds: f64) -> String {
    let milliseconds = (seconds * 1_000.0).round() as i64;
    if milliseconds <= 0 {
        return client_string("SPELL_DURATION_UNTIL_CANCELLED").to_string();
    }
    let seconds = milliseconds as f32 * 0.001;
    let (unit, name) = unit_of(seconds);
    let count = seconds / unit as f32;
    if count.fract() < 0.01 {
        return whole_text(milliseconds / 1_000);
    }
    with_decimals(client_string(&format!("SPELL_DURATION_{name}")), count)
}

fn whole_text(seconds: i64) -> String {
    let (unit, name) = unit_of(seconds as f32);
    let count = (seconds / unit).to_string();
    client_string(&format!("INT_SPELL_DURATION_{name}")).replace("%d", &count)
}

/// `form` with `count` in the place of its `%.1f` or `%.2f`.
fn with_decimals(form: &str, count: f32) -> String {
    let decimals = if form.contains("%.2f") { 2 } else { 1 };
    form.replace(&format!("%.{decimals}f"), &rounded(count, decimals))
}

/// The shortest decimal text of `count` is rounded, and a 5 goes up: 1.25 gives "1.3", not "1.2".
fn rounded(count: f32, decimals: usize) -> String {
    let shortest = count.to_string();
    let (whole, fraction) = shortest.split_once('.').unwrap_or((&shortest, ""));
    let digits = format!("{whole}{fraction:0<width$}", width = decimals + 1);
    let (kept, behind) = digits.split_at(whole.len() + decimals);
    let kept: u32 = kept.parse().expect("the digits of a duration");
    let kept = kept + u32::from(behind >= "5");
    let scale = 10_u32.pow(decimals as u32);
    format!("{}.{:0>decimals$}", kept / scale, kept % scale)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::client_profile::ACTIVE;
    use crate::render::strip_wow_markup;

    #[test]
    fn the_forms_of_the_client() {
        let table = include_str!("../../tests/data/spell_duration_texts.tsv");
        let mut rows = table
            .lines()
            .filter(|line| !line.starts_with('#'))
            .map(|line| line.split('\t').collect::<Vec<_>>());
        let clients = rows.next().expect("the names of the clients");
        let client = ACTIVE.cache_subdir();
        let has_client = |names: &&str| names.split(' ').any(|name| name == client);
        let column = clients.iter().position(has_client).expect("the client");
        for row in rows {
            let milliseconds: f64 = row[0].parse().expect("milliseconds");
            assert_eq!(
                duration_text(milliseconds / 1_000.0),
                row[column],
                "{milliseconds}"
            );
        }
    }

    #[test]
    fn the_font_string_selects_each_form() {
        let text = "1 |4hour:hrs;, 1.5 |4hour:hrs; and 2 |4day:days; of 1.50 |4day:days;";
        assert_eq!(
            strip_wow_markup(text),
            "1 hour, 1.5 hrs and 2 days of 1.50 days"
        );
    }
}
