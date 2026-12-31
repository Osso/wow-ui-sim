//! The stock buttons of the group finder windows on the classic clients.
//! Contract: docs/specs/classic-group-finder.md.
#![cfg(any(
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary"
))]

use crate::classic_bags_bank::classic_env;
use crate::common::panel_fixtures::recorded_lua_errors;
use wow_ui_sim::lua_api::WowLuaEnv;

fn run(env: &WowLuaEnv, script: &str) {
    env.exec(script).unwrap();
    assert_eq!(recorded_lua_errors(env), Vec::<String>::new());
}

/// Without a queue, a group or an applicant every query has its empty answer.
#[test]
fn the_group_finder_queries_are_empty_at_rest() {
    run(
        &classic_env(),
        r#"
        assert(GetLFGBootProposal() == false)
        assert(not GetLFGReadyCheckUpdate())
        assert(not IsAllowedToUserTeleport())
        assert(select('#', C_LFGList.GetApplicants()) == 0 or #C_LFGList.GetApplicants() == 0)
        assert(C_LFGList.GetNumApplicants() == 0)
        assert(not C_LFGList.IsCurrentlyApplying())
        assert(not C_LFGList.IsPlayerAuthenticatedForLFG(2))
        assert(not C_ChallengeMode.IsChallengeModeResettable())
        "#,
    );
}

/// `Classic/LFGList.lua:2046` saves the languages of the search menu.
#[test]
fn the_search_keeps_the_saved_languages() {
    run(
        &classic_env(),
        r#"
        assert(C_LFGList.SaveLanguageSearchFilter({ deDE = true, frFR = false }) == true)
        local saved = C_LFGList.GetLanguageSearchFilter()
        assert(saved.deDE == true and not saved.frFR)
        "#,
    );
}

/// `LevelUpDisplay.lua:361-377` reads the dungeons and the raids of the new level.
#[test]
fn the_level_up_instances_are_the_finder_rows_of_that_level() {
    let env = classic_env();
    let row = |env: &WowLuaEnv| {
        env.state()
            .borrow()
            .lfd_dungeons
            .iter()
            .find(|row| row.dungeon_id > 0 && !row.is_random && row.is_raid() == Some(false))
            .map(|row| (row.dungeon_id, row.min_level))
            .expect("a dungeon row")
    };
    let (id, level) = row(&env);
    run(
        &env,
        &format!(
            r#"
            assert(tContains(C_LFGInfo.GetLevelUpInstances({level}, false), {id}))
            assert(not tContains(C_LFGInfo.GetLevelUpInstances({level}, true), {id}))
            assert(#C_LFGInfo.GetLevelUpInstances(1000, false) == 0)
            "#
        ),
    );
}

/// The Era table has 57 Elwynn Forest and 47 Molten Core without a group size.
#[cfg(not(feature = "client-mists"))]
#[test]
fn the_level_up_instances_have_no_zone_and_know_the_raids() {
    run(
        &classic_env(),
        r#"
        local function has(id, raid)
            for level = 0, 60 do
                if tContains(C_LFGInfo.GetLevelUpInstances(level, raid), id) then return true end
            end
            return false
        end
        assert(not has(57, false) and not has(57, true))
        assert(has(47, true) and not has(47, false))
        "#,
    );
}

#[cfg(feature = "client-mists")]
mod mists {
    use super::*;
    use wow_ui_sim::lua_api::state::LfgBootProposal;

    #[test]
    fn the_role_check_popup_answers_the_role_check() {
        let env = classic_env();
        for (button, accepted) in [("Accept", true), ("Decline", false)] {
            run(
                &env,
                &format!(
                    r#"
                    A_Admin.SetLFGRoleCheck(LE_LFG_CATEGORY_LFD, 1, 5, 5, false)
                    A_Admin.SetLFGRoleCheckAvailability(7, 0)
                    A_Admin.FireEvent('LFG_ROLE_CHECK_SHOW', false)
                    assert(LFDRoleCheckPopup:IsVisible())
                    local damage = LFDRoleCheckPopupRoleButtonDPS.checkButton
                    if not damage:GetChecked() then damage:Click() end
                    LFDRoleCheckPopup{button}Button:Click()
                    assert(not LFDRoleCheckPopup:IsShown())
                    assert(not GetLFGRoleUpdate())
                    "#
                ),
            );
            let response = env.state().borrow().lfg_role_check_response;
            assert_eq!(response, Some(accepted));
        }
    }

    #[test]
    fn the_vote_dialog_records_the_vote() {
        let env = classic_env();
        for (button, vote) in [("GetButton1", true), ("GetButton2", false)] {
            env.state().borrow_mut().lfg_boot_proposal = Some(LfgBootProposal {
                target: "Aster".into(),
                reason: "AFK".into(),
                total_votes: 3,
                boot_votes: 2,
                time_left: 30.0,
                vote: None,
            });
            run(
                &env,
                &format!(
                    r#"
                    A_Admin.FireEvent('LFG_BOOT_PROPOSAL_UPDATE')
                    local dialog = assert(StaticPopup_FindVisible('VOTE_BOOT_PLAYER'))
                    dialog:{button}():Enable()
                    dialog:{button}():Click()
                    assert(not StaticPopup_FindVisible('VOTE_BOOT_PLAYER'))
                    "#
                ),
            );
            let recorded = env.state().borrow().lfg_boot_proposal.clone();
            assert_eq!(recorded.unwrap().vote, Some(vote));
        }
    }

    #[test]
    fn the_raid_finder_button_joins_and_leaves_the_selected_wing() {
        run(
            &classic_env(),
            r#"
            A_Admin.SetManualClock(100)
            local id, _, _, _, _, level = GetRFDungeonInfo(1)
            A_Admin.SetPlayerLevel(level)
            PVEFrame_ToggleFrame('GroupFinderFrame', RaidFinderFrame)
            RaidFinderQueueFrame_SetRaid(id)
            local button = RaidFinderFrameFindRaidButton
            assert(button:IsVisible() and button:IsEnabled())
            button:Click()
            A_Admin.AdvanceTime(.3)
            assert(GetLFGMode(LE_LFG_CATEGORY_RF, id) == 'queued')
            assert(button:GetText() == LEAVE_QUEUE)
            button:Click()
            A_Admin.AdvanceTime(.3)
            assert(GetLFGMode(LE_LFG_CATEGORY_RF, id) ~= 'queued')
            "#,
        );
    }

    #[test]
    fn the_applicant_row_invites_and_declines() {
        run(
            &classic_env(),
            r#"
            -- A full group gets the question about a raid group instead of the invitation.
            A_Admin.SetPartySize(2)
            local lfg = C_LFGList
            local raids = 114
            assert(lfg.CreateListing({activityIDs = {lfg.GetAvailableActivities(raids)[1]}}))
            LFGListApplicationViewer_UpdateInfo(LFGListFrame.ApplicationViewer)
            A_Admin.SetLfgApplicants([[
                [{"applicantID":41,"displayOrderID":1,"applicationStatus":"applied","members":[
                    {"name":"Aster","class":"PALADIN","localizedClass":"Paladin","level":90,"itemLevel":480,"tank":true,"assignedRole":"TANK"}]},
                 {"applicantID":82,"displayOrderID":2,"applicationStatus":"applied","members":[
                    {"name":"Beryl","class":"PRIEST","localizedClass":"Priest","level":90,"itemLevel":490,"healer":true,"assignedRole":"HEALER"}]}]
            ]])
            assert(#lfg.GetApplicants() == 2, #lfg.GetApplicants())
            local function row(id)
                local button = CreateFrame('Button', nil, UIParent, 'LFGListApplicantTemplate')
                button.applicantID = id
                LFGListApplicationViewer_UpdateApplicant(button, id)
                return button
            end
            local first, second = row(41), row(82)
            local function shows(row, name)
                local text = row.Members[1].Name:GetText()
                assert(text == name, tostring(text))
            end
            shows(first, 'Aster')
            shows(second, 'Beryl')
            first.InviteButton:Click()
            second.DeclineButton:Click()
            local function pends(id, status)
                local info = lfg.GetApplicantInfo(id)
                local pending = info and info.pendingApplicationStatus
                assert(pending == status, id .. ' ' .. tostring(pending))
            end
            pends(41, 'invited')
            pends(82, 'declined')
            "#,
        );
    }

    #[test]
    fn the_reset_dialog_ends_a_resettable_challenge() {
        run(
            &classic_env(),
            r#"
            A_Admin.SetChallengeModeMapInfo(2, {name = 'Temple', id = 2, timeLimit = 1800, texture = 123, backgroundTexture = 456, mapID = 960})
            A_Admin.StartChallengeRun({mapChallengeModeID = 2, eventMapID = 960, level = 0, affixIDs = {},
                wasActiveKeystoneCharged = false, numDeaths = 0, timeLost = 0})
            A_Admin.SetChallengeModeResettable(true)
            assert(C_ChallengeMode.IsChallengeModeActive() and C_ChallengeMode.IsChallengeModeResettable())
            UnitPopupResetChallengeModeButtonMixin:OnClick()
            StaticPopup_FindVisible('CONFIRM_RESET_CHALLENGE_MODE'):GetButton1():Click()
            assert(not C_ChallengeMode.IsChallengeModeActive())
            "#,
        );
    }
}
