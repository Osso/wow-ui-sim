#[derive(Debug, Clone, Copy, PartialEq)]
pub struct UiMapAssignment {
    pub map_id: i32,
    pub area_id: u32,
    pub ui_min: [f32; 2],
    pub ui_max: [f32; 2],
    pub region_min: [f32; 2],
    pub region_max: [f32; 2],
}

pub static UI_MAP_ASSIGNMENTS: &[(u32, &[UiMapAssignment])] = &[];

pub fn get_ui_map_assignments(_ui_map_id: u32) -> Option<&'static [UiMapAssignment]> {
    None
}
