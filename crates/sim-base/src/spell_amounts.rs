//! Amounts of spell effects that depend on the level of the player or of the item. All steps are in
//! 32 bits, in the order of the client: clean room answer 322 (VERIFIED on Retail and Forever,
//! INFERRED on PTR) and 323 A (VERIFIED on Mists); the part of the spell power and the attack power:
//! answers 355 and 360. See `docs/specs/tooltip-item-use-line.md`;
//! `tools/spell_amounts.py` writes the rows and the curves. INFERRED: Wrath, Era and Anniversary have the rules of Mists.

use crate::client_profile::{ACTIVE, ClientProfile};
use crate::combat_ratings::Rating;
#[cfg(feature = "client-mists")]
use crate::item_effect_texts::row;
use crate::item_effect_texts::{AMOUNTS, CURVES, find_line};
use crate::lua_api::state::PlayerState;
use crate::player_power::{Hand, best_spell_power, effective_attack_power, healing_power};
use talent_points::Change;

pub(crate) mod talent_points;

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
    /// the level of the player. INFERRED: the classic clients use the level of the player.
    fn start(self) -> u32 {
        self.item
            .map(|(level, _)| level)
            .filter(|level| (1..=123).contains(level) && !ACTIVE.is_classic())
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

/// The key of a row, in the order of the file.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum AmountKey {
    /// The number in a marker of a generated text.
    Number(u32),
    /// A spell and its effect, from 1, for a text with its raw variables.
    Effect(u32, u32),
}

impl AmountKey {
    fn parse(text: &str) -> Option<Self> {
        Some(match text.split_once('.') {
            Some((spell, effect)) => Self::Effect(spell.parse().ok()?, effect.parse().ok()?),
            None => Self::Number(text.parse().ok()?),
        })
    }

    fn row(self) -> Option<(&'static str, Fields)> {
        let (kind, fields) =
            find_line(AMOUNTS, |key| Some(Self::parse(key)?.cmp(&self)))?.split_once('\t')?;
        Some((kind, Fields(fields)))
    }
}

/// The player whose spell power and attack power are in the amounts.
#[derive(Clone, Copy)]
pub(crate) struct Power<'a> {
    pub player: &'a PlayerState,
    /// False for a link and for an aura of another unit (answer 355, 4d and 4e).
    pub has_modifiers: bool,
    /// The spell power of the pet, for the text of a spell of the pet.
    pub pet: Option<f64>,
}

/// The limits of `$s`, `$m`, `$M`, `$S`, `$o` or `$O`. None: the client has no row for the key, or the
/// row has no ticks for `$o`. VERIFIED (answer 440, a and c): a talent sets or multiplies the amount before the ticks.
/// INFERRED: the part of the power is in the amount that it multiplies.
pub(crate) fn amount(
    key: AmountKey,
    letter: char,
    levels: Levels,
    power: Power,
    change: Option<Change>,
) -> Option<(f32, f32)> {
    let (kind, fields) = key.row()?;
    let ticks = ticks(fields, letter)?;
    let factor = match change {
        Some(Change::Set(value)) => return Some((value * ticks, value * ticks)),
        Some(Change::Multiply(factor)) => factor,
        None => 1.0,
    };
    let (low, high) = limits_by_level(kind, fields, levels);
    let bonus = power_bonus(fields, power) + mastery_bonus(fields, power);
    let changed = |limit: f32| (limit + bonus) * factor * ticks;
    let (low, high) = (changed(low), changed(high));
    // Answer 355, 2c: the second variance changes both limits but not their average.
    let wider = if modifiers_apply(fields, power) {
        low * fields.number("wider") * 0.5
    } else {
        0.0
    };
    Some(match letter {
        'm' => (low - wider, low - wider),
        'M' => (high + wider, high + wider),
        _ => (low, high),
    })
}

