//! Group / unit-query globals backed by `SimState`.
//!
//! Mirrors `unit_api_extra.rs`'s mlua implementations so that
//! `A_Admin.SetPartySize(N)` actually makes `UnitExists("party1")`,
//! `IsInGroup()`, `GetNumGroupMembers()`, `UnitName("party1")`,
//! `UnitClass("party1")`, and `UnitLevel("party1")` report real
//! simulated state. Without these overrides the env_init.rs stubs keep
//! returning the player/default values, and PartyFrame never leaves its
//! XML placeholder path.
//!
//! Called once from `admin::register_all` after the A_Admin table
//! is installed, so the globals are in place before any addon script runs.
//!
//! Registering these here keeps the admin module focused on the
//! A_Admin RustFn table; group/unit queries have different semantics and
//! share no code with it.

#[cfg(any(
    any(feature = "retail-12-1-5", feature = "client-wowforever"),
    modern_retail_api
))]
pub(crate) use sim_base::lua_api::globals::group_queries::active_party_count;
pub(crate) use sim_base::lua_api::globals::group_queries::existing_unit_level;
#[cfg(feature = "client-wrath")]
pub(crate) use sim_base::lua_api::globals::group_queries::unit_exists_in_state;
#[path = "group_queries_relationships.rs"]
pub mod relationships;
