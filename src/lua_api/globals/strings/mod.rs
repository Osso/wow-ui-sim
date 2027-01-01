//! UI string registration for the rilua global surface.

pub use sim_system::lua_api::globals::strings::register_all_ui_strings;
pub use sim_system::lua_api::globals::strings::register_all_ui_strings_for_screen;
pub use sim_system::lua_api::globals::strings::republish_db2_global_strings_for_screen;
pub mod string_data;

#[cfg(test)]
mod tests {
    #[cfg(not(feature = "client-wrath"))]
    use crate::lua_api::WowLuaEnv;
    #[cfg(not(feature = "client-wrath"))]
    use crate::screen::ScreenKind;

    // In every client table with flags, `OKAY` is a Game and Glue row,
    // `BACKPACK_TOOLTIP` Game only, `ACCOUNT_SAVE_CONFIRM_STRING` Glue only and
    // the criteria operator neither.
    #[cfg(not(feature = "client-wrath"))]
    fn assert_world_rows(env: &WowLuaEnv) {
        env.exec(
            r#"
            assert(OKAY == 'Okay' and BACKPACK_TOOLTIP == 'Backpack')
            assert(ACCOUNT_SAVE_CONFIRM_STRING == nil)
            assert(CRITERIA_TREE_OPERATOR_COMPLETE == nil)
        "#,
        )
        .unwrap();
    }

    #[cfg(not(feature = "client-wrath"))]
    fn assert_login_rows(env: &WowLuaEnv) {
        env.exec(
            r#"
            assert(OKAY == 'Okay' and ACCOUNT_SAVE_CONFIRM_STRING == 'LOCK ACCOUNT')
            assert(BACKPACK_TOOLTIP == nil)
            assert(CRITERIA_TREE_OPERATOR_COMPLETE == nil)
        "#,
        )
        .unwrap();
    }

    #[cfg(not(feature = "client-wrath"))]
    #[test]
    fn game_world_publishes_only_game_rows() {
        assert_world_rows(&WowLuaEnv::new().unwrap());
    }

    #[cfg(not(feature = "client-wrath"))]
    #[test]
    fn login_screen_publishes_only_glue_rows() {
        assert_login_rows(&WowLuaEnv::new_for_screen(ScreenKind::Login).unwrap());
    }

    #[cfg(not(feature = "client-wrath"))]
    #[test]
    fn crossing_between_world_and_login_republishes_rows() {
        let env = WowLuaEnv::new().unwrap();
        env.set_screen_mode(ScreenKind::Login);
        assert_login_rows(&env);
        env.set_screen_mode(ScreenKind::Game);
        assert_world_rows(&env);
    }

    #[cfg(feature = "client-wowforever")]
    #[test]
    fn crossing_keeps_forever_functions() {
        let env = WowLuaEnv::new().unwrap();
        env.exec("BACKPACK_TOOLTIP = function() end; SavedTooltip = BACKPACK_TOOLTIP")
            .unwrap();
        env.set_screen_mode(ScreenKind::Login);
        env.exec("assert(rawequal(BACKPACK_TOOLTIP, SavedTooltip))")
            .unwrap();
    }

    #[cfg(feature = "client-retail")]
    #[test]
    fn retail_game_glue_masks_filter_both_environments_and_republish_on_crossing() {
        let env = WowLuaEnv::new().unwrap();
        assert_game_mask(&env);
        env.exec("UnrelatedSentinel = 'keep-me'").unwrap();
        env.set_screen_mode(ScreenKind::Login);
        assert_glue_mask(&env);
        env.exec("assert(UnrelatedSentinel == 'keep-me')").unwrap();
    }

    #[cfg(feature = "client-retail")]
    fn assert_game_mask(env: &WowLuaEnv) {
        env.exec(
            r#"
            for _, scope in ipairs({_G, __secureenv}) do
                assert(rawget(scope, 'BACKPACK_TOOLTIP') == 'Backpack')
                assert(rawget(scope, 'ABILITY_INFO_BLOODELF1') == nil)
                assert(rawget(scope, 'CRITERIA_TREE_OPERATOR_COMPLETE') == nil)
                assert(rawget(scope, 'RAID_TARGET_1') == 'Star')
                assert(rawget(scope, 'HOUSING_SETTINGS_LABEL') == 'Housing')
            end
        "#,
        )
        .unwrap();
    }

    #[cfg(feature = "client-retail")]
    fn assert_glue_mask(env: &WowLuaEnv) {
        env.exec(
            r#"
            for _, scope in ipairs({_G, __secureenv}) do
                assert(rawget(scope, 'BACKPACK_TOOLTIP') == nil)
                assert(rawget(scope, 'ABILITY_INFO_BLOODELF1') == '- Enchanting skill increased.')
                assert(rawget(scope, 'CRITERIA_TREE_OPERATOR_COMPLETE') == nil)
                assert(rawget(scope, 'RAID_TARGET_1') == 'Star')
                assert(rawget(scope, 'HOUSING_SETTINGS_LABEL') == nil)
            end
        "#,
        )
        .unwrap();
    }

    /// `new_for_screen(Login)` prepares Glue globals while `SimState`
    /// still starts at Game, so the first `set_screen_mode(Game)` must
    /// republish Game rows even though the stored kind never changed.
    #[cfg(feature = "client-retail")]
    #[test]
    fn retail_first_game_mode_after_glue_bootstrap_republishes_game_rows() {
        let env = WowLuaEnv::new_for_screen(ScreenKind::Login).unwrap();
        assert_glue_mask(&env);
        env.set_screen_mode(ScreenKind::Game);
        assert_game_mask(&env);
    }
}