/// The factor of `$o`; 1 for another letter.
fn ticks(fields: Fields, letter: char) -> Option<f32> {
    if matches!(letter, 'o' | 'O') {
        fields.text("ticks").map(|_| fields.number("ticks"))
    } else {
        Some(1.0)
    }
}

fn limits_by_level(kind: &str, fields: Fields, levels: Levels) -> (f32, f32) {
    match kind {
        "expected" => expected_amount(fields, levels.start()),
        "scaled" => scaled_amount(fields, levels),
        "mists" => mists_amount(fields, levels),
        "level" => amount_per_level(fields, levels.start()),
        _ => panic!("unknown kind of amount: {kind}"),
    }
}

/// Without the modifiers of the player, only an amount of 0 gets the part of the power (answer 355, 4d) and
/// the second variance (VERIFIED on Retail and PTR, answer 362, a3).
fn modifiers_apply(fields: Fields, power: Power) -> bool {
    power.has_modifiers || fields.text("always").is_some()
}

/// Answer 355, 1e: Mists adds the part only from the client expansion level 3. INFERRED: Wrath, Era and Anniversary
/// have none, although their rows have coefficients. Against it for Era: Forever has the part (VERIFIED).
const HAS_POWER_BONUS: bool =
    !(matches!(ACTIVE, ClientProfile::Wrath) || ACTIVE.is_vanilla_client());

/// VERIFIED (answer 360, f): Mists adds no part to the text of a pet spell.
fn has_power_bonus(fields: Fields, power: Power) -> bool {
    let is_without_bonus = ACTIVE == ClientProfile::Mists && power.pet.is_some();
    HAS_POWER_BONUS && !is_without_bonus && modifiers_apply(fields, power)
}

/// VERIFIED on Retail, PTR and Forever (answer 360, f): a pet spell with a school that is not physical has the power of
/// the pet, and a physical one has the value of the player. INFERRED: so has a pet spell that heals.
fn spell_power(fields: Fields, power: Power) -> f64 {
    const PHYSICAL: u32 = 1;
    let schools = fields.level("schools");
    let is_heal = fields.text("heal").is_some();
    match power.pet {
        Some(pet) if is_heal || schools & !PHYSICAL != 0 => pet,
        _ if is_heal => healing_power(power.player),
        _ => best_spell_power(power.player, schools),
    }
}

/// Answer 355, 1: both limits get the same part, after they are rounded.
fn power_bonus(fields: Fields, power: Power) -> f32 {
    if !has_power_bonus(fields, power) {
        return 0.0;
    }
    let spell_power = spell_power(fields, power);
    let hand = if fields.text("offhand").is_some() {
        Hand::Off
    } else {
        Hand::Main
    };
    let attack_power = effective_attack_power(power.player, fields.level("defense"), hand);
    let bonus =
        spell_power as f32 * fields.number("sp") + attack_power as f32 * fields.number("ap");
    bonus * low_rank_factor(fields, power.player.level)
}

/// VERIFIED (answer 366, e): the coefficient by the value of `GetMastery`, a number of percent. There is no test
/// for the class or the specialization of the player (VERIFIED on Mists, answer 326, D). A pet spell has no such part.
fn mastery_bonus(fields: Fields, power: Power) -> f32 {
    if power.has_modifiers && power.pet.is_none() {
        power.player.rating_percent(Rating::Mastery) as f32 * fields.number("mastery")
    } else {
        0.0
    }
}

/// The limits that a text shows. VERIFIED on Mists (answer 326, D), INFERRED on Retail and PTR: the client
/// rounds an amount with a mastery part to 1/128 before it cuts the amount to a whole number.
pub fn shown_limits(key: AmountKey, limits: (f32, f32)) -> (f32, f32) {
    let has_mastery = key
        .row()
        .is_some_and(|(_, fields)| fields.text("mastery").is_some());
    if !has_mastery {
        return limits;
    }
    let rounded = |limit: f32| (limit * 128.0).round() / 128.0;
    (rounded(limits.0), rounded(limits.1))
}

