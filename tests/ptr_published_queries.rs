//! PTR publishes the queries its shipped panels call. Return types follow the
//! PTR APIDocumentationGenerated files; default values are not native evidence.
#![cfg(feature = "client-ptr")]
use wow_ui_sim::lua_api::WowLuaEnv;

const PVP_AND_SOCIAL: &str = r#"
    local won, brawl = C_PvP.IsBattlegroundEnlistmentBonusActive()
    assert(type(won) == 'boolean' and type(brawl) == 'boolean')
    assert(type(C_PvP.GetUIDisplaySeason()) == 'number')
    assert(type(C_PvP.CanToggleWarMode(false)) == 'boolean')
    assert(type(GetCurrentArenaSeason()) == 'number')
    assert(type(ShouldDisplayRaidRolesInSocialFrame()) == 'boolean')
    assert(type(GetAvailableLocales()) == 'string')
    assert(type(C_RecentAllies.IsSystemEnabled()) == 'boolean')
    assert(type(C_SocialRestrictions.IsMuted()) == 'boolean')
    assert(type(C_SocialRestrictions.IsAgeVerificationRestricted()) == 'boolean')
"#;

#[test]
fn ptr_publishes_the_pvp_and_social_queries_its_panels_call() {
    WowLuaEnv::new().unwrap().exec(PVP_AND_SOCIAL).unwrap();
}

#[test]
fn ptr_calendar_shows_the_requested_month() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        C_Calendar.SetAbsMonth(2, 2027)
        local shown = C_Calendar.GetMonthInfo(0)
        assert(shown.month == 2 and shown.year == 2027)
        C_Calendar.SetNextClubId()
        assert(C_Calendar.GetNextClubId() == nil)
    "#,
    )
    .unwrap();
}
