//! Supplied one-level currency state of Wrath, Era and Anniversary; no modern catalog
//! inference.
mod api;
pub(crate) use api::register;

pub use crate::lua_api::state_types::data::wrath_currency::{
    CurrencyCategory, CurrencyListState, CurrencyToken,
};
