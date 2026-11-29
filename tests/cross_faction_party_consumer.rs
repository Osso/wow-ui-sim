#![cfg(feature = "client-retail")]

fn assert_groupfinder_cross_faction_consumer(env: &wow_ui_sim::lua_api::WowLuaEnv) {
    env.exec(
        r#"
        assert(type(RaidFinderFrameFindRaidButton_Update) == "function", "RaidFinder consumer is loaded")
        assert(type(LFDQueueFrameFindGroupButton_Update) == "function", "LFD consumer is loaded")
        A_Admin.SetPlayerRace(0)
        A_Admin.SetPartySize(2)
        A_Admin.SetPartyMember(1, "Alliance One", 1, 80)
        A_Admin.SetPartyMemberFaction(1, "Alliance")
        A_Admin.SetPartyMember(2, "Alliance Two", 1, 80)
        A_Admin.SetPartyMemberFaction(2, "Alliance")
        RaidFinderFrameFindRaidButton_Update()
        assert(type(CROSS_FACTION_RAID_DUNGEON_FINDER_ERROR) == "string", "cross-faction warning text is available")
        assert(RaidFinderFrameFindRaidButton.disabledTooltip ~= CROSS_FACTION_RAID_DUNGEON_FINDER_ERROR, "same-faction party must not show cross-faction warning")

        A_Admin.SetPartyMemberFaction(2, "Horde")
        RaidFinderFrameFindRaidButton_Update()
        assert(not RaidFinderFrameFindRaidButton:IsEnabled(), "mixed-faction party must disable RaidFinder queue button")
        assert(RaidFinderFrameFindRaidButton.disabledTooltip == CROSS_FACTION_RAID_DUNGEON_FINDER_ERROR, "mixed-faction warning must come from original RaidFinder consumer")
        assert(C_PartyInfo.IsCrossFactionParty(LE_PARTY_CATEGORY_HOME), "home category must report supplied mixed factions")
        assert(not C_PartyInfo.IsCrossFactionParty(LE_PARTY_CATEGORY_INSTANCE), "instance category has no supplied roster")
        "#,
    )
    .expect("original RaidFinder consumer must report mixed-faction roster state");
}

#[test]
fn retail_groupfinder_raidfinder_reports_cross_faction_party() {
    crate::common::blizzard_addon_harness::with_blizzard_addon_startup_shape(
        &["Blizzard_GroupFinder"],
        &[],
        |env, _loaded| {
            assert_groupfinder_cross_faction_consumer(env);
        },
    );
}

#[test]
fn retail_unitframe_pvp_consumer_reads_supplied_party_factions() {
    crate::common::blizzard_addon_harness::with_blizzard_addon_startup_shape(
        &["Blizzard_UnitFrame"],
        &[],
        |env, _loaded| {
            env.exec(
                r#"
                assert(type(UnitFrameUtil.GetUnitPvPIndicatorDisplayInfo) == "function", "Retail UnitFrame PvP consumer is loaded")
                A_Admin.SetPlayerRace(0)
                A_Admin.SetPartySize(6)
                for index = 1, 6 do
                    A_Admin.SetPartyMember(index, "Faction Member " .. index, 1, 80)
                end
                A_Admin.SetPartyMemberFaction(1, "Alliance")
                A_Admin.SetPartyMemberFaction(2, "Horde")
                assert(not UnitIsPVP("party1"), "unsupplied party PvP must default false")
                assert(not UnitIsPVP("raid2"), "unsupplied raid PvP must default false")
                A_Admin.SetPartyMemberPvP(1, true)
                A_Admin.SetPartyMemberPvP(2, true)

                local allianceDisplay = UnitFrameUtil.GetUnitPvPIndicatorDisplayInfo("party1")
                local hordeDisplay = UnitFrameUtil.GetUnitPvPIndicatorDisplayInfo("party2")
                assert(allianceDisplay.showPvPIcon, "PvP consumer must show the Alliance member icon")
                assert(allianceDisplay.pvpIconTexture == "UI-HUD-UnitFrame-Player-PVP-AllianceIcon", "PvP consumer must return the Alliance atlas")
                assert(hordeDisplay.showPvPIcon, "PvP consumer must show the Horde member icon")
                assert(hordeDisplay.pvpIconTexture == "UI-HUD-UnitFrame-Player-PVP-HordeIcon", "PvP consumer must return the Horde atlas")

                local partyFaction = UnitFactionGroup("party1")
                local raidFaction = UnitFactionGroup("raid2")
                assert(partyFaction == "Alliance", "party faction must use supplied member state")
                assert(raidFaction == "Horde", "raid faction must use supplied member state")
                assert(C_PartyInfo.IsCrossFactionParty(LE_PARTY_CATEGORY_HOME), "party faction inputs must agree with cross-faction party state")
                "#,
            )
            .expect("original UnitFrame PvP consumer must read supplied party factions");
        },
    );
}

