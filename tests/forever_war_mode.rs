#![cfg(feature = "client-wowforever")]

use wow_ui_sim::lua_api::WowLuaEnv;

#[test]
fn forever_war_mode_controls_follow_live_inputs() {
    WowLuaEnv::new()
        .unwrap()
        .exec(
            r#"
        local pvp = C_PvP
        A_Admin.SetPlayerLevel(10)
        A_Admin.SetWarModeObservation(true, false, false)
        assert(not pvp.ArePvpTalentsUnlocked() and not pvp.CanToggleWarMode(true))
        A_Admin.SetPlayerLevel(80)
        assert(pvp.ArePvpTalentsUnlocked() and pvp.CanToggleWarMode(true))
        assert(pvp.CanToggleWarModeInArea())
        A_Admin.SetWarModeObservation(false, false, false)
        assert(not pvp.CanToggleWarModeInArea() and not pvp.CanToggleWarMode(true))
        A_Admin.SetWarModeObservation(true, false, false)
        local updates = {}
        local frame = CreateFrame('Frame')
        frame:RegisterEvent('PLAYER_FLAGS_CHANGED')
        frame:SetScript('OnEvent', function() updates[#updates + 1] = pvp.IsWarModeDesired() end)
        A_Admin.SetInCombat(true)
        assert(not pvp.CanToggleWarMode(true))
        pvp.ToggleWarMode()
        assert(not pvp.IsWarModeDesired() and #updates == 0)
        A_Admin.SetInCombat(false)
        pvp.ToggleWarMode()
        assert(pvp.IsWarModeDesired() and not pvp.IsWarModeActive())
        pvp.ToggleWarMode()
        assert(#updates == 2 and updates[1] == true and updates[2] == false)
        assert(not pvp.IsWarModeDesired())
    "#,
        )
        .unwrap();
}
