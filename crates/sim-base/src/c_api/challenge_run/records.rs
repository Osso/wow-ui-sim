use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Holder {
    Guild,
    Realm,
}

#[derive(Debug, Clone)]
pub struct Member {
    pub name: String,
    pub class_index: i32,
    pub spec_id: u32,
}

#[derive(Debug, Clone)]
pub struct BestTime {
    pub duration_ms: i32,
    pub members: Vec<Member>,
}

#[derive(Debug, Clone, Copy)]
pub struct Reward {
    pub id: i32,
    pub quantity: i32,
    pub is_currency: bool,
}

#[derive(Debug, Default)]
pub struct ChallengeRecords {
    pub best_times: BTreeMap<(Holder, i32), BestTime>,
    /// By challenge ID and medal.
    pub rewards: BTreeMap<(i32, i32), Vec<Reward>>,
}