/// VERIFIED (answer 360, e): on Forever the part of a low rank gets smaller when the player is more than
/// 12 levels above the last level of the rank. The curve 104934 (`GlobalCurve` type 51) has the points
/// 0: 1.0, 12: 1.0, 30: 0.1, 60: 0.1.
fn low_rank_factor(fields: Fields, player_level: i32) -> f32 {
    const FULL: i32 = 12;
    const LOWEST: i32 = 30;
    if fields.text("rank").is_none() {
        return 1.0;
    }
    let above = (player_level - fields.level("rank") as i32).clamp(FULL, LOWEST) - FULL;
    1.0 - 0.9 * above as f32 / (LOWEST - FULL) as f32
}

/// Whether the amount is one of an effect that applies no aura. Only the rows of spells with an aura have the mark.
pub(crate) fn is_direct(key: AmountKey) -> bool {
    key.row()
        .is_some_and(|(_, fields)| fields.text("direct").is_some())
}

/// Whether the client does not have a spell that a raw text names.
pub fn is_missing_spell(spell_id: u32) -> bool {
    AmountKey::Effect(spell_id, 0)
        .row()
        .is_some_and(|(kind, _)| kind == "missing")
}

/// The duration, in seconds, of a spell that a raw text names, without the changes of the player. 0 or -0.001 for a spell without an end (VERIFIED, answer
/// 394, 6); none for a spell without a row.
pub(crate) fn duration(spell_id: u32) -> Option<f64> {
    let (kind, fields) = AmountKey::Effect(spell_id, 0).row()?;
    match kind {
        "endless" | "lasts" => Some(f64::from(fields.number("d"))),
        _ => None,
    }
}

/// What changes the duration of a spell: see `tools/duration_changes.py`.
pub(crate) struct DurationChanges {
    pub has_haste: bool,
    /// Also in the text of an aura of another unit.
    pub is_foreign: bool,
    pub modifiers: TimeModifiers,
}

/// The milliseconds between two ticks of an effect, and what changes them: see `tools/duration_changes.py`.
pub(crate) struct Period {
    pub milliseconds: f32,
    /// The spell has one tick more than its duration gives.
    pub is_longer: bool,
    pub has_haste: bool,
    pub modifiers: TimeModifiers,
}

/// The effects that change a duration or a period.
pub(crate) struct TimeModifiers {
    flat: &'static str,
    percent: &'static str,
}

impl TimeModifiers {
    fn of(fields: Fields) -> Self {
        Self {
            flat: fields.text("flat").unwrap_or_default(),
            percent: fields.text("percent").unwrap_or_default(),
        }
    }

    /// The effects whose amounts are milliseconds.
    pub fn flat(&self) -> impl Iterator<Item = AmountKey> {
        effect_keys(self.flat)
    }

    /// The effects whose amounts are percent.
    pub fn percent(&self) -> impl Iterator<Item = AmountKey> {
        effect_keys(self.percent)
    }
}

fn effect_keys(list: &'static str) -> impl Iterator<Item = AmountKey> {
    list.split_terminator(',').map(|key| {
        AmountKey::parse(key).unwrap_or_else(|| panic!("not the key of an effect: {key}"))
    })
}

pub(crate) fn duration_changes(spell_id: u32) -> Option<DurationChanges> {
    let (_, fields) = AmountKey::Effect(spell_id, 0).row()?;
    Some(DurationChanges {
        has_haste: fields.text("haste").is_some(),
        is_foreign: fields.text("foreign").is_some(),
        modifiers: TimeModifiers::of(fields),
    })
}

/// None for an effect whose number of ticks the player does not change.
pub(crate) fn changing_period(key: AmountKey) -> Option<Period> {
    let (_, fields) = key.row()?;
    fields.text("every")?;
    Some(Period {
        milliseconds: fields.number("every"),
        is_longer: fields.text("longer").is_some(),
        has_haste: fields.text("haste").is_some(),
        modifiers: TimeModifiers::of(fields),
    })
}

