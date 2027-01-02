use crate::c_api::item_descriptor::scaling::spell_level_range;
use crate::client_profile::ACTIVE;

/// The requirements of a guide. VERIFIED (clean room answer 678): the client reads them from its tables.
/// Retail and PTR: the `GlobalPlayerConditionSet` with `What` 22 has one `PlayerCondition`, 83160, with the
/// achievement 978, no modifier tree and the content tuning 2145. Forever 70707 has neither row.
fn guide_requirements() -> (Option<u32>, Vec<u32>) {
    const CONTENT_TUNING: u32 = 2145;
    if !ACTIVE.uses_retail_model() {
        return (None, Vec::new());
    }
    let range = spell_level_range(CONTENT_TUNING, ACTIVE.current_expansion_level());
    (range.map(|(lowest, _)| lowest as u32), vec![978])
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
        let (level, required_achievements) = guide_requirements();
        Self {
            level,
            required_achievements,
            optional_achievements: Vec::new(),
            optional_completion_count: 0,
            newcomer: false,
            restricted: true,
            status: 0,
            remote_statuses: Default::default(),
        }
    }
}
