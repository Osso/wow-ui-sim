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
