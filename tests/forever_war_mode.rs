#![cfg(feature = "client-wowforever")]

use wow_ui_sim::lua_api::WowLuaEnv;

#[test]
fn forever_war_mode_controls_follow_live_inputs() {
    WowLuaEnv::new().unwrap().exec(WAR_MODE).unwrap();
}

const WAR_MODE: &str = r#"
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
        -- Clean-room 2026-12-20 item 17: setters do not dispatch this event.
        assert(#updates == 0 and not pvp.IsWarModeDesired())
        A_Admin.SetWarModeObservation(true, true, true)
        assert(#updates == 1 and updates[1] == true and pvp.IsWarModeActive())
        assert(pvp.GetWarModeRewardBonus() == 10)
        A_Admin.SetWarModeObservation(true, true, true, 25)
        assert(pvp.GetWarModeRewardBonus() == 25 and pvp.GetWarModeRewardBonusDefault() == 10)
"#;
