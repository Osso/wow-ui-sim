#[derive(Debug, Clone, PartialEq, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ActivityTierProgress {
    #[serde(rename = "activityTierID")]
    pub activity_tier_id: u32,
    pub difficulty: u32,
    pub num_points: u32,
}
