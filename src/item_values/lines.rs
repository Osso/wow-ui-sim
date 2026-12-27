//! The tooltip lines of the item values (answers 369, 379 and 380). The words are strings of the client.

use super::{AMMUNITION, Damage, ItemValues, WEAPON, reads_the_row};
use crate::items::ItemInfo;
use crate::lua_api::SimState;
use crate::spell_description_resolver::amount_text::{filled, plain_integer_text};
use sim_data_profile::item_value_table::client_table;

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct ValueLine {
    pub left: String,
    pub right: Option<String>,
}

impl From<String> for ValueLine {
    fn from(left: String) -> Self {
        Self { left, right: None }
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
    for (value, template) in [
        (values.armor, "ARMOR_TEMPLATE"),
        (values.block, "SHIELD_BLOCK_TEMPLATE"),
    ] {
        if value > 0 {
            lines.push(filled(template, &[&plain_integer_text(sim, value)]).into());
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

/// The minimum is cut. VERIFIED for the row: the maximum is cut after 0.99995 is added. VERIFIED for the
/// tables: it is rounded up; UNKNOWN whether with the same number.
fn shown_limits(damage: &Damage) -> (i32, i32) {
    let maximum = if reads_the_row() {
        damage.maximum + 0.99995
    } else {
        damage.maximum.ceil()
    };
    (damage.minimum as i32, maximum as i32)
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

/// The average. UNKNOWN: its number of decimals; one is shown if the average is not whole.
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

    let averages = values
        .damages
        .iter()
        .map(|damage| (damage.minimum + damage.maximum) / 2.0);
    let per_second = f64::from(per_second(averages.sum(), values.delay_ms));
    large_number_text(sim, per_second, false)
}

/// VERIFIED: Mists divides the numbers of the damage lines and does not group the result.
#[cfg(not(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
)))]
fn per_second_text(_: &SimState, values: &ItemValues) -> String {
    let averages = values.damages.iter().map(|damage| {
        let (minimum, maximum) = shown_limits(damage);
        (minimum + maximum) as f32 / 2.0
    });
    format!("{:.1}", per_second(averages.sum(), values.delay_ms))
}

/// VERIFIED for the row (answer 379): the number 999.99994.
fn per_second(average: f32, delay_ms: u16) -> f32 {
    if delay_ms == 0 {
        return 0.0;
    }
    average * (999.999_94 / f32::from(delay_ms))
}

/// VERIFIED on Mists (answer 369, A8): only values above 0, and not if the item has a stat of the same
/// resistance.
pub(crate) fn resistance_lines(id: u32, item: &ItemInfo) -> Vec<ValueLine> {
    // The school and the stat of each value of the row.
    const KINDS: [(u8, i16); 5] = [(6, 56), (2, 51), (3, 55), (4, 52), (5, 54)];
    let values = client_table().row_resistances(id).unwrap_or_default();
    KINDS
        .into_iter()
        .zip(values)
        .filter(|((_, stat), value)| *value > 0 && !has_stat(item, *stat))
        .map(|((school, _), value)| {
            let parts = ["+", &value.to_string(), &school_name(school)];
            filled("ITEM_RESIST_SINGLE", &parts).into()
        })
        .collect()
}

fn has_stat(item: &ItemInfo, stat: i16) -> bool {
    let stats = item.stat_modifier_bonus_stat.iter();
    stats
        .zip(item.stat_percent_editor)
        .any(|(kind, amount)| *kind == stat && amount != 0)
}
