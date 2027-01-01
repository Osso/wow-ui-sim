use std::collections::BTreeSet;

#[derive(Debug, Clone, Default)]
pub struct PetPresentation {
    pub food_types: Vec<String>,
    pub edible_items: BTreeSet<u32>,
    pub talent_tree: Option<String>,
    pub total_training_points: i32,
    pub used_training_points: i32,
    /// Zero denotes no supplied model scene.
    pub model_scene_id: u32,
}
