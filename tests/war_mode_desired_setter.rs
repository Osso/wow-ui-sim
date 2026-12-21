#![cfg(any(feature = "client-retail", feature = "client-wowforever"))]

use wow_ui_sim::lua_api::WowLuaEnv;

// Clean-room 2026-12-20 item 17: both setters check direction and neither emits the event.
#[test]
fn war_mode_setters_check_direction_and_do_not_dispatch_flags() {
    WowLuaEnv::new().unwrap().exec(WAR_MODE).unwrap();
}

const WAR_MODE: &str = r#"
    local pvp = C_PvP
    A_Admin.SetPlayerLevel(80)
    A_Admin.SetInCombat(false)
    A_Admin.SetResting(true)
    A_Admin.SetWarModeObservation(false, false, true)
    local updates = 0
    local frame = CreateFrame('Frame')
    frame:RegisterEvent('PLAYER_FLAGS_CHANGED')
    frame:SetScript('OnEvent', function() updates = updates + 1 end)

    assert(not pvp.CanToggleWarMode(true) and pvp.CanToggleWarMode(false))
    pvp.SetWarModeDesired(false)
    assert(not pvp.IsWarModeDesired())
    pvp.SetWarModeDesired(true)
    pvp.ToggleWarMode()
    assert(not pvp.IsWarModeDesired() and not pvp.IsWarModeActive() and updates == 0)

    A_Admin.SetWarModeObservation(true, false, false)
    assert(updates == 1)
    pvp.SetWarModeDesired(true)
    assert(pvp.IsWarModeDesired() and not pvp.IsWarModeActive())
    pvp.ToggleWarMode()
    assert(not pvp.IsWarModeDesired() and updates == 1)
"#;
