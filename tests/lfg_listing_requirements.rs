#![cfg(any(feature = "client-retail", feature = "client-wowforever"))]

use wow_ui_sim::lua_api::WowLuaEnv;

#[test]
fn listing_requirements_and_application_state_follow_current_inputs() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(r#"
        local lfg = C_LFGList
        A_Admin.SetLfgListingRequirements('{"autoAcceptActivities":[1195],"dungeonScoreCap":1700,"pvpRatingCaps":{"1195":1500,"1188":2000}}')
        assert(lfg.ValidateRequiredDungeonScore(1600) and not lfg.ValidateRequiredDungeonScore(1800))
        assert(not lfg.ValidateRequiredPvpRatingForActivity(1195, 1750))
        assert(lfg.ValidateRequiredPvpRatingForActivity(1188, 1750))
        assert(lfg.CreateListing({activityIDs={1195}}))
        assert(lfg.CanActiveEntryUseAutoAccept())
        assert(lfg.UpdateListing({activityIDs={1188}}))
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
    env.exec(r#"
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
    "#).unwrap();
}

#[cfg(feature = "client-retail")]
#[test]
fn original_mainline_creation_fields_and_score_validation_follow_listing() {
    let env = crate::common::panel_fixtures::setup_env();
    env.exec(r#"
        assert(C_AddOns.LoadAddOn('Blizzard_GroupFinder'))
        LFGListPVEStub_OnShow(LFGListPVEStub)
        local field = assert(LFGListCreationDescription)
        local lfg = C_LFGList
        field:SetText('First group')
        assert(lfg.CreateListing({activityIDs={1195}}))
        assert(lfg.GetActiveEntryInfo().comment == 'First group')
        lfg.ClearCreationTextFields()
        assert(field:GetText() == '')
        lfg.CopyActiveEntryInfoToCreationFields()
        assert(field:GetText() == 'First group')
        field:SetText('Second group')
        assert(lfg.UpdateListing({activityIDs={1188}}))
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
            local field = LFGListingFrame.ActivityView.Comment.EditBox
            local lfg = C_LFGList
            for _, comment in ipairs({'First group','Second group'}) do
                field:SetText(comment)
                assert(lfg.CreateListing({activityIDs={lfg.GetAvailableActivities()[1]}}))
                lfg.ClearCreationTextFields()
                assert(field:GetText() == '')
                lfg.CopyActiveEntryInfoToCreationFields()
                assert(field:GetText() == comment)
                lfg.RemoveListing()
            end
        "#).unwrap();
    });
}
