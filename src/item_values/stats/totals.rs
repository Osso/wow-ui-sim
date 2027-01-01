//! All numbers of an item that `GetItemStats` and the comparison of items read.

use super::lines::shown_kind;
use super::names::{global_name, resistance_school};
use super::order::walk_place;
use super::{ItemStat, item_stats};
use crate::c_api::socket_types::socket_rows;
use crate::client_profile::ACTIVE;
use crate::item_values::lines::damage_per_second;
use crate::item_values::{WEAPON, item_values, row_resistances};
use crate::items::ItemInfo;
use crate::lua_api::SimState;

/// The order is that of the changes in a comparison (answers 339, 3 d, and 661, 15).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum TotalKind {
    DamagePerSecond,
    /// Armor is the first. The resistances follow it on Retail (VERIFIED), PTR and Forever (INFERRED), and are the
    /// last on the older clients (INFERRED).
    Stat(u16),
    /// The name of the socket type.
    Socket(String),
}

/// After armor (0) and the six resistances.
const FIRST_STAT: u16 = 7;

#[derive(Clone, Debug)]
pub(crate) struct Total {
    pub kind: TotalKind,
    /// The global string with its name, which is the key of `GetItemStats`.
    pub name: String,
    pub amount: f64,
}

pub(crate) fn totals(sim: &SimState, id: u32, item: &ItemInfo) -> Vec<Total> {
    let mut totals = value_totals(id, item);
    totals.extend(stat_totals(sim, id, item));
    totals.extend(row_resistances(id).map(|(school, amount)| resistance(school, amount)));
    totals.extend(socket_totals(item));
    totals.retain(|total| total.amount != 0.0);
    totals
}

fn value_totals(id: u32, item: &ItemInfo) -> Vec<Total> {
    let values = item_values(id, item, item.item_level);
    let mut totals = vec![Total {
        kind: TotalKind::Stat(0),
        name: "RESISTANCE0_NAME".into(),
        amount: values.armor.into(),
    }];
    if item.item_class == Some(WEAPON) {
        totals.push(Total {
            kind: TotalKind::DamagePerSecond,
            name: "ITEM_MOD_DAMAGE_PER_SECOND_SHORT".into(),
            amount: damage_per_second(&values).into(),
        });
    }
    totals
}

fn stat_totals(sim: &SimState, id: u32, item: &ItemInfo) -> Vec<Total> {
    let total = |stat: ItemStat| {
        if let Some(school) = resistance_school(stat.kind) {
            return Some(resistance(school, stat.amount));
        }
        let kind = shown_kind(sim, stat.kind).0;
        Some(Total {
            kind: TotalKind::Stat(FIRST_STAT + walk_place(kind).unwrap_or(kind.into())),
            name: global_name(kind)?,
            amount: stat.amount.into(),
        })
    };
    let stats = item_stats(id, item, item.item_level);
    stats.into_iter().filter_map(total).collect()
}

fn resistance(school: u8, amount: i32) -> Total {
    const LAST: u16 = u16::MAX - 7;
    let first = if ACTIVE.shares_retail_12_api() {
        0
    } else {
        LAST
    };
    Total {
        kind: TotalKind::Stat(first + u16::from(school)),
        name: format!("RESISTANCE{school}_NAME"),
        amount: amount.into(),
    }
}

fn socket_totals(item: &ItemInfo) -> impl Iterator<Item = Total> {
    let kinds = socket_rows(item, [0; 4]).into_iter();
    kinds.filter_map(|row| row.socket_type).map(|socket| Total {
        name: format!("EMPTY_SOCKET_{}", socket.to_uppercase()),
        kind: TotalKind::Socket(socket),
        amount: 1.0,
    })
}
