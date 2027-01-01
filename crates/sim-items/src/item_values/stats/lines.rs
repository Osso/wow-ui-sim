//! The tooltip lines of the stats. INFERRED: the order of the older clients, the colors and the lines with "Equip:".

use super::forever::{equip_sentences, is_equip_sentence, white_line};
use super::names::{global_name, resistance_school};
use super::order::walk_place;
use super::{ItemStat, item_stats};
use crate::client_profile::ACTIVE;
use crate::global_strings::get_global_string;
use crate::item_values::lines::{resistance_text, sign_and_size};
use crate::item_values::{Tone, ValueLine, reads_the_row};
use crate::items::ItemInfo;
use crate::lua_api::SimState;
use crate::specializations::specs_for_class;
use crate::spell_description_resolver::amount_text::{
    filled, plain_integer_text, stat_amount_text,
};
use crate::spell_description_resolver::primary_stat;

/// From here, the older clients show a stat as an effect of the item.
const FIRST_RATING: u8 = 12;
const AGILITY: u8 = 3;
const STRENGTH: u8 = 4;
const INTELLECT: u8 = 5;
const SPIRIT: u8 = 6;

/// In the order of the client. The older clients: first the white lines by stat type, then the green ones in the order
/// of the row, then the resistances. Retail and PTR: the other attributes of the item follow in grey.
pub(crate) fn stat_lines(
    sim: &SimState,
    id: u32,
    item: &ItemInfo,
    is_bound: bool,
) -> Vec<ValueLine> {
    let mut stats = item_stats(id, item, item.item_level);
    stats.retain(|stat| !is_equip_stat(stat));
    stats.sort_by_key(|stat| sort_key(stat.kind));
    let others = stats.iter().flat_map(|stat| {
        let kinds = other_attributes(sim, stat.kind, is_bound).into_iter();
        kinds.filter_map(|kind| named_line(sim, kind, stat.amount, Tone::Grey))
    });
    stats
        .chunk_by(|one, next| is_resistance(one) && is_resistance(next))
        .flat_map(|group| match group {
            [first, ..] if is_resistance(first) => resistance_lines(group),
            _ => group
                .iter()
                .filter_map(|stat| stat_line(sim, *stat))
                .collect(),
        })
        .chain(others)
        .collect()
}

/// "Equip: Increases attack power by 20." on the clients before Mists, and the sentences of Forever.
pub(crate) fn equip_stat_lines(sim: &SimState, id: u32, item: &ItemInfo) -> Vec<ValueLine> {
    let mut stats = item_stats(id, item, item.item_level);
    stats.retain(is_equip_stat);
    if !reads_the_row() {
        stats.sort_by_key(|stat| sort_key(stat.kind));
        return equip_sentences(&stats);
    }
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
    is_equip_sentence(stat.kind)
        || reads_the_row() && stat.kind >= FIRST_RATING && !is_resistance(stat)
}

fn is_resistance(stat: &ItemStat) -> bool {
    resistance_school(stat.kind).is_some()
}

fn is_basic(kind: u8) -> bool {
    let is_retail_spirit = kind == SPIRIT && ACTIVE.uses_retail_model();
    kind < FIRST_RATING && !is_retail_spirit || !primary_choices(kind).is_empty()
}

fn sort_key(kind: u8) -> u16 {
    if let Some(place) = walk_place(kind) {
        return place;
    }
    let place = match kind {
        _ if resistance_school(kind).is_some() => u8::MAX,
        _ if !is_basic(kind) => u8::MAX - 1,
        // The stat that the player can choose stands in the place of the primary stats.
        FIRST_RATING.. => AGILITY,
        _ => kind,
    };
    place.into()
}

/// `None` for an attribute that the specialization does not use: it follows in grey.
fn stat_line(sim: &SimState, stat: ItemStat) -> Option<ValueLine> {
    if let Some(line) = white_line(stat) {
        return Some(line);
    }
    let choices = attribute_choices(stat.kind);
    let kind = shown_kind(sim, stat.kind);
    if !choices.is_empty() && !choices.contains(&used_attribute(sim)) {
        return None;
    }
    let tone = if is_basic(kind) {
        Tone::White
    } else {
        Tone::Green
    };
    named_line(sim, kind, stat.amount, tone)
}

fn named_line(sim: &SimState, kind: u8, amount: i32, tone: Tone) -> Option<ValueLine> {
    let label = get_global_string(&global_name(kind)?)?;
    let left = format!("{} {label}", stat_amount_text(sim, amount));
    Some(ValueLine {
        tone,
        ..left.into()
    })
}

/// Retail and PTR: a stat with a choice has the name of the attribute that the specialization uses.
pub(super) fn shown_kind(sim: &SimState, kind: u8) -> u8 {
    let used = used_attribute(sim);
    if attribute_choices(kind).contains(&used) {
        used
    } else {
        kind
    }
}

/// The attributes of the stat that the specialization does not use. VERIFIED on Retail (answer 661, 11): they are
/// grey and the last, and a filter by class and binding can remove some. INFERRED: a bound item keeps those that
/// another specialization of the class uses, or all if the class uses none.
fn other_attributes(sim: &SimState, kind: u8, is_bound: bool) -> Vec<u8> {
    let used = used_attribute(sim);
    let choices = attribute_choices(kind);
    let others = choices.iter().copied().filter(|&kind| kind != used);
    if !is_bound || choices.len() < 2 {
        return others.collect();
    }
    let class = sim.player.class_index as u32;
    let of_class: Vec<u8> = specs_for_class(class)
        .map(|spec| attribute(spec.primary_stat))
        .collect();
    if !choices.iter().any(|kind| of_class.contains(kind)) {
        return others.collect();
    }
    others.filter(|kind| of_class.contains(kind)).collect()
}

fn used_attribute(sim: &SimState) -> u8 {
    attribute(primary_stat(sim))
}

/// The stat type of a `LE_UNIT_STAT` value of `ChrSpecialization`.
fn attribute(unit_stat: u32) -> u8 {
    match unit_stat {
        1 => STRENGTH,
        2 => AGILITY,
        _ => INTELLECT,
    }
}

/// Empty on the clients without the grey attributes.
fn attribute_choices(kind: u8) -> &'static [u8] {
    match kind {
        _ if !ACTIVE.uses_retail_model() => &[],
        STRENGTH => &[STRENGTH],
        AGILITY => &[AGILITY],
        INTELLECT => &[INTELLECT],
        _ => primary_choices(kind),
    }
}

fn primary_choices(kind: u8) -> &'static [u8] {
    match kind {
        71 => &[STRENGTH, AGILITY, INTELLECT],
        72 => &[STRENGTH, AGILITY],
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
