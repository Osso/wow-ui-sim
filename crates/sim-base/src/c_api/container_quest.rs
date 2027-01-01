#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ContainerItemQuestMetadata {
    pub is_quest_item: bool,
    pub quest_id: Option<i32>,
}
