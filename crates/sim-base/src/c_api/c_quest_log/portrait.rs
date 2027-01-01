#[derive(Debug, Clone)]
pub struct QuestLogPortrait {
    pub display_id: i32,
    pub text: String,
    pub name: String,
    pub mount_display_id: u32,
    pub model_scene_id: Option<u32>,
}
