//! The tooltip lines of the item values (answers 369 and 379 to 381). The words are strings of the client.

use super::{AMMUNITION, Damage, ItemValues, WEAPON};
use crate::lua_api::SimState;
use crate::spell_description_resolver::amount_text::{filled, plain_integer_text};
use sim_data_profile::item_value_table::client_table;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Tone {
    #[default]
    White,
    Green,
    Grey,
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct ValueLine {
    pub left: String,
    pub right: Option<String>,
    pub tone: Tone,
}

impl From<String> for ValueLine {
    fn from(left: String) -> Self {
        Self {
            left,
            right: None,
            tone: Tone::White,
        }
    }
}

pub(crate) fn damage_and_armor_lines(sim: &SimState, values: &ItemValues) -> Vec<ValueLine> {
    let mut lines = damage_lines(sim, values);
    if values.class == WEAPON
        && let Some(first) = lines.first_mut()
    {
        first.right = Some(speed_text(values.delay_ms));
        let per_second = per_second_text(sim, values);
        lines.push(filled("DPS_TEMPLATE", &[&per_second]).into());
    }
    let armor_tone = if values.armor_is_raised {
        Tone::Green
    } else {
        Tone::White
    };
    for (value, template, tone) in [
        (values.armor, "ARMOR_TEMPLATE", armor_tone),
        (values.block, "SHIELD_BLOCK_TEMPLATE", Tone::White),
    ] {
        if value > 0 {
            let left = filled(template, &[&plain_integer_text(sim, value)]);
            lines.push(ValueLine {
                tone,
                ..left.into()
            });
        }
    }
    lines
}

fn damage_lines(sim: &SimState, values: &ItemValues) -> Vec<ValueLine> {
    let mut lines = Vec::new();
    for damage in &values.damages {
        let (minimum, maximum) = shown_limits(damage);
        if (minimum, maximum) == (0, 0) {
            continue;
        }
        let text = if values.class == AMMUNITION {
            ammunition_text(minimum, maximum, damage.school)
        } else {
            damage_text(sim, minimum, maximum, damage.school, !lines.is_empty())
        };
        lines.push(text.into());
    }
    lines
}

/// VERIFIED for the row and for the tables (answers 379 and 381): both are cut, the maximum after 0.99995
/// is added in single precision.
fn shown_limits(damage: &Damage) -> (i32, i32) {
    (damage.minimum as i32, (damage.maximum + 0.99995) as i32)
}

fn damage_text(sim: &SimState, minimum: i32, maximum: i32, school: u8, is_extra: bool) -> String {
    let mut name = String::from(if is_extra { "PLUS_" } else { "" });
    let mut parts = vec![plain_integer_text(sim, minimum)];
    if minimum == maximum {
        name.push_str("SINGLE_");
    } else {
        parts.push(plain_integer_text(sim, maximum));
    }
    name.push_str("DAMAGE_TEMPLATE");
    if school != 0 {
        name.push_str("_WITH_SCHOOL");
        parts.push(school_name(school));
    }
    let parts: Vec<&str> = parts.iter().map(String::as_str).collect();
    filled(&name, &parts)
}

/// VERIFIED (answer 381): the average of the shown limits, with one decimal if it is not whole.
fn ammunition_text(minimum: i32, maximum: i32, school: u8) -> String {
    let average = (f64::from(minimum) + f64::from(maximum)) / 2.0;
    let average = average.to_string();
    if school == 0 {
        filled("AMMO_DAMAGE_TEMPLATE", &[&average])
    } else {
        filled(
            "AMMO_SCHOOL_DAMAGE_TEMPLATE",
            &[&average, &school_name(school)],
        )
    }
}

fn school_name(school: u8) -> String {
    filled(&format!("SPELL_SCHOOL{school}_CAP"), &[])
}

/// VERIFIED: a delay of 0 is shown as one second.
fn speed_text(delay_ms: u16) -> String {
    let delay_ms = if delay_ms == 0 { 1000 } else { delay_ms };
    let seconds = f64::from(delay_ms) / 1000.0;
    format!("{} {seconds:.2}", filled("SPEED", &[]))
}

/// VERIFIED: Retail and Forever divide the damage before its rounding.
#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
fn per_second_text(sim: &SimState, values: &ItemValues) -> String {
    use crate::spell_description_resolver::amount_text::large_number_text;

    large_number_text(sim, damage_per_second(values).into(), false)
}

#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
pub(super) fn damage_per_second(values: &ItemValues) -> f32 {
    let averages = values
        .damages
        .iter()
        .map(|damage| (damage.minimum + damage.maximum) / 2.0);
    per_second(averages.sum(), values.delay_ms)
}

/// VERIFIED: Mists divides the numbers of the damage lines and does not group the result.
#[cfg(not(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
)))]
fn per_second_text(_: &SimState, values: &ItemValues) -> String {
    format!("{:.1}", damage_per_second(values))
}

#[cfg(not(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
)))]
pub(super) fn damage_per_second(values: &ItemValues) -> f32 {
    let averages = values.damages.iter().map(|damage| {
        let (minimum, maximum) = shown_limits(damage);
        (minimum + maximum) as f32 / 2.0
    });
    per_second(averages.sum(), values.delay_ms)
}

/// VERIFIED for the row (answer 379): the number 999.99994.
fn per_second(average: f32, delay_ms: u16) -> f32 {
    if delay_ms == 0 {
        return 0.0;
    }
    average * (999.999_94 / f32::from(delay_ms))
}

pub(crate) fn resistance_lines(id: u32) -> Vec<ValueLine> {
    row_resistances(id)
        .map(|(school, value)| resistance_text(school, value).into())
        .collect()
}

/// Each school with its value. VERIFIED on Mists (answer 369, A8): only values above 0. The client also skips a
/// resistance that is a stat of the item; no item has both.
pub(super) fn row_resistances(id: u32) -> impl Iterator<Item = (u8, i32)> {
    const SCHOOLS: [u8; 5] = [6, 2, 3, 4, 5];
    let values = client_table().row_resistances(id).unwrap_or_default();
    let values = values.map(i32::from);
    SCHOOLS
        .into_iter()
        .zip(values)
        .filter(|(_, value)| *value > 0)
}

pub(super) fn resistance_text(school: u8, value: i32) -> String {
    let (sign, size) = sign_and_size(value);
    filled("ITEM_RESIST_SINGLE", &[sign, &size, &school_name(school)])
}

pub(super) fn sign_and_size(value: i32) -> (&'static str, String) {
    let sign = if value < 0 { "-" } else { "+" };
    (sign, value.unsigned_abs().to_string())
}
