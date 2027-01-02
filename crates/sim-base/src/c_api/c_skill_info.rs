#[derive(Clone, Debug, Default)]
pub struct SkillLine {
    pub id: i32,
    pub name: String,
    pub header: bool,
    pub collapsed: bool,
    pub rank: i32,
    pub temp_points: i32,
    pub modifier: i32,
    pub max_rank: i32,
    pub abandonable: bool,
    pub step_cost: i32,
    pub rank_cost: i32,
    pub min_level: i32,
    pub cost_type: i32,
    pub parent_id: i32,
    pub category_id: i32,
    pub description: String,
}

#[derive(Debug, Default)]
pub struct SkillInfoState {
    pub lines: Vec<SkillLine>,
    pub selected_id: Option<i32>,
    /// The lines are the ones of the shipped session and follow the class, the level and the weapons.
    pub is_seeded: bool,
}

impl SkillInfoState {
    pub fn line(&self, id: i32) -> Option<&SkillLine> {
        self.lines.iter().find(|line| line.id == id && !line.header)
    }
}

impl SkillLine {
    /// With the temporary points; 0 at rank 0.
    pub fn base_rank(&self) -> i32 {
        match self.rank {
            0 => 0,
            rank => rank + self.temp_points,
        }
    }
}
