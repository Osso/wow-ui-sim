//! Original consumers selected by the profile's game TOCs.
#![cfg(any(feature = "client-retail", feature = "client-wowforever"))]

#[path = "common/selected_game_ui.rs"]
mod selected_game_ui;

use selected_game_ui::load_selected_game_ui;
use wow_ui_sim::lua_api::WowLuaEnv;

#[test]
fn protected_tooltip_rejects_insecure_combat_accessor() {
    let env = load_selected_game_ui("", &["Blizzard_SharedXMLGame", "Blizzard_GameTooltip"]);
    let allowed = read_spell_tooltip(&env, false);
    let blocked = read_spell_tooltip(&env, true);
    assert_eq!((allowed, blocked), ((true, true), (false, false)));
}

fn read_spell_tooltip(env: &WowLuaEnv, combat: bool) -> (bool, bool) {
    env.exec(&format!(
        "A_Admin.SetInCombat(false); GameTooltip:Hide(); GameTooltip:ClearHandlerInfo(); \
         A_Admin.SetFrameProtected('GameTooltip', true); A_Admin.SetInCombat({combat})"
    ))
    .unwrap();
    env.eval(
        r#"
        forceinsecure()
        local applied = GameTooltip:SetSpellByID(133)
        return applied == true, GameTooltip:GetTooltipData() ~= nil
        "#,
    )
    .expect("original tooltip accessor must return its result")
}

const REPORT_ORIGINAL_ERROR_LOCALS: &str = r#"
    local reports = {}
    AddLuaErrorHandler(function(message, stack, locals) reports[message] = locals end)
    local handler = geterrorhandler()
    local function outer()
        local outerEvidence = 'Silvermoon'
        local outerHeight = GetCallstackHeight()
        local function inner()
            local innerEvidence = 'Darnassus'
            SetErrorCallstackHeight(outerHeight)
            handler('outer-origin')
            SetErrorCallstackHeight(GetCallstackHeight())
            handler('inner-origin')
            SetErrorCallstackHeight(nil)
            return innerEvidence
        end
        return outerEvidence, inner()
    end
    outer()
    return reports['outer-origin'], reports['inner-origin']
"#;

#[test]
fn script_errors_reports_the_selected_origin_frame() {
    let env = load_selected_game_ui("", &["Blizzard_ScriptErrors"]);
    let (outer, inner): (String, String) = env
        .eval(REPORT_ORIGINAL_ERROR_LOCALS)
        .expect("original error handler must report both errors");
    assert!(outer.contains("outerEvidence = Silvermoon"), "{outer:?}");
    assert!(inner.contains("innerEvidence = Darnassus"), "{inner:?}");
}

#[cfg(feature = "client-wowforever")]
#[test]
fn forever_performance_tooltip_reports_native_zero_bandwidth() {
    let env = load_selected_game_ui("", &["Blizzard_PerformanceBar"]);
    let rows = [750, 1500].map(|rate| shows_native_download_bandwidth(&env, rate));
    assert_eq!(
        rows,
        [true, true],
        "bandwidth must not sample either supplied rate"
    );
}

#[cfg(feature = "client-wowforever")]
fn shows_native_download_bandwidth(env: &WowLuaEnv, rate: u32) -> bool {
    env.eval(&format!(
        r#"
        A_Admin.SetNetStats(128, {rate}, 47, 89)
        -- Set the superseded simulator input when proving the regression against the old producer.
        if A_Admin.SetAvailableBandwidth then A_Admin.SetAvailableBandwidth({rate}) end
        GameTooltip:Hide()
        MainMenuBarPerformanceBarFrame_OnEnter(MainMenuMicroButton.MainMenuBarPerformanceBar)
        local expected = string.format(MAINMENUBAR_BANDWIDTH_LABEL, 0)
        for index = 1, GameTooltip:NumLines() do
            local line = _G['GameTooltipTextLeft' .. index]
            if line and line:GetText() == expected then return true end
        end
        return false
        "#,
    ))
    .expect("original performance bar hover must build tooltip rows")
}
