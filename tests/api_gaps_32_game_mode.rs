#![cfg(any(feature = "client-retail", feature = "client-wowforever"))]

use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::screen::ScreenKind;

#[test]
fn game_mode_realm_cancel_restores_selected_radio_button() {
    let env = load_game_mode_select();
    env.exec(CASE).unwrap();
}

fn load_game_mode_select() -> WowLuaEnv {
    let ui = wow_ui_sim::blizzard_ui_sync::default_cache_addons_path().unwrap();
    let env = crate::common::blizzard_addon_harness::new_blizzard_addon_env(&ui);
    env.set_screen_mode(ScreenKind::CharacterSelect);
    for (_, toc) in
        wow_ui_sim::loader::discover_blizzard_addons_for_screen(&ui, ScreenKind::CharacterSelect)
    {
        wow_ui_sim::loader::load_addon(&env.loader_env(), &toc).unwrap();
    }
    env
}

const CASE: &str = r#"
    local frame = CreateFromMixins(GameModeFrameMixin)
    frame.buttonGroup = CreateRadioButtonGroup()
    local a = CreateFrame('Button', nil, UIParent, 'GameModeButtonTemplate')
    local b = CreateFrame('Button', nil, UIParent, 'GameModeButtonTemplate')
    a.gameModeRecordID, b.gameModeRecordID = 7, 8
    frame.buttonGroup:AddButton(a)
    frame.buttonGroup:AddButton(b)
    SetCVar('currentGameMode', 7)
    frame:OnRealmListCancel()
    assert(a:IsSelected() and not b:IsSelected())
    SetCVar('currentGameMode', 8)
    frame:OnRealmListCancel()
    assert(b:IsSelected() and not a:IsSelected())
"#;

/// Without a value of the CVar, Forever has its own mode.
#[test]
fn the_current_mode_without_a_cvar_value_is_the_mode_of_the_client() {
    let mode = WowLuaEnv::new()
        .unwrap()
        .eval::<i32>("return C_GameRules.GetCurrentGameModeRecordID()")
        .unwrap();
    let expected = if cfg!(feature = "client-wowforever") {
        15
    } else {
        -1
    };
    assert_eq!(mode, expected);
}
