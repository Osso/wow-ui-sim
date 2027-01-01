//! Wrath social frame: who, ignore, friend and guild globals over the shared models.
#![cfg(feature = "client-wrath")]

use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::lua_api::state::GuildMember;

const SYSTEM_LINES: &str = r#"
    Lines = {}
    local frame = CreateFrame("Frame")
    frame:RegisterEvent("CHAT_MSG_SYSTEM")
    frame:SetScript("OnEvent", function(_, _, text) Lines[#Lines + 1] = text end)
"#;

fn env() -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("WowLuaEnv init");
    env.exec(SYSTEM_LINES).expect("record system lines");
    env
}

#[test]
fn who_rows_are_tuples_that_sort_and_filter() {
    env()
        .exec(
            r#"
        SetWhoToUI(1)
        SendWho("")
        local shown, total = GetNumWhoResults()
        assert(shown == 2 and total == 2)
        local name, guild, level, race, class, zone, file = GetWhoInfo(1)
        assert(name == "Alyth" and guild == "Heroes of Azeroth" and level == 80)
        assert(race == "Human" and class == "Paladin" and zone == "Stormwind City")
        assert(file == "PALADIN")
        SortWho("name")
        SortWho("name")
        assert(GetWhoInfo(1) == "Brennor", "a second click reverses the column")
        SendWho("aly")
        assert(GetNumWhoResults() == 1 and GetWhoInfo(1) == "Alyth")
    "#,
        )
        .unwrap();
}

#[test]
fn ignore_list_edits_select_and_report() {
    env()
        .exec(
            r#"
        assert(GetNumIgnores() == 0 and GetSelectedIgnore() == 0)
        AddIgnore("")
        DelIgnore(nil)
        assert(GetNumIgnores() == 0 and #Lines == 0)
        AddIgnore("Garrosh")
        assert(GetNumIgnores() == 1 and GetIgnoreName(1) == "Garrosh")
        assert(Lines[#Lines] == format(ERR_IGNORE_ADDED_S, "Garrosh"), Lines[#Lines])
        SetSelectedIgnore(1)
        assert(GetSelectedIgnore() == 1)
        AddOrDelIgnore("garrosh")
        assert(GetNumIgnores() == 0 and GetSelectedIgnore() == 0)
        assert(BNGetNumBlocked() == 0 and BNGetNumBlockedToons() == 0)
        assert(BNGetSelectedBlock() == 0 and BNGetSelectedToonBlock() == 0)
    "#,
        )
        .unwrap();
}

#[test]
fn an_added_friend_can_be_selected_noted_and_removed() {
    env()
        .exec(
            r#"
        local before = GetNumFriends()
        AddFriend("Newcomer")
        assert(GetNumFriends() == before + 1)
        assert(Lines[#Lines] == format(ERR_FRIEND_ADDED_S, "Newcomer"), Lines[#Lines])
        local slot
        for index = 1, GetNumFriends() do
            if GetFriendInfo(index) == "Newcomer" then slot = index end
        end
        SetSelectedFriend(slot)
        assert(GetSelectedFriend() == slot, "a new friend keeps the selection")
        SetFriendNotes(slot, "from the who list")
        assert(select(7, GetFriendInfo(slot)) == "from the who list")
        RemoveFriend(slot)
        assert(GetNumFriends() == before and select(1, GetFriendInfo("Newcomer")) == nil)
    "#,
        )
        .unwrap();
}

#[test]
fn guild_roster_sorts_hides_notes_and_demotes() {
    let env = env();
    env.exec(
        r#"
        A_Admin.SetGuildRanks({
            {name = "Guild Master", flags = {}},
            {name = "Officer", flags = {}},
            {name = "Member", flags = {}},
            {name = "Initiate", flags = {}},
        })
        A_Admin.JoinGuild("Testers", "Guild Master", 5)
    "#,
    )
    .unwrap();
    let member = |name: &str, rank_index, online| GuildMember {
        name: name.into(),
        guid: None,
        rank_index,
        online,
        offline_hours: if online { 0 } else { 400 * 24 + 5 },
    };
    env.state().borrow_mut().world.guild_members =
        vec![member("Zed", 2, false), member("Amy", 3, true)];
    env.exec(
        r#"
        SetGuildRosterSelection(1)
        SortGuildRoster("name")
        assert(GetGuildRosterInfo(1) == "Amy" and GetGuildRosterSelection() == 2)
        SortGuildRoster("name")
        assert(GetGuildRosterInfo(1) == "Zed" and GetGuildRosterSelection() == 1)
        GuildRosterSetPublicNote(1, "tank")
        GuildRosterSetOfficerNote(1, "trial")
        local _, _, rankIndex, _, _, _, note, officerNote = GetGuildRosterInfo(1)
        assert(note == "tank" and officerNote == "trial" and rankIndex == 1)
        GuildDemote("Zed")
        assert(select(3, GetGuildRosterInfo(1)) == 2)
        assert(select(10, GetGuildRosterInfo(1)) == "", "Wrath status is text")
        SetGuildRosterShowOffline(nil)
        assert(not GetGuildRosterShowOffline())
        SetGuildInfoText("Raid on Sunday")
        assert(GetGuildInfoText() == "Raid on Sunday")
        local years, months, days, hours = GetGuildRosterLastOnline(1)
        assert(years == 1 and months == 1 and days == 5 and hours == 5)
    "#,
    )
    .unwrap();
}

#[test]
fn a_sent_whisper_returns_as_an_inform_event() {
    env()
        .exec(
            r#"
        local text, target
        local frame = CreateFrame("Frame")
        frame:RegisterEvent("CHAT_MSG_WHISPER_INFORM")
        frame:SetScript("OnEvent", function(_, _, message, name) text, target = message, name end)
        SendChatMessage("on my way", "WHISPER", nil, "Arthax")
        assert(text == "on my way" and target == "Arthax", tostring(text))
    "#,
        )
        .unwrap();
}

#[test]
fn a_joined_channel_lists_and_selects_its_roster() {
    env()
        .exec(
            r#"
        JoinPermanentChannel("Guildless", nil, 1)
        assert(GetNumDisplayChannels() == 1)
        local name, header, _, number, count, active, category, voice = GetChannelDisplayInfo(1)
        assert(name == "Guildless" and not header and number == 1 and count == 1 and active)
        assert(category == "CHANNEL_CATEGORY_CUSTOM" and voice == nil)
        assert(GetSelectedDisplayChannel() == nil)
        SetSelectedDisplayChannel(1)
        assert(GetSelectedDisplayChannel() == 1 and IsDisplayChannelOwner())
        local member, owner = GetChannelRosterInfo(1, 1)
        assert(member == UnitName("player") and owner == 1)
        assert(GetChannelRosterInfo(1, 2) == nil)
        LeaveChannelByName("Guildless")
        assert(GetNumDisplayChannels() == 0 and GetSelectedDisplayChannel() == nil)
    "#,
        )
        .unwrap();
}

#[test]
fn the_raid_button_converts_a_party_and_sends_the_roster_event() {
    env()
        .exec(
            r#"
        A_Admin.SetPartySize(4)
        local updates = 0
        local frame = CreateFrame("Frame")
        frame:RegisterEvent("RAID_ROSTER_UPDATE")
        frame:SetScript("OnEvent", function() updates = updates + 1 end)
        ConvertToRaid()
        assert(GetNumRaidMembers() == 5 and updates == 1, GetNumRaidMembers())
    "#,
        )
        .unwrap();
}

#[test]
fn the_dungeon_finder_lists_and_queues_northrend_dungeons() {
    env()
        .exec(
            r#"
        local info = GetLFDChoiceInfo()
        assert(info[202][1] == "Utgarde Keep" and info[202][9] == -4 and info[202][8] == 2)
        assert(next(GetLFDChoiceLockedState()) == nil)
        assert(select(8, GetLFGDungeonInfo(262)) == 2, "random queue of this expansion")
        ClearAllLFGDungeons()
        SetLFGDungeon(202)
        JoinLFG()
        local queued = GetLFGQueuedList({})
        assert(queued[202], "Wrath passes no category")
        assert(select(3, GetLFGInfoServer()), "queued")
        SetLFGComment("summoner")
        assert(select(6, GetLFGInfoServer()) == "summoner")
        LeaveLFG()
        assert(not select(3, GetLFGInfoServer()))
        assert(SearchLFGGetNumResults() == 0)
    "#,
        )
        .unwrap();
}

#[test]
fn joining_a_battleground_queues_the_selected_one() {
    env()
        .exec(
            r#"
        assert(GetCurrentArenaSeason() > 0, "in season")
        SortBGList()
        for index = 1, GetNumBattlegroundTypes() do
            local name = GetBattlegroundInfo(index)
            assert(name ~= "Silvershard Mines")
            if name == "Alterac Valley" then
                RequestBattlegroundInstanceInfo(index)
            end
        end
        JoinBattlefield(0)
        local status, map = GetBattlefieldStatus(1)
        assert(status == "queued" and map == "Alterac Valley", tostring(map))
        LeaveBattlefield()
    "#,
        )
        .unwrap();
}

#[test]
fn loot_window_and_roll_give_the_wrath_return_order() {
    env()
        .exec(
            r##"
        A_Admin.AddLootItem(2589, 3)
        assert(LootSlotIsItem(1) == 1 and not LootSlotIsItem(2) and not LootSlotIsCoin(1))
        assert(select("#", GetLootSlotInfo(1)) == 5)
        local _, _, quantity, quality = GetLootSlotInfo(1)
        assert(quantity == 3 and ITEM_QUALITY_COLORS[quality])
        assert(not HasKey())

        A_Admin.StartLootRoll(9, 60000, "Frostmourne", "Interface\\Icons\\INV_Sword_04", 5, 284)
        assert(select("#", GetLootRollItemInfo(9)) == 12)
        local reason = select(11, GetLootRollItemInfo(9))
        assert(_G["LOOT_ROLL_INELIGIBLE_REASON" .. reason])
    "##,
        )
        .unwrap();
}
