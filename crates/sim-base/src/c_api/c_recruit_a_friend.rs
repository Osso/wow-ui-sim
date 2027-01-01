use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, Default)]
pub struct SummonFriendCooldown {
    pub start_time_seconds: f64,
    pub duration_seconds: f64,
    pub enable_cooldown_timer: bool,
}

/// Supplied no-reward RAF version. Ordering and numeric values are caller inputs.
#[derive(Debug, Clone)]
pub struct RafVersionInfo {
    pub raf_version: i32,
    pub lifetime_months: i32,
    pub spent_months: i32,
    pub available_months: i32,
    pub num_recruits: i32,
    pub num_affordable_rewards: i32,
}

#[derive(Debug, Default)]
pub struct RafService {
    pub activities: BTreeMap<(String, u32), RafActivity>,
    pub activity_claim_request: Option<(String, u32)>,
    pub link_generation_allowed: bool,
    pub link_generation_pending: bool,
    pub reward_claim_pending: Option<i32>,
}

#[derive(Debug)]
pub struct RafActivity {
    pub requirements: Vec<String>,
    pub claimable: bool,
}
