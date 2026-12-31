#![cfg(feature = "client-retail")]

use wow_ui_sim::lua_api::WowLuaEnv;

fn load(env: &WowLuaEnv, addon: &str) {
    env.exec(&format!(
        "local ok, why = C_AddOns.LoadAddOn('{addon}'); assert(ok, why)"
    ))
    .unwrap();
}

fn saved_encounter(
    name: &str,
    texture: i32,
    defeated: bool,
) -> wow_ui_sim::lua_api::state::SavedInstanceEncounter {
    wow_ui_sim::lua_api::state::SavedInstanceEncounter {
        boss_name: name.into(),
        texture,
        defeated,
    }
}

fn saved_row(
    name: &str,
    instance_id: i32,
    reset_offset: i32,
    difficulty: i32,
    locked: bool,
    extended: bool,
    map_type: u8,
    link: &str,
    encounters: Vec<wow_ui_sim::lua_api::state::SavedInstanceEncounter>,
) -> wow_ui_sim::lua_api::state::SavedInstanceRow {
    wow_ui_sim::lua_api::state::SavedInstanceRow {
        name: name.into(),
        instance_id,
        reset_offset,
        difficulty,
        locked,
        extended,
        map_type,
        link: link.into(),
        encounters,
        ..Default::default()
    }
}

fn supply_saved_instances(env: &WowLuaEnv) {
    let first = saved_row(
        "Vault Alpha",
        601,
        259200,
        16,
        true,
        false,
        2,
        "savedlink-alpha",
        vec![
            saved_encounter("Boss One", 111, true),
            saved_encounter("Boss Two", 222, false),
        ],
    );
    let second = saved_row(
        "Vault Beta",
        602,
        86400,
        23,
        false,
        true,
        1,
        "savedlink-beta",
        vec![saved_encounter("Boss Three", 333, true)],
    );
    env.state().borrow_mut().world.saved_instances = vec![first, second];
}

const SAVED_ROWS: &str = r#"
    assert(GetNumSavedInstances() == 2, 'supplied saved instance count')
    for _, row in ipairs({
        {1, 'Vault Alpha', 601, 259200, 16, true, false, true, 'savedlink-alpha'},
        {2, 'Vault Beta', 602, 86400, 23, false, true, false, 'savedlink-beta'},
    }) do
        local name, id, reset, difficulty, locked, extended, _, isRaid, _, diffLabel =
            GetSavedInstanceInfo(row[1])
        assert(name == row[2], 'saved row name')
        assert(id == row[3], 'saved row id '..tostring(id))
        assert(reset == row[4], 'saved row reset '..tostring(reset))
        assert(difficulty == row[5] and locked == row[6] and extended == row[7], 'saved row flags')
        assert(type(isRaid) == 'boolean' and isRaid == row[8], 'saved row map flag '..tostring(isRaid))
        if row[1] == 1 then
            assert(diffLabel == 'Mythic', 'difficulty label '..tostring(diffLabel))
        end
        assert(GetSavedInstanceChatLink(row[1]) == row[9], 'chat link follows the row')
    end
    local boss1, _, killed1 = GetSavedInstanceEncounterInfo(1, 1)
    local boss2, _, killed2 = GetSavedInstanceEncounterInfo(1, 2)
    local boss3, _, killed3 = GetSavedInstanceEncounterInfo(2, 1)
    assert(boss1 == 'Boss One' and killed1 == true, 'first encounter')
    assert(boss2 == 'Boss Two' and killed2 == false, 'second encounter')
    assert(boss3 == 'Boss Three' and killed3 == true, 'second instance encounter')
"#;

#[cfg(feature = "client-retail")]
prefork_full_ui_case! {
fn saved_instance_queries_project_supplied_rows(env: &WowLuaEnv) {
    supply_saved_instances(env);
    env.exec(SAVED_ROWS).unwrap();
}
}

const RAID_CLICK: &str = r#"
    local clicks = 0
    local original = ChatFrameUtil.InsertLink
    ChatFrameUtil.InsertLink = function(link) clicks = clicks + 1; assert(link == 'savedlink-alpha') end
    local button = {}
    button.instanceID = 601
    button.GetElementData = function() return {index = 1, isInstance = true} end
    A_Admin.SetShiftKeyDown(true)
    SocialUIRaidInfoContentFrameMixin.OnClick(button)
    A_Admin.SetShiftKeyDown(false)
    ChatFrameUtil.InsertLink = original
    assert(clicks == 1, 'modified-click inserts the saved instance link')
