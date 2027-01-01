//! Currency data for the WoW UI simulator.
//!
//! Provides a static list of currencies with quantities for the token frame UI.
//! The list is hierarchical: headers group currencies into categories.

pub use sim_base::lua_api::globals::currency_data::CurrencyEntry;
use sim_base::lua_api::globals::currency_data::FOREVER_CURRENCY_TYPES;
#[cfg(feature = "client-mists")]
use sim_base::lua_api::globals::currency_data::currency_list;
#[cfg(not(feature = "client-mists"))]
use sim_base::lua_api::globals::currency_data::currency_list;
#[cfg(any(
    any(
        feature = "retail-12-1-5",
        feature = "client-wowforever",
        feature = "client-mists"
    ),
    not(any(modern_retail_api, feature = "client-mists"))
))]
pub use sim_base::lua_api::globals::currency_data::currency_list_size;
#[cfg(feature = "client-wowforever")]
pub(crate) use sim_base::lua_api::globals::currency_data::forever_currency_flags;
pub use sim_base::lua_api::globals::currency_data::get_currency_by_id;
#[cfg(any(
    any(
        feature = "retail-12-1-5",
        feature = "client-wowforever",
        feature = "client-mists"
    ),
    not(any(modern_retail_api, feature = "client-mists"))
))]
pub use sim_base::lua_api::globals::currency_data::get_currency_list_entry;
#[cfg(feature = "client-mists")]
pub mod mists;

/// Backpack (watched) currencies, returned as (index, entry) pairs.
pub fn backpack_currencies() -> impl Iterator<Item = &'static CurrencyEntry> {
    currency_list()
        .iter()
        .filter(|c| c.is_show_in_backpack && !c.is_header)
}

/// VERIFIED R88h222: Forever CurrencyTypes lookup is not the displayed token list.
pub(crate) fn forever_has_currency_type(id: i32) -> bool {
    FOREVER_CURRENCY_TYPES
        .iter()
        .any(|(row_id, _)| *row_id == id)
}
