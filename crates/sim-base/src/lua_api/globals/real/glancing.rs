#[derive(Debug, Clone, Copy, Default)]
pub struct GlancingInputs {
    pub main_hand_or_form_base_skill: u32,
    pub main_hand_or_form_skill_modifier: i32,
    pub adjusted_mode: bool,
    // None represents a missing class record; no class IDs are inferred.
    pub class_glancing_field: Option<i32>,
}
