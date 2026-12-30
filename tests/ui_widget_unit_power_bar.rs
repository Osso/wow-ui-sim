//! Original unit-power bar Setup over supplied data.
#![cfg(any(feature = "client-retail", feature = "client-ptr"))]
use crate::common::blizzard_addon_harness::{load_blizzard_addon_closure_into_env, new_blizzard_addon_env};
use wow_ui_sim::c_api::ui_widget_manager::{UnitPowerBarRecord, WidgetId, WidgetSetEntry, WidgetSetRecord};

#[test]
fn cached_unit_power_bar_setup_consumes_supplied_values() {
    let cache = wow_ui_sim::paths::default_blizzard_ui_addons_path().unwrap();
    let env = new_blizzard_addon_env(&cache);
    {
        let mut state = env.state().borrow_mut();
        state.ui_widget_inputs.unit_power_bars.insert(WidgetId::from_number(762623.0), UnitPowerBarRecord {
            shown_state: 1, bar_min: 10.0, bar_max: 100.0, bar_value: 60.0,
            tooltip: "Supplied power".into(), bar_value_text_type: 0, override_bar_text: String::new(),
            override_bar_text_shown_type: 0, tooltip_loc: 4, fill_motion_type: 0, flash_blend_mode_type: 0,
            spark_blend_mode_type: 0, flash_moment_type: 0,
            widget_size_setting: 2.0, texture_kit: "bastionanima-horizontal".into(), frame_texture_kit: String::new(),
            has_timer: false, order_index: 10.0, widget_tag: "power-bar".into(), in_anim_type: 0,
            out_anim_type: 0, widget_scale: 0, layout_direction: 1, model_scene_layer: 0, scripted_animation_effect_id: 0.0,
        });
        state.ui_widget_inputs.sets.insert(WidgetId::from_number(434.0), WidgetSetRecord {
            layout_direction: 0, vertical_padding: 0.0,
            widgets: vec![WidgetSetEntry { widget_id: 762623.0, widget_type: 23, unit_token: None }],
        });
    }
    wow_ui_sim::xml::register_intrinsic_templates();
    load_blizzard_addon_closure_into_env(&env, &cache, &["Blizzard_SharedXMLGame", "Blizzard_Fonts_Shared", "Blizzard_FrameEffects", "Blizzard_UIWidgets"], &[]);
    env.exec(r#"
        assert(Enum.UIWidgetVisualizationType.UnitPowerBar == 23)
        local container = CreateFrame('Frame', nil, UIParent, 'UIWidgetContainerTemplate')
        -- Clean-room answer 525: only a StatusBar has GetStatusBarTexture. This widget is a plain Frame, so the
        -- stock DisplayBarValue stops with this error after SetValue.
        local ok, err = pcall(container.RegisterForWidgetSet, container, 434)
        assert(not ok and err:match(':%d+: (.+)$') == "attempt to call method 'GetStatusBarTexture' (a nil value)", tostring(err))
        local widget = assert(container.widgetFrames[762623], 'power bar was not created')
        assert(widget:GetObjectType() == 'Frame' and widget.GetStatusBarTexture == nil)
        assert(widget.barMin == 10 and widget.barMax == 100 and widget.lastBarValue == 60)
        -- The atlas is 256 wide with an inset of 2: 2 + (60 - 10) / 90 * 252 = 142.
        assert(widget.fillTotalWidth == 256 and math.abs(widget.Fill:GetWidth() - 142) < 0.01, widget.Fill:GetWidth())
        local left, top, _, bottom, right = widget.Fill:GetTexCoord()
        assert(left == 0 and top == 0 and bottom == 1 and math.abs(right - 142 / 256) < 0.0001, right)
        assert(widget.tooltip == 'Supplied power')
        assert(C_UIWidgetManager.GetUnitPowerBarWidgetVisualizationInfo(999999) == nil)
    "#).unwrap();
    assert!(env.state().borrow().lua_errors.is_empty());
}
