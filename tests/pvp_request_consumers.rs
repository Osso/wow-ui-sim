//! The original PvP menu and slash command change the PvP state through the simulated server.
#![cfg(feature = "client-retail")]
use wow_ui_sim::lua_api::WowLuaEnv;

#[cfg(feature = "client-retail")]
prefork_full_ui_case! {
fn original_pvp_consumers_set_the_flag_and_start_the_countdown(env: &WowLuaEnv) {
    env.exec(r#"
        local callback = SlashCmdList[SLASH_COMMAND.PVP]
        assert(callback, 'original PvP slash callback missing')
        assert(not GetPVPDesired() and not UnitIsPVP('player'))
        UnitPopupPvpEnableButtonMixin:OnClick({})
        assert(GetPVPDesired() and UnitIsPVP('player') and not IsPVPTimerRunning())
        UnitPopupPvpDisableButtonMixin:OnClick({})
        assert(not GetPVPDesired() and UnitIsPVP('player') and IsPVPTimerRunning())
        assert(PlayerPVPTimerText:IsShown(), 'PVP_TIMER_UPDATE shows the countdown')
        callback('')
        assert(GetPVPDesired() and UnitIsPVP('player') and not IsPVPTimerRunning())
        assert(not PlayerPVPTimerText:IsShown())
        callback('')
        assert(not GetPVPDesired() and IsPVPTimerRunning())
    "#).unwrap();
    env.exec(r#"
        local reports = {}
        local listener = CreateFrame('Frame')
        listener:RegisterEvent('ADDON_ACTION_FORBIDDEN')
        listener:SetScript('OnEvent', function(_, _, source, name) reports[#reports+1] = source .. '|' .. name end)
        local function addon()
            assert(select('#', C_PvP.SetPVP(true)) == 0)
            assert(select('#', C_PvP.TogglePVP()) == 0)
        end
        debug.setobjecttaint(addon, 'PvPFixture')
        addon()
        assert(reports[1] == 'PvPFixture|SetPVP()' and reports[2] == 'PvPFixture|TogglePVP()')
        assert(not GetPVPDesired() and IsPVPTimerRunning(), 'a refused call changes nothing')
    "#).unwrap();
}
}
