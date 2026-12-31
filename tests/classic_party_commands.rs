//! Invitations, loot method, countdown and the pending invite dialog at the
//! original party code of Mists, Era and Anniversary.
#![cfg(classic_client_api)]

use crate::classic_bags_bank::classic_env;
use crate::common::panel_fixtures::recorded_lua_errors;

fn run(lua: &str) {
    let env = classic_env();
    env.exec("A_Admin.SetManualClock(100); A_Admin.SetPartySize(0)")
        .unwrap();
    env.exec(lua).unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(recorded_lua_errors(&env), Vec::<String>::new());
}

#[test]
fn the_invite_command_fills_a_party_led_by_the_player() {
    run(r#"
        local updates = 0
        local listener = CreateFrame('Frame')
        listener:RegisterEvent('GROUP_ROSTER_UPDATE')
        listener:SetScript('OnEvent', function() updates = updates + 1 end)
        assert(not IsInGroup())
        SlashCmdList.INVITE('Ada')
        A_Admin.AdvanceTime(.1)
        assert(updates > 0 and IsInGroup() and UnitName('party1') == 'Ada')
        assert(UnitIsGroupLeader('player'))
        C_PartyInfo.InviteUnit('Ada')
        assert(GetNumGroupMembers() == 2, 'a member is not invited again')
        for _, name in ipairs({'Bea', 'Cy', 'Dee', 'Eve'}) do C_PartyInfo.InviteUnit(name) end
        assert(GetNumGroupMembers() == 5 and not IsInRaid(), 'a party has five members')
    "#);
}

#[test]
fn the_request_command_asks_a_leader_for_an_invitation() {
    run(r#"
        SlashCmdList.REQUEST_INVITE('Ada')
        local kind, name = A_Admin.GetOutgoingPartyInvite()
        assert(kind == 'request' and name == 'Ada' and not IsInGroup())
    "#);
}

#[test]
fn a_member_who_does_not_lead_invites_nobody() {
    run(r#"
        C_PartyInfo.InviteUnit('Ada')
        C_PartyInfo.PromoteToLeader('party1')
        C_PartyInfo.InviteUnit('Bea')
        assert(GetNumGroupMembers() == 2)
        assert(C_PartyInfo.SetLootMethod(Enum.LootMethod.Freeforall) == false)
        assert(C_PartyInfo.GetLootMethod() == Enum.LootMethod.Group)
    "#);
}

#[test]
fn the_loot_commands_select_the_method_and_the_master() {
    run(r#"
        C_PartyInfo.InviteUnit('Ada')
        SlashCmdList.LOOT_FFA('')
        assert(C_PartyInfo.GetLootMethod() == Enum.LootMethod.Freeforall)
        -- The stock master command needs GetSlashCmdTarget, which no classic client has.
        assert(C_PartyInfo.SetLootMethod(Enum.LootMethod.Masterlooter, 'Ada'))
        local method, party, raid = C_PartyInfo.GetLootMethod()
        assert(method == Enum.LootMethod.Masterlooter and party == 1 and raid == nil)
        PlayerFrame_UpdatePartyLeader()
        assert(not PlayerMasterIcon:IsShown())
        assert(C_PartyInfo.SetLootMethod(Enum.LootMethod.Masterlooter, UnitName('player')))
        assert(select(2, C_PartyInfo.GetLootMethod()) == 0)
        PlayerFrame_UpdatePartyLeader()
        assert(PlayerMasterIcon:IsShown(), 'index 0 is the player')
        assert(C_PartyInfo.SetLootMethod(Enum.LootMethod.Masterlooter, 'Nobody') == false)
        assert(select(2, C_PartyInfo.GetLootMethod()) == 0)
        SlashCmdList.LOOT_ROUNDROBIN('')
        method, party, raid = C_PartyInfo.GetLootMethod()
        assert(method == Enum.LootMethod.Roundrobin and party == nil and raid == nil)
    "#);
}

#[test]
fn the_countdown_starts_and_stops_the_timer_of_the_window() {
    run(r#"
        local function countdowns()
            local count = 0
            for _, timer in pairs(TimerTracker.timerList) do
                if not timer.isFree and timer.type == Enum.StartTimerType.PlayerCountdown then
                    count = count + 1
                end
            end
            return count
        end
        local events = {}
        local listener = CreateFrame('Frame')
        listener:RegisterEvent('START_PLAYER_COUNTDOWN')
        listener:RegisterEvent('CANCEL_PLAYER_COUNTDOWN')
        listener:SetScript('OnEvent', function(_, event, guid, seconds)
            events[#events + 1] = event
            assert(guid == UnitGUID('player'))
        end)
        assert(C_PartyInfo.DoCountdown(10) == true)
        assert(countdowns() == 1 and events[1] == 'START_PLAYER_COUNTDOWN')
        assert(C_PartyInfo.DoCountdown(0) == true)
        assert(events[2] == 'CANCEL_PLAYER_COUNTDOWN')
    "#);
}

#[test]
fn the_pending_invite_dialog_names_the_queues_that_end() {
    run(r#"
        assert(GetNextPendingInviteConfirmation() == nil)
        A_Admin.SetPendingInviteConfirmations([=[[
            {"id": "a", "confirmationType": 3, "name": "Ada", "guid": "Player-1-000000AA",
             "level": 20, "roles": ["TANK"],
             "invalidQueues": [{"queueType": "pvp", "mapName": "Warsong Gulch"}]},
            {"id": "b", "confirmationType": 2, "name": "Bea", "guid": "Player-1-000000BB",
             "referral": {"guid": "Player-1-000000CC", "name": "Cy"}}
        ]]=])
        local dialog = assert(StaticPopup_FindVisible('GROUP_INVITE_CONFIRMATION'))
        assert(dialog.data == 'a')
        local queues = C_PartyInfo.GetInviteConfirmationInvalidQueues('a')
        assert(#queues == 1 and queues[1].mapName == 'Warsong Gulch')
        local warnings = CreatePendingInviteConfirmationText_GetWarnings('a', 'Ada')
        assert(warnings:find('Warsong Gulch', 1, true), warnings)
        local _, _, _, roles, _, level = GetInviteConfirmationInfo('a')
        assert(roles.TANK and not roles.HEALER and level == 20)

        dialog:GetButton1():Click()
        A_Admin.AdvanceTime(.6)
        dialog = assert(StaticPopup_FindVisible('GROUP_INVITE_CONFIRMATION'), 'the next request')
        assert(dialog.data == 'b')
        assert(select(2, GetInviteReferralInfo('b')) == 'Cy')
        dialog:GetButton2():Click()
        A_Admin.AdvanceTime(.6)
        assert(not StaticPopup_FindVisible('GROUP_INVITE_CONFIRMATION'))
        assert(select('#', C_PartyInfo.GetInviteConfirmationInvalidQueues('b')) == 0)
    "#);
}

/// The stock map asks the commentator for each empty slot of the party.
#[test]
fn the_world_map_shows_the_members_of_a_small_party() {
    run(r#"
        C_PartyInfo.InviteUnit('Ada')
        ToggleWorldMap()
        assert(WorldMapFrame:IsShown())
        local pin = assert(WorldMapFrame:EnumeratePinsByTemplate('GroupMembersPinTemplate')(),
            'the pin of the group')
        local units = {}
        hooksecurefunc(pin, 'AddUnit', function(_, unit) units[unit] = true end)
        pin:SetNeedsFullUpdate()
        A_Admin.AdvanceTime(.1)
        assert(units.player and units.party1 and not units.party2)
    "#);
}

#[test]
fn the_arena_team_commands_find_no_team() {
    run(r#"
        for _, command in ipairs({ 'TEAM_INVITE', 'TEAM_QUIT', 'TEAM_UNINVITE', 'TEAM_CAPTAIN', 'TEAM_DISBAND' }) do
            C_Macro.RunMacroText(_G['SLASH_' .. command .. '1'] .. ' 2 Ada')
        end
        assert(not GetCurrentArenaSeasonUsesTeams())
        assert(not StaticPopup_Visible('CONFIRM_TEAM_DISBAND'))
    "#);
}

#[test]
fn the_performance_report_command_runs() {
    run("SlashCmdList.PERFREPORT('')");
}
