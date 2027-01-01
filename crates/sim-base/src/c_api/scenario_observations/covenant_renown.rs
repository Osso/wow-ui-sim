use super::Observations;
use std::collections::BTreeMap;

#[derive(Debug, Default)]
pub struct Progress {
    pub level: u32,
    pub levels: Vec<Level>,
    pub weekly_capped: bool,
    pub catch_up: bool,
}

#[derive(Clone, Copy, Debug)]
pub struct Level {
    pub level: u32,
    pub locked: bool,
    pub milestone: bool,
    pub capstone: bool,
}

#[derive(Clone, Debug)]
pub struct Reward {
    pub numbers: Vec<(&'static str, u32)>,
    pub text: Vec<(&'static str, String)>,
}

#[derive(Debug, Default)]
pub struct CovenantRenown {
    pub active_id: u32,
    pub progress: BTreeMap<u32, Progress>,
    pub rewards: BTreeMap<(u32, u32), Vec<Reward>>,
}

impl CovenantRenown {
    pub fn active_progress(&self) -> Option<&Progress> {
        self.progress.get(&self.active_id)
    }
}

impl Observations {
    /// The covenant of the player, 0 without one.
    pub fn active_covenant(&self) -> u32 {
        self.covenant_renown.active_id
    }
}
