#![cfg(any(feature = "client-retail", feature = "client-wowforever"))]

use wow_ui_sim::lua_api::WowLuaEnv;

#[test]
fn listing_requirements_and_application_state_follow_current_inputs() {
    let env = WowLuaEnv::new().unwrap();
    crate::common::example_activities::name_example_activities(&env);
    env.exec(r#"
        local lfg = C_LFGList
        local first, second = ExampleActivity.dungeon, ExampleActivity.secondDungeon
        A_Admin.SetLfgListingRequirements(('{"autoAcceptActivities":[%d],"dungeonScoreCap":1700,"pvpRatingCaps":{"%d":1500,"%d":2000}}'):format(first, first, second))
        assert(lfg.ValidateRequiredDungeonScore(1600) and not lfg.ValidateRequiredDungeonScore(1800))
        assert(not lfg.ValidateRequiredPvpRatingForActivity(ExampleActivity.dungeon, 1750))
        assert(lfg.ValidateRequiredPvpRatingForActivity(ExampleActivity.secondDungeon, 1750))
        assert(lfg.CreateListing({activityIDs={ExampleActivity.dungeon}}))
        assert(lfg.CanActiveEntryUseAutoAccept())
        assert(lfg.UpdateListing({activityIDs={ExampleActivity.secondDungeon}}))
        assert(not lfg.CanActiveEntryUseAutoAccept())
        lfg.RemoveListing()
        A_Admin.SetLfgListingRequirements('{"dungeonScoreCap":2100}')
        assert(lfg.ValidateRequiredDungeonScore(1800))
        assert(not lfg.ValidateRequiredDungeonScore(2200))
    "#).unwrap();
}

#[cfg(feature = "client-retail")]
#[test]
fn application_status_tracks_two_pending_listings() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local lfg = C_LFGList
        assert(not lfg.IsCurrentlyApplying())
        lfg.Search(2)
        lfg.ApplyToGroup(1, true, false, false)
        assert(lfg.IsCurrentlyApplying())
        lfg.ApplyToGroup(2, false, true, false)
        lfg.CancelApplication(1)
        assert(lfg.IsCurrentlyApplying())
        lfg.CancelApplication(2)
        assert(not lfg.IsCurrentlyApplying())
    "#,
    )
    .unwrap();
}

