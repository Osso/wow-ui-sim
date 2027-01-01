/// Wrath honor and arena points are currencies of the offer cost. INFERRED.
pub const HONOR_CURRENCY: u32 = 1901;
pub const ARENA_CURRENCY: u32 = 1900;

#[cfg(feature = "client-wrath")]
pub use crate::lua_api::state_types::data::wrath_currency::CurrencyCategory;
pub use crate::lua_api::state_types::data::wrath_currency::CurrencyListState;
#[cfg(feature = "client-wrath")]
pub use crate::lua_api::state_types::data::wrath_currency::CurrencyToken;
