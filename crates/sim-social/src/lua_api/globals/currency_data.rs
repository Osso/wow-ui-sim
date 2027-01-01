//! Currency data for the WoW UI simulator.
//!
//! Provides a static list of currencies with quantities for the token frame UI.
//! The list is hierarchical: headers group currencies into categories.

#[cfg(group_finder_api)]
pub use sim_base::lua_api::globals::currency_data::get_currency_by_id;
#[cfg(feature = "client-mists")]
pub mod mists;
