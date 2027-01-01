use std::collections::BTreeMap;

#[derive(Debug, Default)]
pub struct Experience {
    pub level: i32,
    pub current: i32,
    pub maximum: i32,
}

#[derive(Clone, Debug)]
pub struct TaleProgress {
    pub quest_id: i32,
    pub description: String,
    pub completed: bool,
}

#[derive(Debug, Default)]
pub struct TaleboundState {
    /// `None` until the first change.
    pub scribe_class: Option<i32>,
    /// The class of a request that the server did not answer yet.
    pub requested_class: Option<i32>,
    pub clear_requested: bool,
    pub experience: Experience,
    pub has_active_tale: bool,
    pub progress: Vec<TaleProgress>,
    pub stat_points: BTreeMap<i32, f64>,
    pub visual_kits: Vec<i32>,
    pub melee_hit_chance_taken: f64,
}
