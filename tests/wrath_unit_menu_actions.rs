//! Wrath unit right-click menu actions change simulator state.
#![cfg(feature = "client-wrath")]

use crate::common::panel_fixtures::setup_env;
use wow_ui_sim::lua_api::WowLuaEnv;

fn env() -> WowLuaEnv {
    WowLuaEnv::new().expect("WowLuaEnv init")
}

#[test]
fn difficulty_selection_and_instance_reset_need_no_instance() {
    let env = env();
    env.exec(
        r#"
        assert(GetDungeonDifficulty() == 1 and GetRaidDifficulty() == 1)
        SetDungeonDifficulty(2)
        SetRaidDifficulty(4)
        assert(GetDungeonDifficulty() == 2 and GetRaidDifficulty() == 4)
        ResetInstances()
    "#,
    )
    .unwrap();
    assert_eq!(env.state().borrow().world.instance_reset_requests, 1);
    env.state().borrow_mut().world.in_instance = true;
    env.exec("SetDungeonDifficulty(1); ResetInstances()")
        .unwrap();
    assert_eq!(env.state().borrow().world.instance_reset_requests, 1);
    assert_eq!(
        env.state().borrow().world.selected_dungeon_difficulty,
        Some(2)
    );
}

#[test]
fn party_leader_changes_loot_and_leadership() {
    let env = env();
    env.exec(
        r#"
        A_Admin.SetPartySize(4)
        local first = UnitName("party1")
        SetLootMethod("master", first, 1)
        local method, partyIndex = GetLootMethod()
        assert(method == "master" and partyIndex == 1, method)
        SetLootMethod("group")
        assert(GetLootMethod() == "group")
        SetLootThreshold(4)
        assert(GetLootThreshold() == 4)
        SetOptOutOfLoot(1)
        assert(GetOptOutOfLoot())
        PromoteToLeader("party1", 1)
        assert(UnitIsPartyLeader("party1") and not IsPartyLeader())
        SetLootMethod("freeforall")
        assert(GetLootMethod() == "group", "only the leader changes the loot method")
    "#,
    )
    .unwrap();
}

/// `FriendsFrame.lua:1304` and `UnitPopup.lua:1172` pass two units.
#[test]
fn a_party_member_is_on_the_server_of_the_player() {
    let env = env();
    env.exec(
        r#"
        A_Admin.SetPartySize(2)
        assert(UnitIsSameServer("player", "party1") == true)
        assert(UnitIsSameServer("party1", "player") == true)
        assert(UnitIsSameServer("player", "party4") == false, "no such unit")
        assert(not pcall(UnitIsSameServer, "player"), "the second unit is required")
    "#,
    )
    .unwrap();
}

#[test]
fn raid_leader_assigns_assistant_and_main_tank() {
    let env = env();
    env.exec(
        r#"
        A_Admin.SetPartySize(9)
        local first = UnitName("party1")
        local updates = 0
        local frame = CreateFrame("Frame")
        frame:RegisterEvent("RAID_ROSTER_UPDATE")
        frame:SetScript("OnEvent", function() updates = updates + 1 end)
        PromoteToAssistant(first, 1)
        SetPartyAssignment("MAINTANK", first, 1)
        local name, rank, _, _, _, _, _, _, _, assignment = GetRaidRosterInfo(2)
        assert(name == first and rank == 1 and assignment == "MAINTANK", name)
        assert(UnitIsRaidOfficer("party1") and GetPartyAssignment("MAINTANK", first, 1))
        assert(IsRaidOfficer() == 1 and updates == 2, updates)
        DemoteAssistant(first, 1)
        ClearPartyAssignment("MAINTANK", first, 1)
        name, rank, _, _, _, _, _, _, _, assignment = GetRaidRosterInfo(2)
        assert(rank == 0 and assignment == nil)
    "#,
    )
    .unwrap();
}

#[test]
fn invite_duel_and_pvp_toggle_are_visible() {
    let env = env();
    env.exec(
        r#"
        local lines, flags = {}, 0
        local frame = CreateFrame("Frame")
        frame:RegisterEvent("CHAT_MSG_SYSTEM")
        frame:RegisterEvent("PLAYER_FLAGS_CHANGED")
        frame:SetScript("OnEvent", function(_, event, text)
            if event == "CHAT_MSG_SYSTEM" then lines[#lines + 1] = text else flags = flags + 1 end
        end)
        assert(GetAutoCompletePresenceID("Nobody") == nil)
        InviteUnit("Jaina")
        A_Admin.SetTarget("Arthax", 80, 1, false)
        StartDuel("target", 1)
        assert(lines[1] == format(ERR_INVITE_PLAYER_S, "Jaina"), lines[1])
        assert(lines[2] == ERR_DUEL_REQUESTED, lines[2])
        SetPVP(1)
        assert(GetPVPDesired() == 1 and UnitIsPVP("player") and not IsPVPTimerRunning())
        SetPVP(nil)
        assert(GetPVPDesired() == 0 and UnitIsPVP("player") and IsPVPTimerRunning())
        assert(GetPVPTimer() > 299000 and flags == 2, flags)
    "#,
    )
    .unwrap();
}

#[test]
fn guild_invite_dialog_joins_or_refuses() {
    let env = setup_env();
    env.exec(
        r#"
        assert(IsPlayerInGuildFromGUID == nil, "3.3.5a does not have it")
        for button, guild in ipairs({"Night Watch", false}) do
            A_Admin.ClearGuild()
            A_Admin.OfferGuildInvite({inviter = "Aster", guildName = "Night Watch",
                guildAchievementPoints = 0, oldGuildName = "", isNewGuild = false,
                rankName = "Initiate", numMembers = 12})
            local dialog = assert(StaticPopup_FindVisible("GUILD_INVITE"))
            _G[dialog:GetName() .. "Button" .. button]:Click()
            assert(not StaticPopup_FindVisible("GUILD_INVITE"))
            assert((GetGuildInfo("player") or false) == guild)
        end
    "#,
    )
    .unwrap();
}

#[test]
fn loot_quality_color_is_a_complete_escape() {
    let env = env();
    env.exec(r#"assert(ITEM_QUALITY_COLORS[2].hex:match("^|cff%x%x%x%x%x%x$"), ITEM_QUALITY_COLORS[2].hex)"#)
        .unwrap();
}
