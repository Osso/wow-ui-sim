/// INFERRED supplied quest-specific reward presentation (not generic spell metadata).
#[derive(Clone, Debug)]
pub struct QuestRewardSpellInfo {
    pub texture: u32,
    pub name: String,
    pub garrison_follower_id: Option<u32>,
    pub is_trade_skill: bool,
    pub is_spell_learned: bool,
    pub hide_spell_learn_text: bool,
    pub is_boost_spell: bool,
    pub generic_unlock: bool,
    pub reward_type: u32,
}
