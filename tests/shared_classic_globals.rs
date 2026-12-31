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
        assert(GetTrainerGreetingText() == "" and GetTrainerServiceItemLink(1) == nil)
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