#[test]
fn shipped_midnight_raid_finder_uses_level_90_entries() {
    crate::common::blizzard_addon_harness::with_blizzard_addon_startup_shape(
        &["Blizzard_GroupFinder"],
        &[],
        |env, _loaded| {
            env.state().borrow_mut().populate_shipped_scenario();
            env.exec(r#"
                A_Admin.SetPlayerLevel(89)
                PVEFrame_ShowFrame('GroupFinderFrame', 'RaidFinderFrame')
                RaidFinderFrame_UpdateAvailability()
                assert(RaidFinderFrame.NoRaidsCover:IsShown())
                A_Admin.SetPlayerLevel(90)
                RaidFinderFrame_UpdateAvailability()
                assert(not RaidFinderFrame.NoRaidsCover:IsShown(),
                    "Midnight level cap should expose raid wings")
                RaidFinderQueueFrame_SetRaid(GetBestRFChoice())
                local selection = RaidFinderQueueFrame.SelectionDropdown
                assert(selection:GetText() == "The Unbinding of Kith'ix")
                RaidFinderQueueFrame_SetRaid(3316)
                assert(selection:GetText() == 'The Soulcoilers')
            "#).unwrap();
        },
    );
}

#[test]
fn retail_raid_finder_body_follows_selected_wing() {
    crate::common::blizzard_addon_harness::with_blizzard_addon_startup_shape(
        &["Blizzard_GroupFinder"], &[], |env, _| {
            env.state().borrow_mut().populate_shipped_scenario();
            env.exec(r#"
                A_Admin.SetPlayerLevel(90)
                PVEFrame_ShowFrame('GroupFinderFrame', 'RaidFinderFrame')
                local body = RaidFinderQueueFrameScrollFrameChildFrame
                RaidFinderQueueFrame_SetRaid(3373)
                assert(body.title:GetText() == "The Unbinding of Kith'ix", body.title:GetText())
                assert(body.description:GetText() == "Kith'ix stirs beneath the Tomb of Ula'tek. He must be dealt with before his darkness is unleashed.")
                RaidFinderQueueFrame_SetRaid(3316)
                assert(body.title:GetText() == 'The Soulcoilers', body.title:GetText())
                assert(body.description:GetText() == 'Nek\'zali the Soulcoiler once again threatens to unleash untold horrors upon Azeroth.')
            "#).unwrap();
        },
    );
}

#[test]
fn retail_dungeon_finder_money_reward_preserves_fitting_denominations() {
    crate::common::blizzard_addon_harness::with_blizzard_addon_startup_shape(
        &["Blizzard_GroupFinder"], &[], |env, _| {
            env.state().borrow_mut().populate_shipped_scenario();
            for (amount, expected) in [(123400, 123400), (12345, 12300)] {
                env.state().borrow_mut().lfg_tooltip_reward_groups[0].money_amount = amount;
                env.exec(&format!(r#"
                    PVEFrame_ShowFrame('GroupFinderFrame', 'LFDParentFrame')
                    LFDQueueFrame_SetType(2748)
                    local body = LFDQueueFrameRandomScrollFrameChildFrame
                    LFGRewardsFrame_UpdateFrame(body, 2748, LFDQueueFrameRandomBackground)
                    local name = body.MoneyReward.Name
                    assert(body.MoneyReward:IsVisible())
                    assert(name:GetHeight() == 4)
                    assert(name:GetText() == GetMoneyString({expected}), name:GetText())
                    assert(not name:IsTruncated())
                "#)).unwrap();
            }
        },
    );
}
