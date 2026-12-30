#![cfg(any(
    feature = "client-retail",
    feature = "client-wowforever",
    feature = "client-mists"
))]
//! Original consumers: Blizzard_UnitFrame/Mainline/TotemFrame.lua and, on Mists,
//! Blizzard_UnitFrame/Classic/TotemFrame.lua (Update, OnUpdate, OnClick).

use wow_ui_sim::lua_api::WowLuaEnv;

#[cfg(modern_retail_api)]
fn with_unit_frames(test: impl FnOnce(&WowLuaEnv)) {
    crate::common::blizzard_addon_harness::with_blizzard_addon_startup_shape(
        &["Blizzard_UnitFrame"],
        &[],
        |env, _| test(env),
    );
}

#[cfg(classic_client_api)]
fn with_unit_frames(test: impl FnOnce(&WowLuaEnv)) {
    test(&crate::common::panel_fixtures::setup_env());
}

const TOTEM_FRAME_LIFECYCLE: &str = r#"
    assert(TotemFrame and not TotemFrame:IsShown(), "original TotemFrame starts empty")
    A_Admin.SetManualClock(100)
    A_Admin.SetTotem(1, { name = "Searing Totem", startTime = 100, duration = 60, icon = 135825,
        modRate = 1, spellID = 3599, cannotDismiss = false })
    A_Admin.SetTotem(2, { name = "Earthbind Totem", startTime = 100, duration = 20, icon = 136102,
        modRate = 1, spellID = 2484, cannotDismiss = true })
    assert(TotemFrame:IsShown() and TotemFrame.activeTotems == 2, "two supplied totems shown")
    assert(GetTotemTimeLeft(1) == 60 and GetTotemTimeLeft(2) == 20 and GetTotemTimeLeft(3) == 0)
    assert(GetTotemCannotDismiss(1) == false and GetTotemCannotDismiss(2) == true)
    assert(GetTotemCannotDismiss(3) == nil, "empty slot has no dismissal flag")
    A_Admin.AdvanceTime(5)
    local buttons = {}
    for button in TotemFrame.totemPool:EnumerateActive() do buttons[button.slot] = button end
    assert(buttons[1].Duration:GetText() == format(SecondsToTimeAbbrev(55)), buttons[1].Duration:GetText())
    assert(buttons[2].Duration:GetText() == format(SecondsToTimeAbbrev(15)), buttons[2].Duration:GetText())
    if GetTotemDuration then -- not on Mists
        assert(GetTotemDuration(2):GetRemainingDuration() == 15)
    end
    buttons[2]:Click("RightButton")
    assert(GetTotemInfo(2) == true and TotemFrame.activeTotems == 2, "cannotDismiss blocks DestroyTotem")
    buttons[1]:Click("RightButton")
    assert(GetTotemInfo(1) == false and GetTotemTimeLeft(1) == 0, "right-click destroyed slot 1")
    assert(TotemFrame:IsShown() and TotemFrame.activeTotems == 1, "PLAYER_TOTEM_UPDATE refreshed")
    A_Admin.AdvanceTime(16)
    assert(GetTotemTimeLeft(2) == 0 and GetTotemCannotDismiss(2) == nil, "expired totem reads empty")
    A_Admin.SetTotem(2, nil)
    assert(not TotemFrame:IsShown(), "cleared slots hide the frame")
    assert(not pcall(A_Admin.SetTotem, 9, nil), "slot outside GetNumTotemSlots rejected")
    assert(not pcall(A_Admin.SetTotem, 1, { name = "x", startTime = 0, duration = 0, icon = 1,
        modRate = 1, spellID = 1, cannotDismiss = false }), "non-positive duration rejected")
    return true
"#;

#[test]
fn totem_frame_follows_time_left_dismissal_and_destroy() {
    with_unit_frames(|env| {
        let result: bool = env
            .eval(TOTEM_FRAME_LIFECYCLE)
            .expect("original TotemFrame consumer runs over supplied totems");
        assert!(result);
    });
}

const TOTEM_EXPIRY: &str = r#"
    A_Admin.SetManualClock(100)
    A_Admin.SetTotem(1, {name='Searing Totem', startTime=100, duration=12, icon=135825,
        modRate=1, spellID=3599, cannotDismiss=false})
    A_Admin.SetTotem(2, {name='Earthbind Totem', startTime=100, duration=5, icon=136102,
        modRate=1, spellID=2484, cannotDismiss=false})
    assert(TotemFrame:IsVisible() and TotemFrame.activeTotems == 2)
    A_Admin.AdvanceTime(5)
    assert(TotemFrame:IsVisible() and TotemFrame.activeTotems == 1, 'expiry must remove Earthbind')
    for button in TotemFrame.totemPool:EnumerateActive() do assert(button.slot == 1) end
    A_Admin.AdvanceTime(7)
    assert(not TotemFrame:IsShown() and TotemFrame.activeTotems == 0, 'last expiry must hide the original frame')
"#;

#[test]
fn totem_frame_removes_each_slot_at_its_deadline() {
    with_unit_frames(|env| {
        env.exec(TOTEM_EXPIRY).unwrap();
    });
}
