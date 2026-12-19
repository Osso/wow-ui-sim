//! Traveler's Log data supplied by the simulator host, not a live rotation feed.
mod admin;
mod lua;
pub(crate) use admin::register_admin;
pub(crate) use lua::register;

pub(crate) fn active() -> bool {
    use crate::client_profile::{ACTIVE, ClientProfile};
    matches!(ACTIVE, ClientProfile::Retail | ClientProfile::WowForever)
}

pub use crate::lua_api::state_types::data::perks_activities::{
    PerksActivities, PerksActivity, PerksCondition, PerksCriteria, PerksRequirement, PerksThreshold,
};
