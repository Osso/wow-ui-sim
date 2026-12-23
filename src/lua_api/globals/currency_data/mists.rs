//! Mists currencies: the client's currency rows and the ones the character holds.

mod types;

use super::{CurrencyEntry, currency, currency_type_to_info, header, watched};
use crate::currencies::CurrencyTypeInfo;
use crate::lua_api::state::CurrencyInfo;
use std::collections::HashMap;
use types::{CATEGORIES, TYPES};

/// `CurrencyTradable` (CurrencyConstantsDocumentation.lua).
const FLAG_TRADEABLE: u32 = 1;
/// `Currency_100_Scaler` in the same table.
const FLAG_100_SCALER: u32 = 8;

/// A `CurrencyTypes` row.
struct MistsCurrencyType {
    id: i32,
    flags: u32,
    info: CurrencyTypeInfo,
}

const fn category(id: i32) -> CurrencyEntry {
    let mut index = 0;
    while index < CATEGORIES.len() {
        if CATEGORIES[index].0 == id {
            return header(CATEGORIES[index].1);
        }
        index += 1;
    }
    panic!("no such CurrencyCategory row")
}

/// A listed currency with its stored amount: hundredths for a scaled currency.
const fn held(id: i32, quantity: i32) -> CurrencyEntry {
    let mut index = 0;
    while index < TYPES.len() {
        let row = &TYPES[index];
        if row.id == id {
            let info = &row.info;
            return currency(
                id,
                info.name,
                quantity,
                info.max_quantity,
                info.icon_file_id,
                info.quality,
            );
        }
        index += 1;
    }
    panic!("no such CurrencyTypes row")
}

/// INFERRED scenario: the amounts, the watched rows and the category order.
pub(super) static CURRENCY_LIST: &[CurrencyEntry] = &[
    category(133),
    watched(held(738, 45)),
    held(697, 2),
    held(752, 1),
    watched(held(776, 2)),
    held(777, 3250),
    category(22),
    watched(held(395, 125_000)),
    held(396, 75_000),
    category(2),
    held(1901, 0),
    held(390, 0),
    category(1),
    held(402, 12),
    held(515, 3),
    held(241, 60),
];

pub(super) fn currency_types() -> HashMap<i32, CurrencyInfo> {
    TYPES
        .iter()
        .map(|row| {
            let info = CurrencyInfo {
                is_tradeable: row.flags & FLAG_TRADEABLE != 0,
                discovered: false,
                ..currency_type_to_info(row.id, &row.info)
            };
            (row.id, info)
        })
        .collect()
}

/// The first flags word of a currency, 0 for an unknown one.
pub(crate) fn currency_flags(id: i32) -> u32 {
    TYPES
        .iter()
        .find(|row| row.id == id)
        .map_or(0, |row| row.flags)
}

/// How many stored units one shown unit has.
fn stored_per_shown(id: i32) -> i32 {
    if currency_flags(id) & FLAG_100_SCALER != 0 {
        100
    } else {
        1
    }
}

/// The amount the client shows for a stored one. VERIFIED (clean room answer 110):
/// integer division, truncated toward zero.
pub(crate) fn shown_amount(id: i32, stored: i32) -> i32 {
    stored / stored_per_shown(id)
}

/// The stored amount of a price in shown units.
pub(crate) fn stored_amount(id: i32, shown: i64) -> i64 {
    shown * i64::from(stored_per_shown(id))
}
