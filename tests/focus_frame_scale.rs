//! The startup replay of Edit Mode settings gives FocusFrame the scale of Blizzard's own
//! update. Wrath has no Edit Mode.
#![cfg(not(feature = "client-wrath"))]

use crate::common;
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::screen::ScreenKind;
use wow_ui_sim::startup::fire_startup_events_for_screen;

const APPLY_SYSTEM_ANCHORS: &str =
    include_str!("../src/lua_api/workarounds/editmode/apply_system_anchors.lua");

/// The scale of FocusFrame, and the effective scales of its target-of-target and spell
/// bar relative to UIParent.
fn focus_frame_scales(env: &WowLuaEnv) -> [f64; 3] {
    let (frame, target, spell_bar): (f64, f64, f64) = env
        .eval(
            r#"
            local ui = UIParent:GetEffectiveScale()
            return FocusFrame:GetScale(),
                FocusFrameToT:GetEffectiveScale() / ui,
                FocusFrameSpellBar:GetEffectiveScale() / ui
            "#,
        )
        .expect("read focus frame scales");
    [frame, target, spell_bar]
}

fn assert_focus_frame_scales(env: &WowLuaEnv, expected: [f64; 3], step: &str) {
    let actual = focus_frame_scales(env);
    let matches = actual
        .iter()
        .zip(expected)
        .all(|(actual, expected)| (actual - expected).abs() < 1e-4);
    assert!(matches, "{step}: expected {expected:?}, got {actual:?}");
}

/// Blizzard's own update of FocusFrame gives the reference scales.
fn assert_vendor_focus_frame_scales(env: &WowLuaEnv, expected: [f64; 3]) {
    env.exec("EditModeManagerFrame:UpdateSystem(FocusFrame, true)")
        .expect("vendor focus frame update");
    assert_focus_frame_scales(env, expected, "vendor UpdateSystem");
}

/// TargetFrame.lua SetSmallSize scales the frame by 0.75 and its two children by 1.333.
/// UpdateSystemSettingFrameSize does not set a scale while UseLargerFrame is off.
#[test]
fn startup_keeps_the_vendor_focus_frame_scale() {
    test_timeout! {
        let env = WowLuaEnv::new().expect("fresh pre-addon environment");
        common::load_game_startup_inventory(&env);
        env.apply_post_load_workarounds();
        fire_startup_events_for_screen(&env, ScreenKind::Game);
        let small = [0.75, 0.75 * 1.333, 0.75 * 1.333];
        assert_focus_frame_scales(&env, small, "startup with UseLargerFrame off");
        assert_vendor_focus_frame_scales(&env, small);

        env.exec(
            r#"
            local setting = Enum.EditModeUnitFrameSetting
            local values = { [setting.UseLargerFrame] = 1, [setting.FrameSize] = 4 }
            local info = EditModeManagerFrame:GetActiveLayoutSystemInfo(
                FocusFrame.system, FocusFrame.systemIndex)
            for _, entry in ipairs(info.settings) do
                entry.value = values[entry.setting] or entry.value
            end
            FocusFrame:MarkAllSettingsDirty()
            "#,
        )
        .expect("select the larger focus frame at 120 percent");
        env.exec(APPLY_SYSTEM_ANCHORS).expect("replay the layout");
        let large = [1.2; 3];
        assert_focus_frame_scales(&env, large, "replay with UseLargerFrame on");
        assert_vendor_focus_frame_scales(&env, large);
    }
}
