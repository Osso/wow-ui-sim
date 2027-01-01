//! Supplied one-level currency state of Wrath, Era and Anniversary; no modern catalog
//! inference.
pub(crate) use sim_base::lua_api::globals::real::wrath_currency::ARENA_CURRENCY;
pub(crate) use sim_base::lua_api::globals::real::wrath_currency::HONOR_CURRENCY;
mod api;
pub(crate) use api::register;

pub use crate::lua_api::state_types::data::wrath_currency::CurrencyListState;
pub use crate::lua_api::state_types::data::wrath_currency::CurrencyToken;
