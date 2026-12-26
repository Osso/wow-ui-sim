#![cfg(feature = "client-wrath")]

use crate::common;

/// The options panels copy each CVar into its Lua setting; without a CVar the
/// setting becomes nil.
#[test]
fn vendor_option_settings_have_their_defaults_after_startup() {
    let env = common::panel_fixtures::setup_env();
    env.exec(
        r#"
        for setting, expected in pairs({
            SHOW_NEWBIE_TIPS = '1',
            SHOW_COMBAT_TEXT = '1',
            COMBAT_TEXT_SHOW_LOW_HEALTH_MANA = '1',
            COMBAT_TEXT_FLOAT_MODE = '1',
            QUEST_FADING_DISABLE = '0',
            SHOW_CASTABLE_DEBUFFS = '0',
            SHOW_PARTY_BACKGROUND = '0',
        }) do
            assert(_G[setting] == expected, setting .. ' = ' .. tostring(_G[setting]))
        end
        "#,
    )
    .expect("original option settings");
}

/// enableCombatText loads Blizzard_CombatText, which selects its unit at once.
#[test]
fn default_combat_text_selects_the_player_without_errors() {
    let env = common::panel_fixtures::setup_env();
    env.exec("assert(CombatText:IsVisible() and CombatText.unit == 'player')")
        .expect("Blizzard_CombatText is loaded at startup");
    assert_eq!(
        env.state().borrow().combat_text_active_unit.as_deref(),
        Some("player")
    );
    let errors = env.state().borrow().lua_errors.clone();
    assert!(
        !errors.iter().any(|error| error.contains("CombatText")),
        "{errors:?}"
    );
}

/// INFERRED: patch 6.0.2 added the function, and no 12340 file of the client has the CVar.
#[test]
fn large_numbers_have_no_setting_and_no_function() {
    let env = common::panel_fixtures::setup_env();
    env.exec("assert(GetCVar('breakUpLargeNumbers') == nil and BreakUpLargeNumbers == nil)")
        .expect("later API is absent");
}
