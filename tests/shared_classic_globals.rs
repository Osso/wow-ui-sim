//! Old globals that Retail, PTR and Forever still have and that share the model of the classic
//! clients (docs/specs/shared-classic-globals.md).
#![cfg(modern_retail_api)]

use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::lua_api::state::{BagItem, FriendOfFriend, LootSlot};

fn check(lua: &str) {
    WowLuaEnv::new().unwrap().exec(lua).unwrap();
}

#[test]
fn a_battle_tag_check_keeps_the_character_for_the_confirmation() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        C_BattleNet.SendVerifiedBattleNetFriendInvite()
        BNCheckBattleTagInviteToUnit("player")
        C_BattleNet.SendVerifiedBattleNetFriendInvite()
        C_BattleNet.BNCheckBattleTagInviteToRecentAlly("Player-0-00000000")
        C_BattleNet.SendVerifiedBattleNetFriendInvite()
        BNCheckBattleTagInviteToGuildMember("Muradin")
        C_BattleNet.SendVerifiedBattleNetFriendInvite()
        C_BattleNet.SendVerifiedBattleNetFriendInvite()
        "#,
    )
    .unwrap();
    let state = env.state().borrow();
    let sent = &state.bnet_outgoing_friend_requests;
    assert_eq!(sent, &[("Muradin".to_string(), String::new())]);
}

#[test]
fn a_battle_tag_check_names_its_usage() {
    check(
        r#"
        for call, usage in pairs({
            [BNCheckBattleTagInviteToUnit] = 'Usage: BNCheckBattleTagInviteToUnit("unit")',
            [BNCheckBattleTagInviteToGuildMember] = 'Usage: BNCheckBattleTagInviteToGuildMember("name")',
            [C_BattleNet.BNCheckBattleTagInviteToRecentAlly] =
                "Usage: C_BattleNet.BNCheckBattleTagInviteToRecentAlly(recentAllyGUID)",
        }) do
            local ok, message = pcall(call, {})
            assert(not ok and message:find(usage, 1, true), message)
        end
        BNCheckBattleTagInviteToUnit(12)
        "#,
    );
}

