//! The stats of an item at an item level, for example "+5 Stamina". See `docs/specs/item-values.md`.

use super::levels::at_level;
use super::{WEAPON, reads_the_row};
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::items::{ItemInfo, get_item};
pub(crate) use forever::rating_per_percent;
use sim_data_profile::item_value_table::{LevelTable, RowStat, client_table};
mod forever;

mod lines;
mod names;
mod order;
pub mod totals;

pub(crate) use lines::{equip_stat_lines, stat_lines};
pub(crate) use totals::totals;

const STAMINA: u8 = 7;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct ItemStat {
    /// The type of `StatModifier_bonusStat`.
    pub kind: u8,
    pub amount: i32,
}

/// The stats in the order of the row, without those that are 0. INFERRED: a stat that the row has twice is one stat.
pub(crate) fn item_stats(id: u32, item: &ItemInfo, level: u16) -> Vec<ItemStat> {
    let has_row_level = get_item(id).is_some_and(|row| row.item_level == level);
    let reads_amount = reads_the_row() || ACTIVE == ClientProfile::Mists && has_row_level;
    let mut stats: Vec<ItemStat> = Vec::new();
    for row in client_table().stats(id).chain(bonus_stats(id, item)) {
        let amount = if reads_amount {
            row.amount
        } else {
            calculated(&row, item, u32::from(level))
        };
        match stats.iter_mut().find(|stat| stat.kind == row.kind) {
            Some(stat) => stat.amount += amount,
            None => stats.push(ItemStat {
                kind: row.kind,
                amount,
            }),
        }
    }
    stats.retain(|stat| stat.amount != 0);
    stats
}

/// What the bonus lists of a link added to the allocations of the row.
fn bonus_stats(id: u32, item: &ItemInfo) -> Vec<RowStat> {
    let Some(row) = get_item(id) else {
        return Vec::new();
    };
    let of = |item: &ItemInfo, place: usize| {
        let allocation = i32::from(item.stat_percent_editor[place]);
        (item.stat_modifier_bonus_stat[place], allocation)
    };
    let added = |place| {
        let (kind, allocation) = of(item, place);
        let (old_kind, old) = of(row, place);
        Some(RowStat {
            kind: u8::try_from(kind).ok()?,
            socket_share: 0.0,
            allocation: if kind == old_kind {
                allocation - old
            } else {
                allocation
            },
            amount: 0,
        })
    };
    let places = 0..item.stat_percent_editor.len();
    places
        .filter_map(added)
        .filter(|stat| stat.allocation != 0)
        .collect()
}

/// VERIFIED (answer 369, 5). On Mists, a stat with a number in the row is at least 1.
fn calculated(stat: &RowStat, item: &ItemInfo, level: u32) -> i32 {
    const FIXED: [u8; 2] = [22, 23];
    if ACTIVE != ClientProfile::Mists && FIXED.contains(&stat.kind) {
        return stat.allocation;
    }
    let budget = budget(item, level).unwrap_or_default();
    let cost = at_level(LevelTable::SocketCost, level, 0).unwrap_or_default();
    // VERIFIED (answer 661, 13): the cost is a whole number, and the factor comes before the only rounding.
    // INFERRED (SimulationCraft): the cost is rounded to the even number.
    let cost = f64::from(stat.socket_share * cost).round_ties_even();
    let value = f64::from(stat.allocation) * f64::from(budget) * 0.0001 - cost;
    let amount = (value * factor(stat.kind, item, level) + 0.5).floor() as i32;
    if stat.amount > 0 {
        amount.max(1)
    } else {
        amount
    }
}

/// The column of `RandPropPoints` for the quality and the slot. Retail: profession tools (29) and accessories (30)
/// have the two columns of `ProfessionPropPoints` (VERIFIED, answer 661, 14; INFERRED on PTR).
fn budget(item: &ItemInfo, level: u32) -> Option<f32> {
    const GROUPS: usize = 5;
    const PROFESSION_GROUPS: usize = 2;
    let quality = match item.quality {
        4..=6 => 0,
        3 | 7 => 1,
        2 => 2,
        0 | 1 if ACTIVE == ClientProfile::WowForever => 2,
        _ => return None,
    };
    if let Some(group) = profession_group(item) {
        let column = quality * PROFESSION_GROUPS + group;
        return at_level(LevelTable::ProfessionBudget, level, column);
    }
    let group = slot_group(item)?;
    at_level(LevelTable::StatBudget, level, quality * GROUPS + group)
}

/// VERIFIED with data (2026-12-31): these groups give the row amounts of Era for 4,800 stats of Forever items, and
/// the row amounts of Mists for its items. Retail and PTR follow SimulationCraft (INFERRED; VERIFIED on Retail for 14
/// and 23, answer 661, 14).
fn slot_group(item: &ItemInfo) -> Option<usize> {
    const WAND: Option<u8> = Some(19);
    let is_wand = item.item_class == Some(WEAPON) && item.item_subclass == WAND;
    Some(match item.inventory_type {
        1 | 5 | 7 | 17 | 20 => 0,
        3 | 6 | 8 | 10 | 12 => 1,
        2 | 9 | 11 | 16 => 2,
        // Shields and what is held in the off hand.
        14 | 23 if ACTIVE.uses_retail_model() => 3,
        14 | 23 => 2,
        13 | 21 | 22 => 3,
        15 | 25 | 26 | 28 if ACTIVE == ClientProfile::WowForever => 4,
        26 if is_wand => 3,
        15 | 25 | 26 => 0,
        _ => return None,
    })
}

fn profession_group(item: &ItemInfo) -> Option<usize> {
    let place = item
        .inventory_type
        .checked_sub(29)
        .filter(|&place| place < 2)?;
    ACTIVE.uses_retail_model().then_some(place.into())
}

fn factor(kind: u8, item: &ItemInfo, level: u32) -> f64 {
    if !ACTIVE.shares_retail_12_api() || profession_group(item).is_some() {
        return 1.0;
    }
    let table = match kind {
        STAMINA => LevelTable::StaminaFactor,
        kind if is_rating(kind) => LevelTable::RatingFactor,
        _ => return 1.0,
    };
    let column = match item.inventory_type {
        13 | 15 | 17 | 21 | 22 | 25 | 26 => 1,
        12 => 2,
        2 | 11 => 3,
        _ => 0,
    };
    at_level(table, level, column).map_or(1.0, f64::from)
}

/// INFERRED (SimulationCraft): from dodge to expertise, versatility, mastery, bonus armor, multistrike, speed, leech
/// and avoidance.
fn is_rating(kind: u8) -> bool {
    matches!(kind, 13..=21 | 25..=37 | 40 | 49 | 50 | 59 | 61..=63)
}

#[cfg(test)]
mod tests;