"#;

#[cfg(feature = "client-retail")]
prefork_full_ui_case! {
fn raid_info_click_inserts_the_saved_instance_chat_link(env: &WowLuaEnv) {
    load(env, "Blizzard_RaidFrame");
    supply_saved_instances(env);
    env.exec(RAID_CLICK).unwrap();
}
}

fn guild_member(
    name: &str,
    guid: &str,
    rank_index: i32,
    online: bool,
) -> wow_ui_sim::lua_api::state::GuildMember {
    wow_ui_sim::lua_api::state::GuildMember {
        name: name.into(),
        guid: Some(guid.into()),
        rank_index,
        online,
        offline_hours: 0,
    }
}

fn supply_guild_ranks(env: &WowLuaEnv) {
    let mut sim = env.state().borrow_mut();
    sim.world.guild_name = Some("Heroes of Azeroth".into());
    sim.world.guild_members = vec![
        guild_member("Leader", "Player-1-00000001", 1, true),
        guild_member("Officer", "Player-1-00000002", 2, true),
        guild_member("Member", "Player-1-00000003", 4, false),
    ];
    sim.world.guild_ranks = (1..=5)
        .map(|rank| wow_ui_sim::lua_api::state::GuildRank {
            name: format!("Rank{rank}"),
            flags: vec![],
        })
        .collect();
}

const RANK_ASSIGN: &str = r#"
    for _, row in ipairs({
        {'Player-1-00000003', 3, true},
        {'Player-1-00000003', 1, false},
        {'Player-1-00000003', 6, false},
        {'Player-1-00000002', 3, true},
        {'Player-1-99999999', 3, false},
    }) do
        local allowed = C_GuildInfo.IsGuildRankAssignmentAllowed(row[1], row[2])
        assert(allowed == row[3], 'rank assignment for '..row[1]..' to '..row[2])
    end
"#;

#[cfg(feature = "client-retail")]
prefork_full_ui_case! {
fn guild_rank_assignment_reads_actor_and_target_ranks(env: &WowLuaEnv) {
    supply_guild_ranks(env);
    env.exec(RANK_ASSIGN).unwrap();
}
}

fn supply_party_guild_mix(env: &WowLuaEnv) {
    let mut sim = env.state().borrow_mut();
    sim.world.guild_name = Some("Heroes of Azeroth".into());
    sim.world.guild_members = ["Leader", "Member"]
        .iter()
        .map(|name| wow_ui_sim::lua_api::state::GuildMember {
            name: (*name).to_string(),
            guid: None,
            rank_index: 2,
            online: true,
            offline_hours: 0,
        })
        .collect();
    let mut members = sim.party_members.clone();
    members.truncate(3);
    for (member, name) in members.iter_mut().zip(["Leader", "Member", "Stranger"]) {
        member.name = name.to_string();
    }
    sim.party_members = members;
    sim.party_group_active = true;
    sim.world.in_instance = true;
    sim.world.instance_max_players = 5;
}

const GUILD_PARTY: &str = r#"
    assert(IsInGuildGroup() == true, 'guild member in a party is in a guild group')
    local inParty, present, required, xp = InGuildParty()
    assert(inParty == true and present == 3, 'the player and two guild members')
    assert(required == 3, 'a dungeon group needs three guild members')
    assert(xp == 1, 'fixture has no guild XP bonus')
"#;

#[cfg(feature = "client-retail")]
prefork_full_ui_case! {
fn guild_party_queries_count_guild_members_in_party(env: &WowLuaEnv) {
    supply_party_guild_mix(env);
    env.exec(GUILD_PARTY).unwrap();
}
}

const NO_GUILD_GROUP: &str = r#"
    assert(IsInGuildGroup() == false, 'no guild means no guild group')
    local inParty, present = InGuildParty()
    assert(inParty == false and present == 0, 'no guild members present')
"#;

#[cfg(feature = "client-retail")]
prefork_full_ui_case! {
fn guild_party_queries_report_no_guild(env: &WowLuaEnv) {
    {
        let mut sim = env.state().borrow_mut();
        sim.world.guild_name = None;
        sim.party_members.clear();
        sim.party_group_active = false;
    }
    env.exec(NO_GUILD_GROUP).unwrap();
}
}

