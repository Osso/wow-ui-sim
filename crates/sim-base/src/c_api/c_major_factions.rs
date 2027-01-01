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

mod data;
pub use data::FactionFontColor;
pub use data::MajorFactionData;
pub mod legacy_track;
pub mod renown_rewards;
pub use renown_rewards::RenownRewardInfo;