#[test]
fn a_friend_of_a_friend_gets_a_request_by_id() {
    let env = WowLuaEnv::new().unwrap();
    let row = FriendOfFriend {
        id: 202,
        account_name: "Potential".into(),
        mutual: false,
    };
    let mut sim = env.state().borrow_mut();
    sim.world.friend_of_friend_rows.insert(102, vec![row]);
    drop(sim);
    env.exec(r#"BNSendFriendInviteByID(203, "no") BNSendFriendInviteByID(202, "hello")"#)
        .unwrap();
    let state = env.state().borrow();
    let sent = &state.bnet_outgoing_friend_requests;
    assert_eq!(sent, &[("Potential".to_string(), "hello".to_string())]);
}

#[test]
fn a_confirmed_loot_slot_goes_to_the_bags() {
    let env = WowLuaEnv::new().unwrap();
    env.state().borrow_mut().loot_slots = vec![LootSlot::Item(BagItem {
        owned_identity: None,
        item_id: 6948,
        stack_count: 1,
        hyperlink: None,
        durability: None,
        applied_transmog: None,
    })];
    env.exec(
        r#"
        assert(not IsMasterLooter() and GetMasterLootCandidate(1, 1) == nil)
        local before = C_Item.GetItemCount(6948)
        GiveMasterLoot(1, 1)
        ConfirmLootSlot(2)
        assert(C_Item.GetItemCount(6948) == before, "no slot was taken")
        ConfirmLootSlot(1)
        assert(C_Item.GetItemCount(6948) == before + 1)
        "#,
    )
    .unwrap();
}

#[test]
fn the_guild_list_has_a_selection_and_an_order() {
    let env = WowLuaEnv::new().unwrap();
    {
        let mut sim = env.state().borrow_mut();
        let member = sim.world.guild_members[0].clone();
        sim.world.guild_members = ["Muradin", "Arthas"]
            .map(|name| {
                let mut member = member.clone();
                member.name = name.into();
                member.online = name == "Muradin";
                member.offline_hours = 50;
                member
            })
            .into();
    }
    env.exec(
        r##"
        SetGuildRosterSelection(1)
        SortGuildRoster("name")
        assert(GetGuildRosterInfo(1):find("Arthas", 1, true) and GetGuildRosterSelection() == 2)
        local years, months, days, hours = GetGuildRosterLastOnline(1)
        assert(years == 0 and months == 0 and days == 2 and hours == 2)
        assert(select("#", GetGuildRosterLastOnline(2)) == 0, "online")
        SetGuildRosterShowOffline(false)
        assert(GetGuildRosterShowOffline() == false)
        "##,
    )
    .unwrap();
}

#[test]
fn a_character_name_gets_one_capital_letter() {
    check(
        r#"
        local services = C_CharacterServices
        assert(services.CapitalizeCharName("aRTHAS") == "Arthas")
        assert(services.CapitalizeCharName("éLUNE-Area 52") == "Élune-Area 52")
        assert(services.CapitalizeCharName("") == "")
        assert(services.HasRequiredBoostForUnrevoke() == false)
        assert(services.ArePaidCharacterTransfersBetweenBnetAccountsEnabled() == false)
        "#,
    );
}

#[test]
fn old_reads_use_the_state_of_the_simulator() {
    check(
        r##"
        A_Admin.SetPartySize(1)
        A_Admin.SetPartyMember(1, "Thrynn", 1, 20)
        local names = {}
        assert(GetHomePartyInfo(names) == names and #names == 1 and names[1] == "Thrynn")
        CreateMacro("Say", 134400, "/say hello")
        assert(GetMacroSpell("Say") == nil and GetMacroSpell(99) == nil)
        A_Admin.SetTrainerGreeting("Ready?")
        assert(GetTrainerGreetingText() == "Ready?" and GetTrainerServiceItemLink(1) == nil)
        assert(HasKey() == false and HasWandEquipped() == false)
        assert(type(IsOutlineModeSupported()) == "boolean")
        assert(select("#", SortBGList()) == 0 and GetQuestCurrencyID("reward", 1) == nil)
        assert(select("#", C_ReportSystem.ReportServerLag()) == 0)
        assert(not IsTutorialFlagged(5))
        ClearTutorials()
        assert(IsTutorialFlagged(5))
        "##,
    );
}

#[test]
fn prepared_faction_rewards_are_read_by_row() {
    let env = WowLuaEnv::new().unwrap();
    let mut sim = env.state().borrow_mut();
    let log = &mut sim.quest_log_entries;
    log.processed_reward_factions = vec![(47, 250), (72, 75)];
    log.daily_quest_ids[0] = 710101;
    log.daily_quest_ids[7] = 710102;
    drop(sim);
    env.exec(
        r##"
        local function row(index) return strjoin(",", GetQuestLogRewardFactionInfo(index)) end
        assert(GetNumQuestLogRewardFactions() == 2)
        assert(row(1) == "47,250" and row("2") == "72,75" and row(0.5) == "47,250")
        assert(row(0) == "0,0" and row(3) == "0,0" and row(11) == "0,0")
        local ok, message = pcall(GetQuestLogRewardFactionInfo)
        assert(not ok and message:find("Usage: GetQuestLogRewardFactionInfo(questIndex)", 1, true))
        assert(select("#", GetDailyQuestsCompleted()) == 1 and GetDailyQuestsCompleted() == 2)
        ProcessQuestLogRewardFactions()
        "##,
    )
    .unwrap();
}

#[test]
fn a_missing_gaming_mouse_is_reported_at_once() {
    check(
        r##"
        local count = 0
        local frame = CreateFrame("Frame")
        frame:RegisterEvent("WOW_MOUSE_NOT_FOUND")
        frame:SetScript("OnEvent", function() count = count + 1 end)
        assert(select("#", DetectWowMouse()) == 0 and count == 1)
        "##,
    );
}

#[test]
fn level_features_are_the_spells_that_the_book_learns_at_the_level() {
    check(
        r##"
        local slot = C_SpellBook.GetSpellBookSkillLineInfo(1).itemIndexOffset + 1
        local spell = C_SpellBook.GetSpellBookItemInfo(slot, Enum.SpellBookSpellBank.Player).spellID
        A_Admin.SetSpellLearnLevel(spell, 77)
        local expected = C_SpellBook.GetCurrentLevelSpells(77)
        assert(#expected > 0 and strjoin(",", GetCurrentLevelFeatures("77")) == strjoin(",", unpack(expected)))
        assert(select("#", GetCurrentLevelFeatures(-1)) == 0)
        local ok, message = pcall(GetCurrentLevelFeatures, {})
        assert(not ok and message:find("Usage: GetCurrentLevelSpells(level)", 1, true))
        "##,
    );
}

#[test]
fn an_unknown_spell_has_no_specialization() {
    check(
        r##"
        assert(select("#", GetSpecsForSpell("No Such Spell")) == 0)
        assert(select("#", GetSpecsForSpell(99999, "spell")) == 0)
        assert(select("#", GetSpecsForSpell(1, "pet")) == 0)
        local ok, message = pcall(GetSpecsForSpell)
        assert(not ok and message:find("GetSpecsForSpell(): Invalid spell slot", 1, true))
        "##,
    );
}

#[cfg(feature = "client-retail")]
#[test]
fn a_spell_names_the_specializations_that_have_it() {
    use wow_ui_sim::spec_display_spells::spells_for_spec;
    const RETRIBUTION: u32 = 70;
    let env = WowLuaEnv::new().unwrap();
    let ids: Vec<String> = spells_for_spec(RETRIBUTION)
        .map(|row| row.spell_id.to_string())
        .collect();
    env.exec(&format!(
        r##"
        local wanted, found = {{}}, 0
        for _, id in ipairs({{ {} }}) do wanted[id] = true end
        local bank = Enum.SpellBookSpellBank.Player
        for slot = 1, 300 do
            local info = C_SpellBook.GetSpellBookItemInfo(slot, bank)
            if info and wanted[info.spellID] then
                found = found + 1
                assert(tContains({{ GetSpecsForSpell(slot, "spell") }}, "Retribution"), info.name)
            end
        end
        assert(found > 0, "the book has a spell of the specialization")
        "##,
        ids.join(",")
    ))
    .unwrap();
}

#[test]
fn looted_money_is_a_chat_line() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r##"
        lines = {}
        local frame = CreateFrame("Frame")
        frame:RegisterEvent("CHAT_MSG_MONEY")
        frame:SetScript("OnEvent", function(_, _, text) lines[#lines + 1] = text end)
        assert(select("#", LootMoneyNotify("10203.9", true)) == 0)
        LootMoneyNotify(5, false)
        local coins = C_CurrencyInfo.GetCoinText(10203)
        assert(lines[1] == YOU_LOOT_MONEY:format(coins), lines[1])
        assert(lines[2] == LOOT_MONEY_SPLIT:format(C_CurrencyInfo.GetCoinText(5)), lines[2])
        LootMoneyNotify(0, true)
        local ok, message = pcall(LootMoneyNotify, "money")
        assert(not ok and message:find("Usage: LootMoneyNotify(money, soleLooter)", 1, true))
        ok, message = pcall(DoMasterLootRoll)
        assert(not ok and message:find("Usage: DoMasterLootRoll(slot)", 1, true))
        assert(select("#", DoMasterLootRoll(1)) == 0)
        assert(select("#", SpellTargetItem()) == 0, "no spell waits for a target")
        "##,
    )
    .unwrap();
    let lines: i32 = env.eval("return #lines").unwrap();
    let zero_lines = i32::from(!cfg!(feature = "client-wowforever"));
    assert_eq!(lines, 2 + zero_lines, "Forever has no line for zero");
}

#[test]
fn an_accepted_quest_plays_its_sound_once() {
    let env = WowLuaEnv::new().unwrap();
    env.exec("A_Admin.SetAutoAcceptQuestSound(618) PlayAutoAcceptQuestSound()")
        .unwrap();
    let last_kit = || env.state().borrow().last_sound_kit_requested;
    assert_eq!(last_kit(), Some(618));
    env.exec("PlaySound(850) PlayAutoAcceptQuestSound()")
        .unwrap();
    assert_eq!(last_kit(), Some(850));
}

#[test]
fn old_queries_of_retail_answer_from_the_same_state() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        CreateNewRaidProfile("Healers")
        SetRaidProfileOption("Healers", "displayPets", true)
        assert(GetRaidProfileOption("Healers", "displayPets") == true)

        GuildControlSetRank(2)
        assert(GuildControlGetRank() == 2)

        PlaceRaidMarker(3)
        assert(IsRaidMarkerActive(3))
        ClearRaidMarker()
        assert(not IsRaidMarkerActive(3))

        assert(UnitInPhase("player") and not UnitInPhase("party4"))
        assert(AreHighResTexturesAvailable())
        assert(NUM_LE_ITEM_QUALITYS == 9 and LE_UNIT_STAT_SPIRIT == 5)
        "#,
    )
    .unwrap();
}
