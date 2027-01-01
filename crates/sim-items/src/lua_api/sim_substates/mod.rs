//! Small admin-facing SimState sub-structs — separated from
//! `state.rs` so the main `SimState` definition + default/new machinery
//! stays readable.
//!
//! Everything here is a data holder owned by `SimState`: the public
//! API surface for each struct is defined by `A_Admin.Set*` setters
//! and the corresponding `C_*`/global probes in `lua_api::globals`.

#[cfg(not(feature = "client-wrath"))]
pub use sim_base::lua_api::sim_substates::LootMethodState;
pub use sim_base::lua_api::sim_substates::TradeBagOffer;
pub use sim_base::lua_api::sim_substates::TradeState;
pub mod archaeology;
pub mod quest_log;
pub mod viewed_artifact;

pub use archaeology::ArchaeologyRace;
pub use archaeology::SelectedArtifact;
pub use quest_log::QuestLogState;
pub use quest_log::QuestRewardCurrency;
pub use viewed_artifact::ArtifactAppearanceInfo;
pub use viewed_artifact::ArtifactArtInfo;
pub use viewed_artifact::ArtifactPowerInfo;
pub use viewed_artifact::ColorRgb;
pub use viewed_artifact::RelicSlotInfo;