fn news_row(
    sticky: bool,
    who: &str,
    what: &str,
    members_present: i32,
) -> wow_ui_sim::lua_api::state::GuildNewsRow {
    wow_ui_sim::lua_api::state::GuildNewsRow {
        sticky,
        header: false,
        news_type: 1,
        who_text: Some(who.into()),
        what_text: Some(what.into()),
        news_data_id: 0,
        data: vec![],
        weekday: 1,
        day: 2,
        month: 3,
        year: 124,
        members_present,
    }
}

fn supply_guild_news(env: &WowLuaEnv) {
    let first = news_row(false, "Member", "joined", 2);
    let second = news_row(true, "Officer", "promoted Member", 3);
    env.state().borrow_mut().world.guild_news = vec![first, second];
}

const NEWS_STICKY: &str = r#"
    local first = C_GuildInfo.GetGuildNewsInfo(1)
    local second = C_GuildInfo.GetGuildNewsInfo(2)
    assert(first and first.isSticky == false and second and second.isSticky == true,
        'supplied sticky flags first='..tostring(first and first.isSticky)..' second='..tostring(second and second.isSticky))
    GuildNewsSetSticky(1, 1)
    GuildNewsSetSticky(2, 0)
    assert(C_GuildInfo.GetGuildNewsInfo(1).isSticky == true, 'first row made sticky')
    assert(C_GuildInfo.GetGuildNewsInfo(2).isSticky == false, 'second row unstickied')
"#;

#[cfg(feature = "client-retail")]
prefork_full_ui_case! {
fn guild_news_sticky_toggles_supplied_rows(env: &WowLuaEnv) {
    supply_guild_news(env);
    env.exec(NEWS_STICKY).unwrap();
}
}

const TRADE_CANCEL: &str = r#"
    SecureTransferDialog.Button1:Enable()
    SecureTransferDialog.Button1:GetScript('OnClick')(SecureTransferDialog.Button1, 'LeftButton', false)
    assert(not SecureTransferDialog:IsShown(), 'accept hides the dialog')
"#;

#[cfg(feature = "client-retail")]
prefork_full_ui_case! {
fn secure_trade_dialog_reads_partner_and_warning(env: &WowLuaEnv) {
    load(env, "Blizzard_SecureTransferUI");
    for (partner, warn, expect) in [("Partner-Alpha", true, true), ("Partner-Beta", false, false)] {
        env.exec(&format!("InitiateTrade('{partner}'); A_Admin.SetSecureTransferTradeOfferWarning({warn})")).unwrap();
        env.fire_event("SECURE_TRANSFER_CONFIRM_TRADE_ACCEPT").unwrap();
        assert!(env.eval::<bool>("return SecureTransferDialog:IsShown()").unwrap());
        let shown: bool = env.eval("return (SecureTransferDialog.WarningText:GetText() or '') ~= ''").unwrap();
        assert_eq!(shown, expect, "warning flag {warn}");
        if expect {
            let text: String = env.eval("return SecureTransferDialog.WarningText:GetText() or ''").unwrap();
            assert!(text.contains(partner), "warning names partner: {text}");
        }
        env.exec(TRADE_CANCEL).unwrap();
    }
}
}

const MAIL_CHECK: &str = r#"
    assert((SecureTransferDialog.Text:GetText() or ''):find(Recipient, 1, true), 'mail dialog names recipient')
    assert((SecureTransferDialog.MoneyLabel:GetText() or '') ~= '', 'mail dialog shows money')
    assert(SecureTransferDialog:IsShown(), 'money mail shows the dialog')
    SecureTransferDialog.Button1:Enable()
    SecureTransferDialog.Button1:GetScript('OnClick')(SecureTransferDialog.Button1, 'LeftButton', false)
    assert(not SecureTransferDialog:IsShown(), 'accept sends and hides the dialog')
"#;

#[cfg(feature = "client-retail")]
prefork_full_ui_case! {
fn secure_mail_dialog_reads_recipient_and_money(env: &WowLuaEnv) {
    load(env, "Blizzard_SecureTransferUI");
    for (recipient, money) in [("Alt-Alpha", 12345), ("Alt-Beta", 67890)] {
        env.exec(&format!("SendMailNameEditBox:SetText('{recipient}'); A_Admin.SetMoney({money}); SetSendMailMoney({money})")).unwrap();
        env.fire_event("SECURE_TRANSFER_CONFIRM_SEND_MAIL").unwrap();
        let script = MAIL_CHECK.replace("Recipient", &format!("'{recipient}'"));
        env.exec(&script).unwrap();
    }
}
}
