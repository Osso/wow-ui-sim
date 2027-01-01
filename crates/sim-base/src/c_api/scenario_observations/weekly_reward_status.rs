#[derive(Debug, Default, serde::Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct WeeklyRewardStatus {
    pub rewards_generated: bool,
    pub weekly_chest_retired: bool,
}
