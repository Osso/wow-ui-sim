pub(super) use sim_base::c_api::c_garrison_talents::model::Ability;
pub(super) use sim_base::c_api::c_garrison_talents::model::ActiveResearch;
#[cfg(any(feature = "client-wowforever", feature = "retail-12-1-5"))]
pub(crate) use sim_base::c_api::c_garrison_talents::model::Catalog;
pub(crate) use sim_base::c_api::c_garrison_talents::model::ProgressSnapshot;
pub(super) use sim_base::c_api::c_garrison_talents::model::Rank;
pub(super) use sim_base::c_api::c_garrison_talents::model::Socket;
pub(super) use sim_base::c_api::c_garrison_talents::model::Talent;
pub(super) use sim_base::c_api::c_garrison_talents::model::TalentProgress;
pub(super) use sim_base::c_api::c_garrison_talents::model::Tree;
#[derive(Default)]
pub(super) struct TalentView {
    pub id: i64,
    pub row: Talent,
    pub progress: TalentProgress,
    pub now: i64,
}

impl TalentView {
    pub fn max_rank(&self) -> i64 {
        self.row.ranks.len() as i64
    }

    pub fn researched(&self) -> bool {
        self.max_rank() > 0 && self.progress.rank >= self.max_rank()
    }

    pub fn is_being_researched(&self) -> bool {
        self.research_times().2 > 0
    }

    pub fn next_rank(&self) -> Option<&Rank> {
        self.row
            .ranks
            .iter()
            .find(|row| row.index == self.progress.rank)
    }

    pub fn current_perk_spell(&self) -> i64 {
        let current_index = self.progress.rank.saturating_sub(1).max(0);
        self.row
            .ranks
            .iter()
            .find(|row| row.index == current_index)
            .map_or(0, |row| row.perk_spell_id)
    }

    pub fn research_times(&self) -> (i64, i64, i64) {
        if let Some(research) = &self.progress.active_research {
            let remaining = research.remaining(self.now);
            if remaining > 0 {
                return (research.duration, research.start_time, remaining);
            }
        }
        (self.next_rank().map_or(0, |rank| rank.duration), 0, 0)
    }
}