#[cfg(feature = "client-retail")]
#[test]
fn original_mainline_creation_fields_and_score_validation_follow_listing() {
    let env = crate::common::panel_fixtures::setup_env();
    crate::common::example_activities::name_example_activities(&env);
    env.exec(
        r#"
        assert(C_AddOns.LoadAddOn('Blizzard_GroupFinder'))
        A_Admin.SetLfgAuthentication(true)
        LFGListPVEStub_OnShow(LFGListPVEStub)
    "#,
    )
    .unwrap();
    crate::common::type_into_editbox(&env, "LFGListCreationDescription.EditBox", "First group");
    env.exec(
        r#"
        local field = LFGListCreationDescription.EditBox
        local lfg = C_LFGList
        assert(lfg.CreateListing({activityIDs={ExampleActivity.dungeon}}))
        assert(lfg.GetActiveEntryInfo().comment == 'First group')
        lfg.ClearCreationTextFields()
        assert(field:GetText() == '')
        lfg.CopyActiveEntryInfoToCreationFields()
        assert(field:GetText() == 'First group')
        lfg.ClearCreationTextFields()
    "#,
    )
    .unwrap();
    crate::common::type_into_editbox(&env, "LFGListCreationDescription.EditBox", "Second group");
    env.exec(r#"
        local field = LFGListCreationDescription.EditBox
        local lfg = C_LFGList
        assert(lfg.UpdateListing({activityIDs={ExampleActivity.secondDungeon}}))
        lfg.ClearCreationTextFields()
        lfg.CopyActiveEntryInfoToCreationFields()
        assert(field:GetText() == 'Second group')
        A_Admin.SetLfgListingRequirements('{"dungeonScoreCap":1700}')
        assert(LFGListUtil_ValidateMythicPlusRatingReq(nil, '1600') == nil)
        assert(LFGListUtil_ValidateMythicPlusRatingReq(nil, '1800') == LFG_LIST_DUNGEON_SCORE_ABOVE_YOURS)
        A_Admin.SetManualClock(0)
        lfg.RequestAvailableActivities()
        A_Admin.AdvanceTime(0)
    "#).unwrap();
}

#[cfg(feature = "client-wowforever")]
#[test]
fn original_vanilla_creation_fields_restore_two_listing_comments() {
    crate::common::blizzard_addon_harness::with_blizzard_addon_smoke_shape(&[], &[], |env, _| {
        env.exec(r#"
            assert(C_AddOns.LoadAddOn('Blizzard_GroupFinder_VanillaStyle'))
            -- Only a player with an authenticator can type a comment.
            A_Admin.SetLfgAuthentication(true)
            local activity = C_LFGList.GetAvailableActivities()[1]
            LFGListingFrame:SetCategorySelection(C_LFGList.GetActivityInfoTable(activity).categoryID)
        "#).unwrap();
        for comment in ["First group", "Second group"] {
            let field = "LFGListingFrame.ActivityView.Comment.EditBox";
            crate::common::type_into_editbox(env, field, comment);
            env.exec(&format!(
                r#"
                local field = {field}
                local lfg = C_LFGList
                assert(lfg.CreateListing({{activityIDs={{lfg.GetAvailableActivities()[1]}}}}))
                lfg.ClearCreationTextFields()
                assert(field:GetText() == '')
                lfg.CopyActiveEntryInfoToCreationFields()
                assert(field:GetText() == '{comment}')
                lfg.RemoveListing()
                lfg.ClearCreationTextFields()
            "#
            ))
            .unwrap();
        }
    });
}

#[cfg(feature = "client-retail")]
const APPLICANT_VIEWER: &str = r#"
    assert(C_AddOns.LoadAddOn('Blizzard_GroupFinder'))
    LFGListPVEStub_OnShow(LFGListPVEStub)
    local lfg = C_LFGList
    assert(select('#', lfg.GetApplicants()) == 0)
    assert(lfg.CreateListing({activityIDs={ExampleActivity.dungeon}}))
    assert(#lfg.GetApplicants() == 0)
    local snapshot = ([[
        [{"applicantID":41,"applicationStatus":"applied","isNew":true,"comment":"First","displayOrderID":2,
          "members":[{"name":"Aster","class":"PALADIN","localizedClass":"Paladin","level":90,"itemLevel":201,"honorLevel":10,"tank":true,"healer":true,"assignedRole":"TANK","pvpItemLevel":202,"stats":{"23690":1},"bestDungeonScore":{"mapName":"First Run","mapScore":160,"bestRunLevel":5,"finishedSuccess":true,"bestRunDurationMs":100000,"bestLevelIncrement":1},"pvpRatings":{"DUNGEON":{"bracket":1,"rating":1350,"activityName":"First Activity","tier":2}}}]},
         {"applicantID":82,"applicationStatus":"applied","isNew":false,"comment":"Second","displayOrderID":1,
          "members":[{"name":"Beryl","class":"PRIEST","localizedClass":"Priest","level":90,"itemLevel":234,"honorLevel":20,"healer":true,"damage":true,"assignedRole":"HEALER","pvpItemLevel":235,"stats":{"23691":2},"dungeonScores":{"DUNGEON":{"mapName":"Second Run","mapScore":240,"bestRunLevel":7,"finishedSuccess":true,"bestRunDurationMs":120000,"bestLevelIncrement":2}},"pvpRatings":{"DUNGEON":{"bracket":1,"rating":1850,"activityName":"Second Activity","tier":3}}}]},
         {"applicantID":99,"applicationStatus":"failed","displayOrderID":0,"members":[{"level":50,"itemLevel":100,"dungeonScore":43,"raceID":10,"specID":71,"stats":{"23690":0}}]}]
    ]]):gsub('DUNGEON', tostring(ExampleActivity.dungeon))
    A_Admin.SetLfgApplicants(snapshot)
    local ids = lfg.GetApplicants()
    LFGListUtil_SortApplicants(ids)
    assert(#ids == 2 and ids[1] == 82 and ids[2] == 41)
    local total, active = lfg.GetNumApplicants()
    assert(total == 2 and active == 2 and lfg.GetApplicantInfo(41).comment == 'First')
    total, active = lfg.GetNumApplicants(true)
    assert(total == 3 and active == 2 and #lfg.GetApplicants(true) == 3)
    assert(select('#', lfg.GetApplicantMemberStats(99,2)) == 0)
    assert(next(lfg.GetApplicantMemberStats(99,1)) and lfg.GetApplicantMemberStats(99,1)[23690] == 0)
    local name, class, localized, level, _, _, _, _, _, role, _, score, _, _, race, spec = lfg.GetApplicantMemberInfo(99,1)
    assert(name == nil and class == nil and localized == nil and level == 50 and role == 'NONE' and score == 43 and race == 10 and spec == 71)
    lfg.RemoveApplicant(41)
    assert(lfg.GetApplicantInfo(41).applicationStatus == 'applied')
    local a = CreateFrame('Button', nil, UIParent, 'LFGListApplicantTemplate')
    local b = CreateFrame('Button', nil, UIParent, 'LFGListApplicantTemplate')
    a.applicantID, b.applicantID = 41, 82
    LFGListApplicationViewer_UpdateApplicant(a, 41)
    LFGListApplicationViewer_UpdateApplicant(b, 82)
    assert(a.Members[1].Name:GetText() == 'Aster' and b.Members[1].Name:GetText() == 'Beryl')
    assert(tonumber(a.Members[1].ItemLevel:GetText()) == 201 and tonumber(b.Members[1].ItemLevel:GetText()) == 234)
    local role = a.Members[1].RoleIcon2
    role:GetScript('OnClick')(role)
    LFGListApplicationViewer_UpdateApplicant(a, 41)
    assert(a.Members[1].RoleIcon2:GetAlpha() == 1 and a.Members[1].RoleIcon1:GetAlpha() < 1)
    assert(lfg.GetApplicantMemberStats(41,1)[23690] == 1 and lfg.GetApplicantMemberStats(82,1)[23691] == 2)
    assert(lfg.GetApplicantBestDungeonScore(41,1).mapName == 'First Run' and not lfg.GetApplicantBestDungeonScore(82,1))
    assert(not lfg.GetApplicantDungeonScoreForListing(41,1,ExampleActivity.dungeon) and lfg.GetApplicantDungeonScoreForListing(82,1,ExampleActivity.dungeon).bestRunLevel == 7)
    assert(lfg.GetApplicantPvpRatingInfoForListing(41,1,ExampleActivity.dungeon).rating == 1350 and lfg.GetApplicantPvpRatingInfoForListing(82,1,ExampleActivity.dungeon).rating == 1850)
    assert(not lfg.GetApplicantPvpRatingInfoForListing(82,1,999))
    assert(lfg.GetNumInvitedApplicantMembers() == 0 and lfg.GetNumPendingApplicantMembers() == 2)
    a.InviteButton:GetScript('OnClick')(a.InviteButton)
    assert(lfg.GetApplicantInfo(41).pendingApplicationStatus == 'invited' and lfg.GetApplicantInfo(41).applicationStatus == 'applied')
    assert(lfg.GetNumInvitedApplicantMembers() == 1 and lfg.GetNumPendingApplicantMembers() == 1)
    snapshot = snapshot:gsub('"applicantID":41,"applicationStatus":"applied"','"applicantID":41,"applicationStatus":"invited"')
    A_Admin.SetLfgApplicants(snapshot)
    LFGListApplicationViewer_UpdateApplicant(a,41)
    assert(a.Status:GetText() == LFG_LIST_APP_INVITED and lfg.GetNumInvitedApplicantMembers() == 1)
    lfg.RemoveApplicant(41)
    assert(lfg.GetApplicantInfo(41).applicationStatus == 'invited')
    b.DeclineButton:GetScript('OnClick')(b.DeclineButton)
    assert(lfg.GetApplicantInfo(82).pendingApplicationStatus == 'declined' and lfg.GetApplicantInfo(82).applicationStatus == 'applied')
    snapshot = snapshot:gsub('"applicantID":82,"applicationStatus":"applied"','"applicantID":82,"applicationStatus":"declined"')
    A_Admin.SetLfgApplicants(snapshot)
    LFGListApplicationViewer_UpdateApplicant(b,82)
    assert(b.Status:GetText() == LFG_LIST_APP_DECLINED and b.DeclineButton.isAck)
    b.DeclineButton:GetScript('OnClick')(b.DeclineButton)
    total, active = lfg.GetNumApplicants()
    assert(not lfg.GetApplicantInfo(82) and #lfg.GetApplicants() == 1 and total == 1 and active == 0)
    local count = 0
    local listener = CreateFrame('Frame')
    listener:RegisterEvent('LFG_LIST_APPLICANT_LIST_UPDATED')
    listener:SetScript('OnEvent', function() count = count + 1 end)
    lfg.RefreshApplicants()
    assert(count == 1 and not lfg.GetApplicantInfo(41).isNew and lfg.GetApplicantInfo(99) == nil)
    A_Admin.SetLfgApplicants([[ [{"applicantID":90,"applicationStatus":"applied","pendingApplicationStatus":"invited","members":[{},{}]},{"applicantID":91,"applicationStatus":"invited","pendingApplicationStatus":"invited","members":[{}]},{"applicantID":92,"applicationStatus":"applied","members":[{},{},{},{}]}] ]])
    assert(lfg.GetNumPendingApplicantMembers() == 4 and lfg.GetNumInvitedApplicantMembers() == 3)
"#;

#[cfg(feature = "client-retail")]
#[test]
fn original_applicant_viewer_reads_rows_and_handles_actions() {
    let env = crate::common::panel_fixtures::setup_env();
    crate::common::example_activities::name_example_activities(&env);
    env.exec(APPLICANT_VIEWER).unwrap();
}

#[cfg(feature = "client-wowforever")]
#[test]
fn applicant_metadata_uses_supplied_identity() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(r#"
        A_Admin.SetLfgApplicants([[ [{"applicantID":6,"applicationStatus":"applied","displayOrderID":12,"comment":"First"},{"applicantID":9,"applicationStatus":"invited","displayOrderID":2,"isNew":true,"comment":"Second"}] ]])
        assert(C_LFGList.GetApplicantInfo(6).comment == 'First')
        assert(C_LFGList.GetApplicantInfo(9).applicationStatus == 'invited')
        assert(C_LFGList.GetApplicantInfo(9).isNew and not C_LFGList.GetApplicantInfo(6).isNew)
        assert(C_LFGList.GetApplicantInfo(100) == nil)
    "#).unwrap();
}

#[cfg(feature = "client-retail")]
#[test]
fn original_mainline_authentication_controls_custom_text() {
    let env = crate::common::panel_fixtures::setup_env();
    env.exec(
        r#"
        assert(C_AddOns.LoadAddOn('Blizzard_GroupFinder'))
        A_Admin.SetLfgAuthentication(false)
        assert(GetLFGLockedDescription() == LFG_AUTHENTICATOR_DESCRIPTION_BOX)
        A_Admin.SetLfgAuthentication(true)
        assert(GetLFGLockedDescription() == '')
        A_Admin.SetLfgAuthentication(false, 2)
        A_Admin.SetLfgAuthentication(true, 3)
        assert(IsActivityLockedForCustomText(2))
        assert(not IsActivityLockedForCustomText(3))
    "#,
    )
    .unwrap();
}

#[cfg(feature = "client-wowforever")]
#[test]
fn original_vanilla_authentication_controls_listing_comment() {
    crate::common::blizzard_addon_harness::with_blizzard_addon_smoke_shape(&[], &[], |env, _| {
        env.exec(
            r#"
            assert(C_AddOns.LoadAddOn('Blizzard_GroupFinder_VanillaStyle'))
            local view = LFGListingFrame.ActivityView
            local activity = assert(C_LFGList.GetAvailableActivities()[1])
            local category = assert(C_LFGList.GetActivityInfoTable(activity).categoryID)
            LFGListingFrame:SetCategorySelection(category)
            A_Admin.SetLfgAuthentication(false, category)
            LFGListingActivityView_OnShow(view)
            assert(not view.Comment.EditBox:IsEnabled())
            A_Admin.SetLfgAuthentication(true, category)
            LFGListingActivityView_OnShow(view)
            assert(view.Comment.EditBox:IsEnabled())
        "#,
        )
        .unwrap();
    });
}

#[cfg(feature = "client-retail")]
fn gap_group_finder_env() -> WowLuaEnv {
    let env = crate::common::panel_fixtures::setup_env();
    crate::common::example_activities::name_example_activities(&env);
    env.exec(
        "assert(C_AddOns.LoadAddOn('Blizzard_GroupFinder')); LFGListPVEStub_OnShow(LFGListPVEStub)",
    )
    .unwrap();
    env
}

#[cfg(feature = "client-retail")]
#[test]
fn original_group_finder_scenario_creation_retains_supplied_details() {
    let env = gap_group_finder_env();
    seed_premade_scenarios(&env);
    env.exec("assert(not C_LFGList.CreateScenarioListing(16, 320, true, true, 0)); assert(not C_LFGList.CreateScenarioListing(16, 320, true, true, 999))").unwrap();
    for (id, level, private) in [(41, 320, true), (82, 415, false)] {
        env.exec(&format!("LFGListEntryCreation_ListScenarioGroupInternal(LFGListFrame.EntryCreation, GROUP_FINDER_ACTIVITY_CUSTOM_PVE, {level}, true, {private}, {id})")).unwrap();
        let entry = env.state().borrow().lfg_active_entry.clone().unwrap();
        assert_eq!(entry.scenario_id, Some(id));
        assert_eq!(entry.required_item_level, f64::from(level));
        assert_eq!(entry.private_group, private);
        env.exec("C_LFGList.RemoveListing()").unwrap();
    }
}

#[cfg(feature = "client-retail")]
#[test]
fn original_group_finder_friends_list_uses_supplied_names() {
    let env = gap_group_finder_env();
    {
        let state = env.state();
        let mut sim = state.borrow_mut();
        sim.world.premade_listings[0].metadata.bnet_friends = vec!["".into(), "Aster".into()];
        sim.world.premade_listings[0].metadata.character_friends = vec!["Beryl".into()];
        sim.world.premade_listings[1].metadata.guild_mates = vec!["Cedar".into()];
    }
    env.exec(
        r#"
        C_LFGList.Search(2)
        assert(select('#', C_LFGList.GetSearchResultFriends(99999)) == 0)
        assert(#C_LFGList.GetSearchResultFriends(1) == 1)
        local a = LFGListSearchEntryUtil_GetFriendList(1)
        local b = LFGListSearchEntryUtil_GetFriendList(2)
        assert(a:find('Aster') and a:find('Beryl') and not a:find('Cedar'), a)
        assert(b:find('Cedar') and not b:find('Aster'), b)
    "#,
    )
    .unwrap();
}

#[cfg(feature = "client-retail")]
#[test]
fn original_group_finder_invite_dialog_records_each_choice() {
    let env = gap_group_finder_env();
    env.exec(INVITE_OBSERVER).unwrap();
    for (id, accept) in [(1, true), (2, false), (3, true), (4, false)] {
        let category = if id <= 2 { 2 } else { 3 };
        let source = format!(
            "C_LFGList.Search({category}); C_LFGList.ApplyToGroup({id}, false, false, true)"
        );
        env.exec(&source).unwrap();
        seed_invited_application(&env, id);
        let action = if accept { "Accept" } else { "Decline" };
        env.exec(&format!(
            "LFGListInviteDialog.resultID = {id}; LFGListInviteDialog_{action}(LFGListInviteDialog)"
        ))
        .unwrap();
        let (pending, observed): (String, String) = env
            .eval(&format!(
                "return select(3, C_LFGList.GetApplicationInfo({id})), InviteObserved[{id}]"
            ))
            .unwrap();
        assert_eq!(pending, observed);
        assert_eq!(
            pending,
            if accept {
                "inviteaccepted"
            } else {
                "invitedeclined"
            }
        );
    }
}

#[cfg(feature = "client-retail")]
fn seed_invited_application(env: &WowLuaEnv, id: u32) {
    let state = env.state();
    let mut sim = state.borrow_mut();
    let application = sim
        .lfg_applications
        .iter_mut()
        .find(|app| app.search_result_id == id)
        .unwrap();
    application.status = "invited".into();
}

#[cfg(feature = "client-retail")]
#[test]
fn original_group_finder_scenario_search_selects_matching_listings() {
    let env = gap_group_finder_env();
    seed_premade_scenarios(&env);
    crate::common::example_activities::name_example_activities(&env);
    let (a, b): (i64, i64) = env.eval(SCENARIO_SEARCH_LISTINGS).unwrap();
    let (a, b) = (u32::try_from(a).unwrap(), u32::try_from(b).unwrap());
    {
        let state = env.state();
        let mut sim = state.borrow_mut();
        for (id, scenario) in [(a, 41), (b, 82)] {
            sim.world
                .premade_listings
                .iter_mut()
                .find(|row| row.search_result_id == id)
                .unwrap()
                .metadata
                .scenario_id = Some(scenario);
        }
    }
    for (scenario, expected, name) in [(41, a, "Scenario A"), (82, b, "Scenario B")] {
        env.exec(&format!("LFGListCategorySelection_StartFindScenarioGroup(LFGListFrame.CategorySelection, {scenario})")).unwrap();
        assert_eq!(env.state().borrow().lfg_search_result_ids, vec![expected]);
        let text: String = env
            .eval("return LFGListFrame.SearchPanel.SearchBox:GetText()")
            .unwrap();
        assert_eq!(text, name);
    }
}

#[cfg(feature = "client-retail")]
const SCENARIO_SEARCH_LISTINGS: &str = r#"
local a = A_Admin.AddPremadeListing('Scenario A', '', ExampleActivity.custom, 1, 5)
local b = A_Admin.AddPremadeListing('Scenario B', '', ExampleActivity.custom, 1, 5)
return a, b
"#;

#[cfg(feature = "client-retail")]
fn seed_premade_scenarios(env: &WowLuaEnv) {
    let state = env.state();
    let mut sim = state.borrow_mut();
    sim.world.premade_scenario_names = [(41, "Scenario A".into()), (82, "Scenario B".into())]
        .into_iter()
        .collect();
}

#[cfg(feature = "client-retail")]
const INVITE_OBSERVER: &str = r#"
InviteObserved = {}
local observer = CreateFrame('Frame')
observer:RegisterEvent('LFG_LIST_SEARCH_RESULT_UPDATED')
observer:SetScript('OnEvent', function(_, _, id)
    InviteObserved[id] = select(3, C_LFGList.GetApplicationInfo(id))
end)
"#;
