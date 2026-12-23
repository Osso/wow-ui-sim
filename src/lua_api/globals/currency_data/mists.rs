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

/// Whether the client shows a hundredth of the stored amount.
pub(crate) fn scales_count(id: i32) -> bool {
    TYPES
        .iter()
        .any(|row| row.id == id && row.flags & FLAG_100_SCALER != 0)
}
