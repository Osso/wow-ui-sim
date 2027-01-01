use std::collections::BTreeSet;

#[derive(Clone, Debug, Default)]
pub struct EditorObservations {
    pub disabled_preview_modes: BTreeSet<i32>,
    pub dye_removal_count: u32,
    pub basic_exterior_selected: bool,
    pub recent_dyes: Vec<u32>,
    pub door_has_attached_decor: bool,
    pub exterior_hovered: bool,
    pub fixture_hovered: bool,
}
