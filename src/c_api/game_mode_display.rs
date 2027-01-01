pub use sim_game_rules::{GameModeDisplayState, GameModeRow};
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) use sim_system::c_api::game_mode_display::set_characterless_login;

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) mod mode_selection;

#[cfg(all(
    test,
    any(
        feature = "client-mists",
        feature = "client-era",
        feature = "client-anniversary"
    )
))]
mod tests {
    use super::GameModeRow;
    use crate::lua_api::WowLuaEnv;

    #[test]
    fn classic_current_mode_getters_read_the_supplied_row() {
        let env = WowLuaEnv::new().expect("lua env should initialize");
        env.state().borrow_mut().game_rules.display.rows.insert(
            17,
            GameModeRow {
                logo: 4567,
                logo_height: 80,
                logo_uses_dark_backdrop: true,
                ..GameModeRow::default()
            },
        );
        env.exec(
            r#"
            assert(C_GameRules.GetCurrentGameModeRecordID() == nil)
            assert(C_GameRules.GetCurrentGameModeDisplayInfo() == nil)
            local updates = 0
            local listener = CreateFrame("Frame")
            listener:RegisterEvent("GAME_MODE_DISPLAY_INFO_UPDATED")
            listener:SetScript("OnEvent", function() updates = updates + 1 end)
            SetCVar("currentGameMode", "17")
            assert(updates == 1)
            assert(C_GameRules.GetCurrentGameModeRecordID() == 17)
            local info = C_GameRules.GetCurrentGameModeDisplayInfo()
            assert(info.logo == 4567 and info.logoHeight == 80)
            assert(info.logoUsesDarkBackdrop == true)
            "#,
        )
        .expect("current-mode getters should follow the host game mode");
    }
}
