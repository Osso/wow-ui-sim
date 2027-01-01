//! The tooltip lines of the stats. INFERRED: the order, the colors and the lines with "Equip:".

use super::names::{global_name, resistance_school};
use super::{ItemStat, item_stats};
use crate::client_profile::ACTIVE;
use crate::global_strings::get_global_string;
use crate::item_values::lines::{resistance_text, sign_and_size};
use crate::item_values::{Tone, ValueLine, reads_the_row};
use crate::items::ItemInfo;
use crate::lua_api::SimState;
use crate::spell_description_resolver::amount_text::{
    filled, plain_integer_text, stat_amount_text,
};
use crate::spell_description_resolver::primary_stat;

/// From here, the older clients show a stat as an effect of the item.
const FIRST_RATING: u8 = 12;
const AGILITY: u8 = 3;
const STRENGTH: u8 = 4;
const INTELLECT: u8 = 5;

/// First the white lines by stat type, then the green ones in the order of the row, then the resistances.
pub(crate) fn stat_lines(sim: &SimState, id: u32, item: &ItemInfo) -> Vec<ValueLine> {
    let mut stats = item_stats(id, item, item.item_level);
    stats.retain(|stat| !is_equip_stat(stat));
    let (resistances, mut stats): (Vec<_>, Vec<_>) = stats
        .into_iter()
        .partition(|stat| resistance_school(stat.kind).is_some());
    stats.sort_by_key(|stat| sort_key(stat.kind));
    let mut lines: Vec<ValueLine> = stats
        .into_iter()
        .filter_map(|stat| stat_line(sim, stat))
        .collect();
    lines.extend(resistance_lines(&resistances));
    lines
}

/// "Equip: Increases attack power by 20." on the clients before Mists.
pub(crate) fn equip_stat_lines(sim: &SimState, id: u32, item: &ItemInfo) -> Vec<ValueLine> {
    let mut stats = item_stats(id, item, item.item_level);
    stats.retain(is_equip_stat);
    stats
        .into_iter()
        .filter_map(|stat| {
            let name = global_name(stat.kind)?;
            let name = name.trim_end_matches("_SHORT");
            get_global_string(name)?;
            let text = filled(name, &[&plain_integer_text(sim, stat.amount)]);
            let left = format!("{} {text}", filled("ITEM_SPELL_TRIGGER_ONEQUIP", &[]));
            Some(ValueLine {
                tone: Tone::Green,
                ..left.into()
            })
        })
        .collect()
}

fn is_equip_stat(stat: &ItemStat) -> bool {
    reads_the_row() && stat.kind >= FIRST_RATING && resistance_school(stat.kind).is_none()
}

fn is_basic(kind: u8) -> bool {
    kind < FIRST_RATING || !primary_choices(kind).is_empty()
}

fn sort_key(kind: u8) -> u8 {
    match kind {
        _ if !is_basic(kind) => u8::MAX,
        // The stat that the player can choose stands in the place of the primary stats.
        FIRST_RATING.. => AGILITY,
        _ => kind,
    }
}

fn stat_line(sim: &SimState, stat: ItemStat) -> Option<ValueLine> {
    let (kind, tone) = shown_kind(sim, stat.kind);
    let label = get_global_string(&global_name(kind)?)?;
    let left = format!("{} {label}", stat_amount_text(sim, stat.amount));
    Some(ValueLine {
        tone,
        ..left.into()
    })
}

/// Retail and PTR: a primary stat that the specialization does not use is grey, and a stat with a choice has the name
/// of the one that it uses.
pub(super) fn shown_kind(sim: &SimState, kind: u8) -> (u8, Tone) {
    if !is_basic(kind) {
        return (kind, Tone::Green);
    }
    let choices = match kind {
        AGILITY | STRENGTH | INTELLECT => &[kind],
        _ => primary_choices(kind),
    };
    if !ACTIVE.uses_retail_model() || choices.is_empty() {
        return (kind, Tone::White);
    }
    let used = match primary_stat(sim) {
        1 => STRENGTH,
        2 => AGILITY,
        _ => INTELLECT,
    };
    if choices.contains(&used) {
        (used, Tone::White)
    } else {
        (kind, Tone::Grey)
    }
}

fn primary_choices(kind: u8) -> &'static [u8] {
    match kind {
        71 => &[AGILITY, STRENGTH, INTELLECT],
        72 => &[AGILITY, STRENGTH],
        73 => &[AGILITY, INTELLECT],
        74 => &[STRENGTH, INTELLECT],
        _ => &[],
    }
}

/// Five equal resistances have one line.
fn resistance_lines(stats: &[ItemStat]) -> Vec<ValueLine> {
    const ALL: usize = 5;
    if let [first, rest @ ..] = stats
        && stats.len() == ALL
        && rest.iter().all(|stat| stat.amount == first.amount)
    {
        let (sign, size) = sign_and_size(first.amount);
        return vec![filled("ITEM_RESIST_ALL", &[sign, &size]).into()];
    }
    stats
        .iter()
        .filter_map(|stat| Some(resistance_text(resistance_school(stat.kind)?, stat.amount).into()))
        .collect()
}
