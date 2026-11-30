//! Retail demo entrance background. The native runtime association with a
//! widget set is unknown; 5501 is the existing simulator fixture set ID.
use super::SimState;
use crate::c_api::ui_widget_manager::{
    TextureAndTextRecord, WidgetId, WidgetSetEntry, WidgetSetRecord,
};

impl SimState {
    pub(super) fn seed_scenario_delve_background(&mut self) {
        // Retail 70783 UiWidget 5698 -> UiWidgetVisualization 2351 ->
        // UiTextureKit 5603. ParentSetID is zero in the source row.
        let widget = WidgetId::from_number(5698.0);
        self.ui_widget_inputs.sets.insert(
            WidgetId::from_number(5501.0),
            WidgetSetRecord {
                layout_direction: 0,
                vertical_padding: 0.0,
                widgets: vec![WidgetSetEntry {
                    widget_id: 5698.0,
                    widget_type: 12, // Enum.UIWidgetVisualizationType.TextureAndText
                    unit_token: None,
                }],
            },
        );
        self.ui_widget_inputs
            .texture_and_text
            .insert(widget, fungal_folly_visualization());
    }
}

fn fungal_folly_visualization() -> TextureAndTextRecord {
    TextureAndTextRecord {
        shown_state: 1,
        text: String::new(),
        tooltip: String::new(),
        tooltip_loc: 0,
        text_size_type: 0,
        text_format_type: 0,
        update_anim_type: 0,
        widget_size_setting: 0.0,
        texture_kit: String::new(),
        frame_texture_kit: "delve-entrance-background-fungal-folly".into(),
        has_timer: false,
        order_index: 0.0,
        widget_tag: "delveBackground".into(),
        in_anim_type: 0,
        out_anim_type: 0,
        widget_scale: 0,
        layout_direction: 0,
        model_scene_layer: 0,
        scripted_animation_effect_id: 0.0,
    }
}
