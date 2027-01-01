use crate::client_profile::{ACTIVE, ClientProfile};

/// "3000 Quests Completed". INFERRED from player news: since patch 9.1.5 a guide needs the maximum
/// level, which the stock window reads from a nil level, and this achievement. The achievement table
/// of Forever does not have it.
fn guide_achievements() -> Vec<u32> {
    match ACTIVE {
        ClientProfile::WowForever => Vec::new(),
        _ => vec![978],
    }
}

#[derive(Debug, Clone, serde::Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct Mentorship {
    pub level: Option<u32>,
    pub required_achievements: Vec<u32>,
    pub optional_achievements: Vec<u32>,
    pub optional_completion_count: u32,
    pub newcomer: bool,
    pub restricted: bool,
    pub status: u32,
    pub remote_statuses: std::collections::BTreeMap<String, u32>,
}

impl Default for Mentorship {
    fn default() -> Self {
        Self {
            level: None,
            required_achievements: guide_achievements(),
            optional_achievements: Vec::new(),
            optional_completion_count: 0,
            newcomer: false,
            restricted: true,
            status: 0,
            remote_statuses: Default::default(),
        }
    }
}
