use std::collections::{HashMap, HashSet};

/// INFERRED: unset policy denies eligibility and marks no restricted activities.
#[derive(Debug, Default)]
pub struct EndgameEditPolicy {
    pub player_valid: bool,
    pub authenticated: bool,
    pub category_authentication: HashMap<u32, bool>,
    pub restricted_activities: std::collections::HashSet<u32>,
    pub listing_requirements: ListingRequirements,
}

#[derive(Debug, Default, serde::Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct ListingRequirements {
    pub auto_accept_activities: HashSet<u32>,
    pub dungeon_score_cap: Option<u32>,
    pub pvp_rating_caps: HashMap<u32, u32>,
}
