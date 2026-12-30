#![cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
//! The covenant adventure calls of `C_Garrison`: docs/specs/garrison-adventures.md.

use wow_ui_sim::lua_api::WowLuaEnv;

#[test]
fn a_player_without_followers_has_no_adventure_state() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local G = C_Garrison
        local events = 0
        local frame = CreateFrame('Frame')
        frame:RegisterEvent('GARRISON_FOLLOWER_LIST_UPDATE')
        frame:SetScript('OnEvent', function() events = events + 1 end)
        assert(G.AddFollowerToMission(2200, '0x1', 2) == false)
        assert(select('#', G.RemoveFollowerFromMission(2200, '0x1')) == 0)
        assert(events == 0)

        for _, list in ipairs({
            G.GetAutoMissionBoardState(2200),
            G.GetAutoMissionTargetingInfo(2200, 1208, 0),
            G.GetAutoMissionTargetingInfoForSpell(2200, 11, 0),
            G.GetAutoTroops(123),
            G.GetMissionCompleteEncounters(2200),
        }) do
            assert(type(list) == 'table' and next(list) == nil)
        end
        assert(G.GetAutoMissionEnvironmentEffect(2200) == nil)
        assert(G.GetFollowerAutoCombatStats('0x1') == nil)
        assert(select('#', G.GetFollowerAutoCombatSpells('0x1', 60)) == 0)
        assert(G.IsEnvironmentCountered(2200) == false)
        assert(G.IsFollowerOnCompletedMission('0x1') == false)
        assert(G.RegenerateCombatLog(2200) == false)
        assert(G.HasAdventures() == false)

        local record = G.GetFollowerMissionCompleteInfo('0x1')
        assert(record.name == '' and record.level == 0 and record.isTroop == false)
        assert(next(record.displayIDs) == nil and record.className == nil)

        assert(not pcall(G.GetAutoTroops))
        assert(not pcall(G.AddFollowerToMission, 2200))
    "#,
    )
    .unwrap();
}

#[cfg(feature = "retail-12-1-5")]
#[test]
fn a_catalog_follower_has_its_auto_combat_spells() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local spells, attack = C_Garrison.GetFollowerAutoCombatSpells(1208, 60)
        assert(#spells == 2)
        assert(spells[1].autoCombatSpellID == 4 and spells[1].name == 'Double Strike')
        assert(spells[2].autoCombatSpellID == 48)
        assert(attack.autoCombatSpellID == 11 and attack.name == 'Auto Attack')

        spells, attack = C_Garrison.GetFollowerAutoCombatSpells(1203, 60)
        assert(#spells == 2 and attack == nil)
        assert(select('#', C_Garrison.GetFollowerAutoCombatSpells(1, 60)) == 0)
    "#,
    )
    .unwrap();
}

#[cfg(feature = "retail-12-1-5")]
#[test]
fn spent_cyphers_decide_the_equipment_level() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local G = C_Garrison
        assert(G.GetMaxCypherEquipmentLevel() == 6)
        assert(G.GetCurrentCypherEquipmentLevel() == 1)
        assert(G.GetCyphersToNextEquipmentLevel() == 740)

        -- 160 + 260 + 220 Cyphers.
        A_Admin.SetGarrisonTalentProgress([[{"observedAt": 0, "talents": {
            "1902": {"rank": 1, "selected": true}, "1907": {"rank": 1, "selected": true}, "1931": {"rank": 1, "selected": true}}}]])
        assert(G.GetCurrentCypherEquipmentLevel() == 1)
        assert(G.GetCyphersToNextEquipmentLevel() == 100)
    "#,
    )
    .unwrap();

    let all_talents = r#"
        local talents = {}
        for _, talent in ipairs(C_Garrison.GetTalentTreeInfo(474).talents) do
            talents[#talents + 1] = ('"%d": {"rank": %d, "selected": true}'):format(talent.id, talent.talentMaxRank)
        end
        A_Admin.SetGarrisonTalentProgress(
            '{"observedAt": 0, "talents": {' .. table.concat(talents, ',') .. '}}')
        assert(C_Garrison.GetCurrentCypherEquipmentLevel() == 6)
        assert(C_Garrison.GetCyphersToNextEquipmentLevel() == nil)
    "#;
    env.exec(all_talents).unwrap();
}

#[cfg(feature = "client-wowforever")]
#[test]
fn forever_has_no_cypher_levels() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        assert(C_Garrison.GetMaxCypherEquipmentLevel() == 0)
        assert(C_Garrison.GetCurrentCypherEquipmentLevel() == 0)
        assert(C_Garrison.GetCyphersToNextEquipmentLevel() == nil)
    "#,
    )
    .unwrap();
}

#[cfg(feature = "retail-12-1-5")]
#[test]
fn adventures_need_the_garrison_the_covenant_and_a_talent() {
    let env = WowLuaEnv::new().unwrap();
    let has_adventures = || {
        env.eval::<bool>("return C_Garrison.HasAdventures()")
            .unwrap()
    };
    env.exec(
        r#"A_Admin.SetGarrisonTalentProgress([[{"observedAt": 0, "talents": {"1077": {"rank": 1, "selected": true}}}]])"#,
    )
    .unwrap();
    assert!(!has_adventures());
    {
        let state = env.state();
        let page = &mut state.borrow_mut().garrison_landing_page;
        page.minimap_button_records.insert(111, true);
    }
    assert!(!has_adventures());
    env.state()
        .borrow_mut()
        .garrison_landing_page
        .player_state_value = 1;
    assert!(has_adventures());
}
