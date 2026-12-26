//! Amounts of spell effects that depend on the level of the player or of the item. All steps are in
//! 32 bits, in the order of the client: clean room answer 322 (VERIFIED on Retail and Forever,
//! INFERRED on PTR) and 323 A (VERIFIED on Mists). See `docs/specs/tooltip-item-use-line.md`;
//! `tools/spell_amounts.py` writes the rows and the curves. The other clients have no rows.

use crate::client_profile::{ACTIVE, ClientProfile};
use crate::item_effect_texts::{AMOUNTS, CURVES, row};

/// The column of a multiplier by item level. INFERRED: which slots have which column.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ItemKind {
    Armor,
    Weapon,
    Trinket,
    Jewelry,
}

impl ItemKind {
    pub fn of_inventory_type(inventory_type: u8) -> Self {
        match inventory_type {
            2 | 11 => Self::Jewelry,
            12 => Self::Trinket,
            13..=15 | 17 | 21..=23 | 25 | 26 | 28 => Self::Weapon,
            _ => Self::Armor,
        }
    }
}

/// The level of the player, and the item whose tooltip shows the text.
#[derive(Clone, Copy, Debug)]
pub struct Levels {
    pub player: u32,
    pub item: Option<(u32, ItemKind)>,
}

impl Levels {
    /// VERIFIED on Retail and Forever (answer 322, B1): a level of the caller from 1 to 123 replaces
    /// the level of the player. INFERRED: Mists uses the level of the player.
    fn start(self) -> u32 {
        self.item
            .map(|(level, _)| level)
            .filter(|level| (1..=123).contains(level) && ACTIVE != ClientProfile::Mists)
            .unwrap_or(self.player)
    }

    /// INFERRED: without an item, the level of the player is the item level.
    fn item_level(self) -> u32 {
        self.item.map_or(self.player, |(level, _)| level)
    }
}

/// The fields `name=value` of a row. A field that is not there is 0.
#[derive(Clone, Copy)]
struct Fields(&'static str);

impl Fields {
    fn text(self, name: &str) -> Option<&'static str> {
        self.0
            .split(' ')
            .find_map(|field| field.strip_prefix(name)?.strip_prefix('='))
    }

    fn number(self, name: &str) -> f32 {
        self.text(name).map_or(0.0, |text| {
            text.parse()
                .unwrap_or_else(|_| panic!("{name} is not a number: {text}"))
        })
    }

    fn level(self, name: &str) -> u32 {
        self.number(name) as u32
    }

    /// Whole numbers with a comma between them.
    fn list<const N: usize>(self, name: &str) -> Option<[i32; N]> {
        let mut values = self.text(name)?.split(',').map(str::parse);
        Some(std::array::from_fn(|_| {
            values
                .next()
                .and_then(Result::ok)
                .unwrap_or_else(|| panic!("{name} is not a list of {N} numbers"))
        }))
    }

    fn curve(self, level: u32) -> Option<f32> {
        curve_value(self.text("curve")?, level)
    }
}

/// The minimum and the maximum of the row `number`.
pub(crate) fn amount(number: u32, levels: Levels) -> Option<(f32, f32)> {
    let (kind, fields) = row(AMOUNTS, number)?;
    let fields = Fields(fields);
    let (low, high) = match kind {
        "expected" => expected_amount(fields, levels.start()),
        "scaled" => scaled_amount(fields, levels),
        "mists" => mists_amount(fields, levels),
        "level" => amount_per_level(fields, levels.start()),
        _ => panic!("unknown kind of amount: {kind}"),
    };
    let ticks = fields.text("ticks").map_or(1.0, |_| fields.number("ticks"));
    Some((low * ticks, high * ticks))
}

/// Answer 322, B and C. A maximum level of 0 is a real limit.
fn expected_amount(fields: Fields, start: u32) -> (f32, f32) {
    let level = match fields.list("limits") {
        Some([minimum, _]) if (start as i32) < minimum => minimum as u32,
        Some([_, maximum]) => start.min(maximum as u32),
        None => start,
    };
    let mods = fields.text("mods").map_or(1.0, |_| fields.number("mods"));
    let expected = fields.curve(level).unwrap_or(1.0) * mods;
    let average = expected * fields.number("points") * 0.01;
    let (low, high) = spread(average, fields.number("variance") * average * 0.5);
    if fields.text("exact").is_some() {
        (low, high)
    } else {
        (low.round_ties_even(), high.round_ties_even())
    }
}

