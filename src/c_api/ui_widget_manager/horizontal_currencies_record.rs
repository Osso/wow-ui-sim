//! Complete supplied HorizontalCurrenciesWidgetVisualizationInfo.
//! Cached Retail/PTR schema; no inferred defaults or native catalog.
use super::UiWidgetCurrencyRecord;

#[derive(Debug, Clone, PartialEq, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct HorizontalCurrenciesRecord {
    pub shown_state: u32,
    pub currencies: Vec<UiWidgetCurrencyRecord>,
    pub tooltip_loc: u32,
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
