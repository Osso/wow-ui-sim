pub mod area_poi;
// Supplied brawl model. The pinned Retail/PTR PvpInfoDocumentation.lua declares
// GetActiveBrawlInfo (:109), GetAvailableBrawlInfo (:255),
// GetSpecialEventBrawlInfo (:775) and the PvpBrawlInfo structure; the pinned
// WowForever documentation declares the same names at the same lines.
#[cfg(any(feature = "retail-12-0-5", feature = "client-wowforever"))]
pub mod available_brawl;
pub mod battlefield_vehicles;
pub mod match_observations;
pub mod outdoor_wait_state;
pub mod pvp_flag;
pub mod rated_rewards;
pub mod rated_season;
#[cfg(any(
    feature = "retail-12-1-5",
    feature = "client-wowforever",
    feature = "client-mists"
))]
pub mod rating_observations;
pub mod reward_cache;
pub(crate) mod skirmish;
pub mod war_mode;
pub use outdoor_wait_state::OutdoorPvpWorldState;

pub use crate::lua_api::state_types::data::pvp_fields::ArenaOpponent;

pub use crate::lua_api::state_types::data::pvp_fields::BattlegroundEnlistmentInputs;
#[cfg(any(feature = "retail-12-0-5", feature = "client-wowforever"))]
mod brawl_info;
#[cfg(any(feature = "retail-12-0-5", feature = "client-wowforever"))]
pub use brawl_info::{PvpBrawlInfo, SpecialEventBrawlInfo};

pub mod catalog;

pub use crate::lua_api::state_types::data::pvp_fields::TrainingGroundKind;
