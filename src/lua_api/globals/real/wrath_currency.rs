//! Supplied one-level Wrath currency state; no modern catalog inference.
#[cfg(feature = "client-wrath")]
mod api;
#[cfg(feature = "client-wrath")]
pub(crate) use api::register;

pub use crate::lua_api::state_types::data::wrath_currency::{
    CurrencyCategory, CurrencyListState, CurrencyToken,
};
