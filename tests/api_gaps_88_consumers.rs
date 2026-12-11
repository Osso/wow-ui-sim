#![cfg(feature = "client-retail")]

use wow_ui_sim::lua_api::WowLuaEnv;

fn load(env: &WowLuaEnv, addon: &str) {
    env.exec(&format!("local ok, why = C_AddOns.LoadAddOn('{addon}'); assert(ok, why)")).unwrap();
}

fn supply_saved_instances(env: &WowLuaEnv) {
    use wow_ui_sim::lua_api::state::SavedInstanceEncounter;
    use wow_ui_sim::lua_api::state::SavedInstanceRow;
    let mut sim = env.state().borrow_mut();
    sim.world.saved_instances = vec![
        SavedInstanceRow {
            name: "Vault Alpha".into(),
            instance_id: 601,
            reset_offset: 259200,
            difficulty: 16,
            locked: true,
            extended: false,
            instance_id2: 2599,
            link: "savedlink-alpha".into(),
            encounters: vec![
                SavedInstanceEncounter {
                    boss_name: "Boss One".into(),
                    texture: 111,
                    defeated: true,
                },
                SavedInstanceEncounter {
                    boss_name: "Boss Two".into(),
                    texture: 222,
                    defeated: false,
                },
            ],
        },
        SavedInstanceRow {
            name: "Vault Beta".into(),
            instance_id: 602,
            reset_offset: 86400,
            difficulty: 23,
            locked: false,
            extended: true,
            instance_id2: 2600,
            link: "savedlink-beta".into(),
            encounters: vec![SavedInstanceEncounter {
                boss_name: "Boss Three".into(),
                texture: 333,
                defeated: true,
            }],
        },
    ];
}

const SAVED_ROWS: &str = r#"
    assert(GetNumSavedInstances() == 2, 'supplied saved instance count')
    for _, row in ipairs({
        {1, 'Vault Alpha', 601, 16, true, false, 'savedlink-alpha'},
        {2, 'Vault Beta', 602, 23, false, true, 'savedlink-beta'},
    }) do
        local name, _, reset, difficulty, locked, extended, _, link = GetSavedInstanceInfo(row[1])
        assert(name == row[2], 'saved row name')
        assert(reset == 259200 or row[1] == 2, 'saved row reset')
        assert(difficulty == row[4] and locked == row[5] and extended == row[6], 'saved row flags')
        assert(link == row[7], 'saved row link')
        assert(GetSavedInstanceChatLink(row[1]) == row[7], 'chat link follows the row')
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

fn supply_guild_ranks(env: &WowLuaEnv) {
    use wow_ui_sim::lua_api::state::GuildMember;
    let mut sim = env.state().borrow_mut();
    sim.world.guild_name = Some("Heroes of Azeroth".into());
    sim.world.guild_members = vec![
        GuildMember {
            name: "Leader".into(),
            guid: Some("Player-1-00000001".into()),
            rank_index: 1,
            online: true,
        },
        GuildMember {
            name: "Officer".into(),
            guid: Some("Player-1-00000002".into()),
            rank_index: 2,
            online: true,
        },
        GuildMember {
            name: "Member".into(),
            guid: Some("Player-1-00000003".into()),
            rank_index: 4,
            online: false,
        },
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
        })
        .collect();
    let mut members = sim.party_members.clone();
    members.truncate(3);
    for (member, name) in members.iter_mut().zip(["Leader", "Member", "Stranger"]) {
        member.name = name.to_string();
    }
    sim.party_members = members;
    sim.party_group_active = true;
}

const GUILD_PARTY: &str = r#"
    assert(IsInGuildGroup() == true, 'guild member in a party is in a guild group')
    local inParty, present, required, xp = InGuildParty()
    assert(inParty == true and present == 2, 'two guild members present')
    assert(required == 4, 'five-player party requires four guild members')
    assert(xp == 1, 'full guild group earns no bonus multiplier')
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

fn supply_guild_news(env: &WowLuaEnv) {
    use wow_ui_sim::lua_api::state::GuildNewsRow;
    let mut sim = env.state().borrow_mut();
    sim.world.guild_news = vec![
        GuildNewsRow {
            sticky: false,
            header: false,
            news_type: 1,
            who_text: Some("Member".into()),
            what_text: Some("joined".into()),
            news_data_id: 0,
            data: vec![],
            weekday: 1,
            day: 2,
            month: 3,
            year: 124,
            members_present: 2,
        },
        GuildNewsRow {
            sticky: true,
            header: false,
            news_type: 2,
            who_text: Some("Officer".into()),
            what_text: Some("promoted Member".into()),
            news_data_id: 0,
            data: vec![],
            weekday: 2,
            day: 3,
            month: 3,
            year: 124,
            members_present: 3,
        },
    ];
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
    SecureTransferDialog.Button1:Click()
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
    SecureTransferDialog.Button1:Click()
    assert(not SecureTransferDialog:IsShown(), 'accept sends and hides the dialog')
"#;

#[cfg(feature = "client-retail")]
prefork_full_ui_case! {
fn secure_mail_dialog_reads_recipient_and_money(env: &WowLuaEnv) {
    load(env, "Blizzard_SecureTransferUI");
    for (recipient, money) in [("Alt-Alpha", 12345), ("Alt-Beta", 67890)] {
        env.exec(&format!("SendMailNameEditBox:SetText('{recipient}'); SetSendMailMoney({money})")).unwrap();
        env.fire_event("SECURE_TRANSFER_CONFIRM_SEND_MAIL").unwrap();
        let script = MAIL_CHECK.replace("Recipient", &format!("'{recipient}'"));
        env.exec(&script).unwrap();
    }
}
}
