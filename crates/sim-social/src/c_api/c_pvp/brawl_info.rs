//! Re-exports the data-only active brawl types from state_types.

#[cfg(any(
    all(
        feature = "retail-12-0-5",
        any(feature = "profile-retail", feature = "client-ptr")
    ),
    feature = "client-wowforever"
))]
pub use crate::lua_api::state_types::data::pvp_brawl::PvpBrawlInfo;
