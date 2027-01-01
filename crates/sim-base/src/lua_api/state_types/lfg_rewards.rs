//! Host-supplied LFG tooltip reward snapshots.

#[derive(Clone, Debug)]
pub struct LfgTooltipReward {
    pub reward_id: u32,
    pub quantity: i32,
    pub is_currency: bool,
}

#[derive(Clone, Debug, Default)]
pub struct LfgTooltipRewardGroup {
    pub dungeon_id: i32,
    pub dungeon_type_id: i32,
    /// INFERRED: supplied non-item components of this dungeon reward snapshot.
    pub done_today: bool,
    pub money_amount: i64,
    pub money_variance: i64,
    pub experience_gained: i32,
    pub experience_variance: i32,
    pub spell_id: Option<i32>,
    pub rewards: Vec<LfgTooltipReward>,
    pub shortage_rewards: [Vec<LfgTooltipReward>; 3],
}
