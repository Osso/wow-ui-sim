//! `C_MajorFactions` Renown surface consumed by
//! `Blizzard_ActionBar/Shared/ReputationBar.lua`.
//!
//! State sources:
//!
//! - `state.major_factions: HashMap<factionID, MajorFactionData>` —
//!   `GetMajorFactionData(factionID)` returns the matching row, or nil when
//!   the id isn't registered. `ReputationStatusBarMixin:Update` reads
//!   `renownLevel` / `renownLevelThreshold` to drive the bar's blue Renown
//!   look.
//! - `state.major_faction_renown_levels: HashMap<factionID, Vec<RenownLevelInfo>>`
//!   — `GetRenownLevels(factionID)` returns a Lua sequence built from the
//!   matching vec. The mixin uses the **last** entry's `level` to clamp the
//!   bar via `:GetMaxLevel()`. An unknown id yields an empty sequence.

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) use sim_quests::c_api::c_major_factions::register_admin;
pub(crate) use sim_quests::c_api::c_major_factions::register_c_major_factions_surface;
mod data;
#[cfg(ptr_forever_api)]
pub use data::ProgressionCaps;
pub use data::{FactionFontColor, MajorFactionData, RenownHighlightInfo};
mod renown_admin;
mod renown_rewards;
pub(crate) use renown_admin::register_admin as register_renown_admin;
pub use renown_rewards::RenownRewardInfo;