/// The seconds of `$proccooldown` of a spell that a raw text names. 0 for a spell that has none (VERIFIED, answer 460, 3);
/// none for a spell without a row.
pub fn proc_cooldown(spell_id: u32) -> Option<f64> {
    let (_, fields) = AmountKey::Effect(spell_id, 0).row()?;
    fields.text("proccooldown")?;
    Some(f64::from(fields.number("proccooldown")))
}

/// The number of `$bc`: the bonus coefficient of an effect that a raw text names. VERIFIED on Retail, PTR and
/// Forever (clean room answer 496, Q3); Mists always has 0 (VERIFIED).
pub fn bonus_coefficient(spell_id: u32, effect: u32) -> Option<f64> {
    if cfg!(feature = "client-mists") {
        return Some(0.0);
    }
    let (_, fields) = AmountKey::Effect(spell_id, effect).row()?;
    fields.text("bc")?.parse().ok()
}

/// The three amounts, three argument spells, level limits, seconds and item level limits of a spell's enchant.
/// A recipe has one for each item that it makes; `item_id` selects it. Without such an item it is the default one.
pub fn enchant(spell_id: u32, item_id: Option<u32>) -> Option<[i32; 11]> {
    let (_, fields) = AmountKey::Effect(spell_id, 0).row()?;
    item_id
        .and_then(|item_id| fields.list(&format!("ec{item_id}")))
        .or_else(|| fields.list("ec"))
}

/// The factor of `$mas` from a mastery spell. None: the data has no row for the spell.
pub fn mastery_factor(mastery_spell: u32) -> Option<f64> {
    let (_, fields) = AmountKey::Effect(mastery_spell, 0).row()?;
    fields.text("mas")?;
    Some(f64::from(fields.number("mas")))
}

/// The number of `$h`, `$n`, `$u`, `$i` or `$v` of a spell that a raw text names. None: the data has no number.
pub fn count(spell_id: u32, letter: char) -> Option<f64> {
    effect_field(spell_id, 0, letter)
}

/// The field with the name of the letter: the seconds of `$t`, the yards of `$a` and `$A`, the chain amplitude of `$f`
/// and `$F` or the targets of `$x`. None: the data has no row for the effect.
pub fn effect_field(spell_id: u32, effect: u32, letter: char) -> Option<f64> {
    let (_, fields) = AmountKey::Effect(spell_id, effect).row()?;
    fields.text(letter.encode_utf8(&mut [0; 4]))?.parse().ok()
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
    let factor = low_level_factor(fields, levels.player) * nerf_factor(fields, levels.player);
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
const CAST_TIMES: &str =
    include_str!("../../../data/blizzard/item_effect_texts/mists-cast-times.tsv");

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

/// VERIFIED (answer 323, A3 and E1): the second factor, which the cost of the spell does not have.
fn nerf_factor(fields: Fields, player: u32) -> f32 {
    let last_level = fields.level("nerf_level");
    if player >= last_level {
        return 1.0;
    }
    let lowest = fields.number("nerf");
    (1.0 - lowest) * (player as f32 - 1.0) / (last_level as f32 - 1.0) + lowest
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
pub fn curve_value(name: &str, level: u32) -> Option<f32> {
    let values =
        find_line(CURVES, |key| Some(key.cmp(name))).unwrap_or_else(|| panic!("no curve {name}"));
    values.split(' ').nth(level as usize)?.parse().ok()
}

// The table of Wrath, Era and Anniversary is tested by the texts, in `spell_description_resolver`.
#[cfg(all(
    test,
    not(any(
        feature = "client-wrath",
        feature = "client-era",
        feature = "client-anniversary"
    ))
))]
mod tests;
