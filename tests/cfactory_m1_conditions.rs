//! Generated-documentation contracts for the three explicitly temporary M1 conditions.
#![cfg(not(feature = "client-wrath"))]

use wow_ui_sim::lua_api::WowLuaEnv;

fn assert_documented_boolean(file: &str, namespace: &str, member: &str) {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        "APIDocumentation = { AddDocumentationTable = function(_, t) M1Documentation = t end }",
    )
    .unwrap();
    let path = wow_ui_sim::client_profile::blizzard_ui_addons_dir()
        .join("Blizzard_APIDocumentationGenerated")
        .join(file);
    let source = std::fs::read_to_string(path).expect("SETUP: active profile documentation");
    env.loader_env().exec(&source).unwrap();
    env.exec(&format!(
        r#"
        local declaration
        for _, entry in ipairs(M1Documentation.Functions) do
            if entry.Name == {member:?} then declaration = entry; break end
        end
        assert(declaration, 'SETUP: generated function declaration')
        assert(not declaration.Arguments or #declaration.Arguments == 0)
        assert(#declaration.Returns == 1)
        assert(declaration.Returns[1].Type == 'bool' and not declaration.Returns[1].Nilable)
        local values = {{_G[{namespace:?}][{member:?}]()}}
        assert(#values == 1 and type(values[1]) == 'boolean', 'documented nonnil boolean')
        assert(_G[{namespace:?}].M1UnknownMember == nil)
        assert(rawget(_G[{namespace:?}], 'M1UnknownMember') == nil)
        "#
    ))
    .unwrap();
}

#[test]
fn cfactory_m1_ranged_slot_documented_boolean() {
    assert_documented_boolean(
        "PaperDollInfoDocumentation.lua",
        "C_PaperDollInfo",
        "IsRangedSlotShown",
    );
}

#[cfg(any(
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary",
    feature = "client-wowforever"
))]
#[test]
fn cfactory_m1_hardcore_documented_boolean() {
    assert_documented_boolean(
        "GameRulesDocumentation.lua",
        "C_GameRules",
        "IsHardcoreActive",
    );
}

#[cfg(feature = "client-wowforever")]
#[path = "common/selected_game_ui.rs"]
mod selected_game_ui;

#[cfg(feature = "client-wowforever")]
#[test]
fn selected_minimap_diel_indicator_tracks_daylight_transitions() {
    let env = selected_game_ui::load_selected_game_ui("", &["Blizzard_Minimap"]);
    env.exec(
        r#"
        local background = assert(MinimapCluster.DielFrame.Background)
        assert(not C_DateAndTime.IsDayTime())
        assert(background:GetAtlas() == 'UI-HUD-Minimap-NightCycle')
        A_Admin.SetDayTime(true)
        assert(C_DateAndTime.IsDayTime())
        assert(background:GetAtlas() == 'UI-HUD-Minimap-DayCycle')
        A_Admin.SetDayTime(false)
        assert(not C_DateAndTime.IsDayTime())
        assert(background:GetAtlas() == 'UI-HUD-Minimap-NightCycle')
        assert(not pcall(A_Admin.SetDayTime, 1))
    "#,
    )
    .unwrap();
}

#[cfg(feature = "client-wowforever")]
#[test]
fn selected_gamepad_reticle_tracks_canvas_center() {
    let env = selected_game_ui::load_selected_game_ui("", &["Blizzard_Gamepad"]);
    env.exec(r#"
        A_Admin.SetUsingGamepad(true)
        A_Admin.FireEvent('INPUT_DEVICE_INTERFACE_TRANSITION', Enum.InputDeviceInterfaceType.Gamepad, Enum.InputDeviceInterfaceType.Mkb)
        assert(GamepadReticle:IsShown(), 'gamepad transition must show the original reticle')
        assert(GamepadReticle:IsEventRegistered('DISPLAY_SIZE_CHANGED'))
    "#).unwrap();
    for (width, height, fraction) in [(1024.0, 768.0, 0.25), (1600.0, 900.0, 0.75)] {
        env.exec(&format!("SetCVar('CursorCenteredYPos', '{fraction}')"))
            .unwrap();
        env.set_screen_size(width, height);
        env.exec(&format!(
            r#"
            local x, y = GetCursorCenterPosition()
            assert(x == {width}/2 and y == {height}*{fraction}, 'configured aim center')
            local point, relative, relativePoint, dx, dy = GamepadReticle:GetPoint()
            assert(point == 'CENTER' and relative == UIParent and relativePoint == 'BOTTOM')
            assert(dx == 0 and math.abs(dy * GamepadReticle:GetEffectiveScale() - y) < 0.01,
                'original reticle must update its anchor on display resize')
        "#
        ))
        .unwrap();
    }
}

#[cfg(feature = "client-wowforever")]
#[test]
fn cfactory_m1_daytime_documented_boolean() {
    assert_documented_boolean("DateAndTimeDocumentation.lua", "C_DateAndTime", "IsDayTime");
}
