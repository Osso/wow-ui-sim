//! Supplied unit-power bar visualization.
#[derive(Debug, Clone, PartialEq, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct UnitPowerBarRecord {
    pub shown_state: u32,
    pub bar_min: f64,
    pub bar_max: f64,
    pub bar_value: f64,
    pub tooltip: String,
    pub bar_value_text_type: u32,
    pub override_bar_text: String,
    pub override_bar_text_shown_type: u32,
    pub tooltip_loc: u32,
    pub fill_motion_type: u32,
    pub flash_blend_mode_type: u32,
    pub spark_blend_mode_type: u32,
    pub flash_moment_type: u32,
    pub widget_size_setting: f64,
    pub texture_kit: String,
    pub frame_texture_kit: String,
    pub has_timer: bool,
    pub order_index: f64,
    pub widget_tag: String,
    pub in_anim_type: u32,
    pub out_anim_type: u32,
    pub widget_scale: u32,
    pub layout_direction: u32,
    pub model_scene_layer: u32,
    #[serde(rename = "scriptedAnimationEffectID")]
    pub scripted_animation_effect_id: f64,
}
