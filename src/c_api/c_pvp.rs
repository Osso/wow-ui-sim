pub(crate) use sim_social::c_api::c_pvp::register_admin;
pub(crate) use sim_social::c_api::c_pvp::register_c_pvp_surface;
pub mod area_poi;
// Supplied brawl model. The pinned Retail/PTR PvpInfoDocumentation.lua declares
// GetActiveBrawlInfo (:109), GetAvailableBrawlInfo (:255),
// GetSpecialEventBrawlInfo (:775) and the PvpBrawlInfo structure; the pinned
// WowForever documentation declares the same names at the same lines.
#[cfg(any(feature = "retail-12-0-5", feature = "client-wowforever"))]
pub mod available_brawl;
pub mod battlefield_vehicles;
pub mod match_observations;
pub(crate) mod outdoor_wait_state;
pub(crate) mod pvp_flag;
mod rated_rewards;
mod rated_season;
#[cfg(any(
    feature = "retail-12-1-5",
    feature = "client-wowforever",
    feature = "client-mists"
))]
pub(crate) mod rating_observations;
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
