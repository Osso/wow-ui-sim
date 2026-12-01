#![cfg(feature = "client-wowforever")]

#[test]
fn original_guild_tab_uses_the_inspected_roster_not_the_local_guild() {
    let env = crate::common::forever_game_env();
    env.exec(INSPECT).unwrap();
    env.exec(GUILD).unwrap();
}

#[test]
fn original_pvp_tab_displays_distinct_inspected_honor_replies() {
    let env = crate::common::forever_game_env();
    env.exec(INSPECT).unwrap();
    env.exec(HONOR).unwrap();
}

const INSPECT: &str = r#"
    A_Admin.SetPartySize(1)
    A_Admin.SetPartyMember(1, 'Jaina', 8, 18)
    A_Admin.SetGuildInfo('Local Guild', 'Officer', 23)
    InspectUnit('party1')
    A_Admin.FireEvent('INSPECT_READY', UnitGUID('party1'))
    assert(InspectFrame:IsVisible())
"#;

const GUILD: &str = r#"
    local tab = InspectFrame.ModeTabs.GuildTab
    assert(not tab:IsShown(), 'local guild must not expose the inspected guild tab')
    for _, sample in ipairs({{'Stone Lantern', 7}, {'Silver Oak', 43}}) do
        A_Admin.SetInspectGuildInfo('party1', 10, sample[2], sample[1], 'Realm')
        A_Admin.FireEvent('INSPECT_READY', UnitGUID('party1'))
        assert(tab:IsVisible())
        tab:GetScript('OnMouseUp')(tab, 'LeftButton', true)
        assert(InspectGuildFrame:IsVisible())
        assert(InspectGuildFrame.guildName:GetText() == sample[1])
        assert(InspectGuildFrame.guildNumMembers:GetText() == INSPECT_GUILD_NUM_MEMBERS:format(sample[2]))
    end
    A_Admin.SetInspectGuildInfo('party1', nil)
    A_Admin.FireEvent('INSPECT_READY', UnitGUID('party1'))
    assert(not tab:IsShown() and not InspectGuildFrame:IsVisible())
"#;

const HONOR: &str = r#"
    local tab = InspectFrame.ModeTabs.PvPTab
    assert(tab:IsVisible())
    tab:GetScript('OnMouseUp')(tab, 'LeftButton', true)
    assert(InspectPVPFrame:IsVisible())
    local fields = InspectPVPFrame.MainInfoFrame
    assert(fields.CurrentRankField:GetText() == PVP_RANK_0_NAME, 'missing neutral Inspect PvP rank')
    for _, sample in ipairs({{3, 29, 2, 180, 600}, {11, 122, 4, 340, 850}}) do
        A_Admin.SetInspectHonorData('party1', unpack(sample))
        A_Admin.FireEvent('INSPECT_HONOR_UPDATE')
        assert(fields.RankProgressBarDisplay.NextRewardLevel.LevelLabel:GetText() == tostring(sample[3]))
        assert(fields.CurrentRankProgressField:GetText() == PVP_RANK_CURRENT_PROGRESS:format(sample[4], sample[5]))
        assert(fields.TodayHKsField:GetText() == ('%s: %d'):format(HONOR_TODAY, sample[1]))
        assert(fields.LifetimeHKsField:GetText() == ('%s: %d'):format(HONOR_LIFETIME, sample[2]))
    end
"#;
