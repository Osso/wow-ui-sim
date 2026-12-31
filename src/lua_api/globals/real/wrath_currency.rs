//! Supplied one-level currency state of Wrath, Era and Anniversary; no modern catalog
//! inference.
mod api;
pub(crate) use api::register;

/// Wrath honor and arena points are currencies of the offer cost. INFERRED.
pub(crate) const HONOR_CURRENCY: u32 = 1901;
pub(crate) const ARENA_CURRENCY: u32 = 1900;

pub use crate::lua_api::state_types::data::wrath_currency::{
    CurrencyCategory, CurrencyListState, CurrencyToken,
};