/// Answer 322, D.
fn scaled_amount(fields: Fields, levels: Levels) -> (f32, f32) {
    let level = scale_level(fields, levels);
    let mut average = fields.curve(level).unwrap_or(0.0);
    if let Some(table) = fields.text("multiplier") {
        let kind = levels.item.map_or(ItemKind::Armor, |(_, kind)| kind);
        average *= curve_value(&format!("{table}.{kind:?}Multiplier"), level).unwrap_or(0.0);
    }
    let average = at_least_one(average * fields.number("coefficient"));
    spread(average, average * fields.number("variance") * 0.5)
}

/// Answer 323, A.
fn mists_amount(fields: Fields, levels: Levels) -> (f32, f32) {
    let value = fields.curve(scale_level(fields, levels)).unwrap_or(0.0);
    let factor = low_level_factor(fields, levels.player);
    let average = at_least_one(value * factor * fields.number("coefficient"));
    mists_spread(average, fields)
}

fn mists_spread(average: f32, fields: Fields) -> (f32, f32) {
    let variance = fields.number("variance");
    if fields.text("exact").is_some() {
        return spread(average, average * variance * 0.5);
    }
    let average = average.round_ties_even();
    spread(average, ((average * variance).trunc() / 2.0).trunc())
}

#[cfg(feature = "client-mists")]
const CAST_TIMES: &str = include_str!("../data/item_effect_texts/mists-cast-times.tsv");

/// The cast time of a spell whose `SpellScaling` row makes it grow with the level of the player.
/// VERIFIED (clean room answer 106, item 2): that row wins over `SpellCastTimes`.
#[cfg(feature = "client-mists")]
pub fn growing_cast_time_ms(spell_id: u32, level: i32) -> Option<i32> {
    let (_, cast) = row(CAST_TIMES, spell_id)?;
    grown_cast_time(Fields(cast), level).map(|(milliseconds, _)| milliseconds)
}

/// Part A of answer 323 A3 for the level of the player; 1.0 without a `SpellScaling` row. The cost of a
/// spell on Mists uses it too (answer 323 E).
#[cfg(feature = "client-mists")]
pub fn cast_time_factor(spell_id: u32, level: i32) -> f32 {
    row(CAST_TIMES, spell_id).map_or(1.0, |(_, cast)| {
        low_level_factor(Fields(cast), level as u32)
    })
}

/// The amounts are lower while the cast time of the spell grows with the level of the player.
fn low_level_factor(fields: Fields, player: u32) -> f32 {
    grown_cast_time(fields, player as i32)
        .map_or(1.0, |(grown, maximum)| grown as f32 / maximum as f32)
}

/// The cast time at a level and the one of the last level, in milliseconds.
fn grown_cast_time(fields: Fields, level: i32) -> Option<(i32, i32)> {
    let [minimum, maximum, last_level] = fields.list("cast")?;
    if level >= last_level {
        return Some((maximum, maximum));
    }
    let grown = (maximum - minimum) * (level - 1) / (last_level - 1);
    Some((grown + minimum, maximum))
}

/// Answer 322, C: the limits are already rounded.
fn amount_per_level(fields: Fields, start: u32) -> (f32, f32) {
    let maximum = fields.level("max");
    let level = if maximum == 0 {
        start
    } else {
        start.min(maximum)
    };
    let added = fields.number("per") * level.saturating_sub(fields.level("base")) as f32;
    (fields.number("low") + added, fields.number("high") + added)
}

/// The level of the player or of the item, between the limits of the row. A limit of 0 is no limit.
fn scale_level(fields: Fields, levels: Levels) -> u32 {
    let start = if fields.text("level") == Some("item") {
        levels.item_level()
    } else {
        levels.player
    };
    let raised = start.max(fields.level("min"));
    match fields.level("max") {
        0 => raised,
        maximum => raised.min(maximum),
    }
}

fn at_least_one(average: f32) -> f32 {
    if average > 0.0 {
        average.max(1.0)
    } else {
        average
    }
}

fn spread(average: f32, half: f32) -> (f32, f32) {
    (average - half, average + half)
}

/// The value of a curve; none for a level without a row.
fn curve_value(name: &str, level: u32) -> Option<f32> {
    let values = CURVES
        .lines()
        .find_map(|line| line.strip_prefix(name)?.strip_prefix('\t'))
        .unwrap_or_else(|| panic!("no curve {name}"));
    values.split(' ').nth(level as usize)?.parse().ok()
}

// The other clients have no rows.
#[cfg(all(
    test,
    not(any(
        feature = "client-wrath",
        feature = "client-era",
        feature = "client-anniversary"
    ))
))]
mod tests;
