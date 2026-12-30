//! Queries that the Settings code of Mists, Era and Anniversary calls. Each one
//! was a nil call inside a `secureexecuterange` callback, so the panel lost rows.

#![cfg(any(
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary"
))]

use wow_ui_sim::lua_api::WowLuaEnv;

fn run(code: &str) {
    WowLuaEnv::new()
        .expect("Failed to create Lua environment")
        .exec(code)
        .unwrap();
}

#[test]
fn language_settings_read_the_available_locales() {
    run(r#"
        local locales = { GetAvailableLocales() }
        assert(#locales > 1 and locales[1] == "enUS", #locales)
    "#);
}

/// The Apply button of the Settings panel restarts the graphics; the key binding changes the window.
#[test]
fn graphics_settings_restart_the_graphics_and_change_the_window() {
    let env = WowLuaEnv::new().expect("Failed to create Lua environment");
    env.exec(
        r#"
        local frame = CreateFrame("Frame")
        frame:RegisterEvent("GX_RESTARTED")
        frame:SetScript("OnEvent", function() Restarted = true end)
        RestartGx()
        assert(not Restarted, "the restart comes after the call")
        local before = GetCVar("gxMaximize")
        ToggleWindowed()
        assert(GetCVar("gxMaximize") ~= before)
        ToggleWindowed()
        assert(GetCVar("gxMaximize") == before)
        "#,
    )
    .unwrap();
    env.process_timers().unwrap();
    env.exec("assert(Restarted)").unwrap();
}

#[test]
fn a_cinematic_window_without_a_scene_has_nothing_to_cancel() {
    run("assert(CanCancelScene() == false); CancelScene(); MouseOverrideCinematicDisable(true)");
}

#[test]
fn social_settings_read_the_mute_state() {
    run("assert(C_SocialRestrictions.IsMuted() == false)");
}

#[test]
fn settings_registrar_reports_loaded_settings() {
    run(r#"
        local frame, loaded = CreateFrame("Frame"), 0
        frame:RegisterEvent("SETTINGS_LOADED")
        frame:SetScript("OnEvent", function() loaded = loaded + 1 end)
        C_SettingsUtil.NotifySettingsLoaded()
        assert(loaded == 1, loaded)
    "#);
}

#[test]
fn audio_assist_settings_read_the_voice_connection() {
    run("assert(C_VoiceChat.IsVoiceChatConnected() == false)");
}

#[cfg(feature = "client-mists")]
#[test]
fn graphics_settings_read_the_high_res_texture_toggle() {
    run(r#"
        SetCVar("useHighResTextures", "0")
        assert(C_BattleNet.CanToggleHighResTexturesWithoutClientReload() == false)
        C_BattleNet.InstallHighResTextures()
        assert(C_BattleNet.CanToggleHighResTexturesWithoutClientReload() == true)
    "#);
}

#[test]
fn classic_clients_have_no_cvar_for_settings_they_cannot_name() {
    run(r#"
        for name, label in pairs({
            showInGameNavigation = "SHOW_IN_GAME_NAVIGATION",
            empowerTapControls = "SETTING_EMPOWERED_SPELL_INPUT",
            ActionButtonUseKeyHeldSpell = "PRESS_AND_HOLD_CASTING_OPTION",
        }) do
            assert(_G[label] == nil, label)
            assert(C_CVar.GetCVar(name) == nil, name)
            SetCVar(name, "1")
            assert(C_CVar.GetCVar(name) == nil, "a stored value: " .. name)
        end
    "#);
}

#[test]
fn communities_frame_calls_its_club_queries() {
    run(r#"
        assert(C_Club.IsAccountMuted("1") == false)
        assert(type(C_Club.FocusStream) == "function")
        C_Club.ClearClubPresenceSubscription()
        assert(type(C_ClubFinder.GetPlayerApplicantLocaleFlags()) == "number")
    "#);
}

#[test]
fn macro_lines_go_to_the_installed_line_callback() {
    run(r#"
        local set = C_Macro.SetMacroExecuteLineCallback
        assert(set, "the loader must not have consumed the setter in a bare environment")
        local lines = {}
        set(function(line) lines[#lines + 1] = line end)
        C_Macro.RunMacroText("/target player\n#show\n/focus")
        assert(table.concat(lines, ",") == "/target player,/focus", table.concat(lines, ","))
    "#);
}
