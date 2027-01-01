use std::collections::HashMap;

/// Exact host-declared amounts; no cap arithmetic or synthetic reward values.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct QuestRewardFavor {
    pub amount: f64,
    pub cycle_capped_amount: f64,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct QuestFavorState {
    pub rewards: HashMap<u32, QuestRewardFavor>,
    /// INFERRED explicit nil-query context; never consult selected_quest_log_id.
    pub context_quest_id: Option<u32>,
}
