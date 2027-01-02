#![cfg(any(feature = "client-retail", feature = "client-wowforever"))]

#[path = "common/prefork_full_ui_preload.rs"]
mod prefork_full_ui_preload;

use wow_ui_sim::lua_api::WowLuaEnv;

use crate::common::event_log;

const GUILD_NEWS_CONSUMER_SCRIPT: &str = r#"
    A_Admin.SetManualClock(10)
    local news = CommunitiesFrame.GuildDetailsFrame.News
    local updates = 0
    news:HookScript('OnEvent', function(_, event)
        if event == 'GUILD_NEWS_UPDATE' then updates = updates + 1 end
    end)

    local function open_guild_info()
        ToggleCommunitiesFrame()
        CommunitiesFrame.GuildInfoTab:Click()
    end

    open_guild_info()
    assert(updates == 2, 'first guild-info open sends the request and sort update')
    ToggleCommunitiesFrame()
    open_guild_info()
    assert(updates == 3, 'second open inside the window only runs GuildNewsSort')
    A_Admin.AdvanceTime(900)
    ToggleCommunitiesFrame()
    open_guild_info()
    assert(updates == 5, 'request after the interval reaches the original news frame')
    return updates
"#;

fn load_communities() -> WowLuaEnv {
    let env = prefork_full_ui_preload::load_full_game_ui()
        .expect("full Blizzard UI should load for Communities consumer tests");
    env.exec("assert(C_AddOns.IsAddOnLoaded('Blizzard_Communities'))")
        .expect("the active profile selected Blizzard_Communities from its TOC");
    env.exec("A_Admin.SetGuildInfo('Throttle Test Guild', 'Member', 2)")
        .expect("guild context should be supplied through the admin API");
    env
}

fn open_guild_info(env: &WowLuaEnv) {
    env.exec("ToggleCommunitiesFrame(); CommunitiesFrame.GuildInfoTab:Click()")
        .expect("the selected Communities guild-info tab should open");
}

fn close_communities(env: &WowLuaEnv) {
    env.exec("ToggleCommunitiesFrame()")
        .expect("the Communities panel should close through its toggle path");
}

fn open_guild_perks(env: &WowLuaEnv) {
    env.exec(
        "A_Admin.SetGuildInfo('Perk Test Guild', 'Member', 2); A_Admin.SetGuildPerks(430, 1, 1064, 2); ToggleCommunitiesFrame(); CommunitiesFrame.GuildInfoTab:Click()",
    )
    .expect("guild perks panel should open through the original guild tab");
    wow_ui_sim::startup::fire_one_on_update_tick(env);
}

fn guild_perk_rows(env: &WowLuaEnv) -> (bool, i32, String, String) {
    env.eval(
        r#"
        local perks = CommunitiesFrame.GuildBenefitsFrame.Perks
        local names = {}
        perks.ScrollBox:ForEachFrame(function(button)
            names[#names + 1] = button.Name:GetText()
        end)
        return perks:IsShown(), #names, names[1] or "", names[2] or ""
        "#,
    )
    .expect("original Communities guild perks rows should be available")
}

fn clear_guild_perks_and_reopen(env: &WowLuaEnv) {
    env.exec(
        "A_Admin.SetGuildPerks(); ToggleCommunitiesFrame(); ToggleCommunitiesFrame(); CommunitiesFrame.GuildInfoTab:Click()",
    )
    .expect("guild perks panel should refresh after the supplied perks are cleared");
}

fn guild_perks_panel_is_visible(env: &WowLuaEnv) -> bool {
    env.eval("return CommunitiesFrame.GuildBenefitsFrame.Perks:IsVisible()")
        .expect("guild perks panel visibility should be observable")
}

#[test]
fn communities_guild_perks_panel_uses_supplied_spell_rows() {
    let env = load_communities();
    open_guild_perks(&env);
    let rows = guild_perk_rows(&env);
    assert!(
        rows.0,
        "perks panel should show when two perks are supplied"
    );
    assert_eq!(rows.1, 2, "two supplied perks should produce two rows");
    assert!(!rows.2.is_empty(), "first perk row should have a name");
    assert_ne!(rows.2, rows.3, "perk rows should have distinct names");
    clear_guild_perks_and_reopen(&env);
    assert!(
        !guild_perks_panel_is_visible(&env),
        "zero perks should hide panel"
    );
}

#[cfg(feature = "client-retail")]
#[test]
fn retail_guild_perks_display_exact_catalog_metadata() {
    let env = load_communities();
    env.exec("A_Admin.SetGuildPerks(83944, 1, 83958, 2); ToggleCommunitiesFrame(); CommunitiesFrame.GuildInfoTab:Click()")
        .expect("open guild perks for two supplied DB2 perk IDs");
    wow_ui_sim::startup::fire_one_on_update_tick(&env);
    env.exec(
        r#"
        local rows = {}
        CommunitiesFrame.GuildBenefitsFrame.Perks.ScrollBox:ForEachFrame(function(button)
            rows[button.Name:GetText() or ''] = button.Icon:GetTexture()
        end)
        assert(rows['Hasty Hearth'] == 413582, 'missing Hasty Hearth name or icon')
        assert(rows['Mobile Banking'] == 413587, 'missing Mobile Banking name or icon')
    "#,
    )
    .expect("original guild perk rows must display distinct names and icons");
}

const GUILD_PERK_HOVER: &str = r#"
    A_Admin.SetManualClock(100)
    local popup = StaticPopup_FindVisible('RPE_TURNSTRAFE_CHANGED')
    if popup then popup:GetButton2():Click() end
    ToggleCommunitiesFrame(); CommunitiesFrame.GuildBenefitsTab:Click()
    for i=1,3 do A_Admin.AdvanceTime(.3) end
    local rows = {}
    CommunitiesFrame.GuildBenefitsFrame.Perks.ScrollBox:ForEachFrame(function(button)
        rows[button.spellID] = button
    end)
    for _, entry in ipairs(expected) do
        local id, name = entry[1], entry[2]
        local row = assert(rows[id], 'missing perk row '..id)
        assert(row:IsVisible() and row.Name:GetText() == name, 'wrong visible perk row '..id)
        GameTooltip:Hide(); A_Admin.SetMouseOverFrame(row)
        row:GetScript('OnEnter')(row, true); A_Admin.AdvanceTime(.3)
        assert(GameTooltip:IsVisible(), 'missing perk tooltip '..name)
        assert(GameTooltip:GetLeftLine(1):GetText() == name, 'wrong perk tooltip '..name)
        assert(GameTooltip:GetPrimaryTooltipData().id == id)
        assert(C_Spell.GetSpellLink(id):find('|Hspell:'..id..'|h['..name..']|h', 1, true))
        assert(C_TooltipInfo.GetSpellByID(id).lines[1].leftText == name)
        row:GetScript('OnLeave')(row)
        assert(not GameTooltip:IsShown())
    end
    assert(C_Spell.GetSpellLink(0) == nil)
    local unknown = C_TooltipInfo.GetSpellByID(0)
    assert(not unknown or #unknown.lines == 0)
"#;

#[test]
fn communities_guild_perk_hover_displays_catalog_spell_identity() {
    let env = load_communities();
    #[cfg(feature = "client-retail")]
    let input = "A_Admin.SetGuildPerks(83944,1,78633,2,19750,3); local expected={{83944,'Hasty Hearth'},{78633,'Mount Up'},{19750,'Flash of Light'}}";
    #[cfg(feature = "client-wowforever")]
    let input = "A_Admin.SetGuildPerks(430,1,1064,2,19750,3); local expected={{430,'Drink'},{1064,'Chain Heal'},{19750,'Flash of Light'}}";
    env.exec(&format!("{input}\n{GUILD_PERK_HOVER}"))
        .expect("original perk hover must show the correct spell identity");
}

#[cfg(feature = "client-retail")]
fn assert_stream_marker(env: &WowLuaEnv, stream: u64) {
    assert_eq!(
        env.state()
            .borrow()
            .clubs
            .auto_advance_stream
            .as_ref()
            .map(|(_, id)| *id),
        Some(stream)
    );
}

#[cfg(feature = "client-retail")]
#[test]
fn retail_communities_closes_and_releases_stream_focus() {
    let env = load_communities();
    for stream in [1, 2] {
        open_guild_info(&env);
        env.exec(&format!(
            "C_Club.SetAutoAdvanceStreamViewMarker('guild-0', {stream})"
        ))
        .expect("supply the selected guild stream marker");
        assert_stream_marker(&env, stream);
        env.exec("assert(CommunitiesFrame:IsEventRegistered('CLUB_STREAMS_LOADED'))")
            .expect("original OnShow registers stream events");
        let before = env.state().borrow().lua_error_records.len();
        close_communities(&env);
        let state = env.state().borrow();
        let errors = &state.lua_error_records[before..];
        assert!(
            errors.is_empty(),
            "Communities close errors for stream {stream}: {errors:?}"
        );
        assert_eq!(state.clubs.auto_advance_stream, None);
        drop(state);
        env.exec("assert(not CommunitiesFrame:IsShown()); assert(not CommunitiesFrame:IsEventRegistered('CLUB_STREAMS_LOADED'))")
            .expect("OnHide must complete the original event teardown");
    }
}

#[cfg(feature = "client-retail")]
fn create_presence_community(env: &WowLuaEnv) -> String {
    env.eval(
        r#"
        C_Club.CreateClub('Presence Test Club', 'Presence', '', 1, 0)
        for _, club in ipairs(C_Club.GetSubscribedClubs()) do
            if club.name == 'Presence Test Club' then return club.clubId end
        end
    "#,
    )
    .expect("create another real modeled club")
}

#[cfg(feature = "client-retail")]
#[test]
fn retail_communities_close_clears_latest_presence_subscription() {
    let env = load_communities();
    let community = create_presence_community(&env);
    for (old, active) in [
        ("guild-0", community.as_str()),
        (community.as_str(), "guild-0"),
    ] {
        open_guild_info(&env);
        env.exec(&format!("C_Club.SetClubPresenceSubscription('{old}'); C_Club.SetClubPresenceSubscription('{active}'); C_Club.Flush()"))
            .expect("switch the only subscription and flush");
        {
            let state = env.state().borrow();
            assert_eq!(state.clubs.presence_subscription.as_deref(), Some(active));
            assert_eq!(
                state.clubs.flushed_presence_subscription.as_deref(),
                Some(active)
            );
        }
        close_communities(&env);
        let state = env.state().borrow();
        assert_eq!(state.clubs.presence_subscription, None);
        assert_eq!(state.clubs.flushed_presence_subscription, None);
    }
}

#[cfg(feature = "client-retail")]
fn supply_roster_member(env: &WowLuaEnv, name: &str, level: i32, class: i32, zone: &str) {
    use wow_ui_sim::c_api::{c_club, club_model::Member};
    let mut member = Member::new(&format!("snapshot:{name}"), name, 4, false);
    member.level = Some(level);
    member.class_id = Some(class);
    member.zone = Some(zone.to_owned());
    member.note = format!("Note for {name}");
    member.guild_rank = Some(2);
    c_club::receive_member(env, "guild-0", member).unwrap();
}

#[cfg(feature = "client-retail")]
const ROSTER_DISPLAY: &str = r#"
    assert(CommunitiesFrame:IsShown() and CommunitiesFrame.MemberList:IsVisible())
    local rows = {}
    CommunitiesFrame.MemberList.ScrollBox:ForEachFrame(function(row)
        local name = row.NameFrame.Name:GetText()
        rows[name] = row
    end)
    for _, expected in ipairs({{'ColumnAlpha', 42, 'Stormwind'}, {'ColumnBeta', 67, 'Dalaran'}}) do
        local row = assert(rows[expected[1]], 'missing member '..expected[1])
        assert(row.Level:IsShown() and tonumber(row.Level:GetText()) == expected[2],
            'wrong level for '..expected[1])
        assert(row.Class:IsShown(), 'missing class icon for '..expected[1])
        assert(row.NameFrame:GetLeft() > row.Class:GetRight(), 'name overlaps the level/class columns')
        assert(row.Zone:GetText() == expected[3], 'wrong zone for '..expected[1])
        assert(row.Note:GetText() == 'Note for '..expected[1], 'wrong member note')
        assert((row.Rank:GetText() or '') ~= '', 'missing rank for '..expected[1])
    end
"#;

#[cfg(feature = "client-retail")]
#[test]
fn retail_guild_roster_uses_member_snapshot_columns() {
    let env = load_communities();
    supply_roster_member(&env, "ColumnAlpha", 42, 1, "Stormwind");
    supply_roster_member(&env, "ColumnBeta", 67, 8, "Dalaran");
    env.exec("ToggleCommunitiesFrame(); CommunitiesFrame.RosterTab:Click()")
        .expect("open the Communities roster tab");
    wow_ui_sim::startup::fire_one_on_update_tick(&env);
    env.exec(ROSTER_DISPLAY)
        .expect("original guild roster columns");
}

#[test]
fn communities_guild_info_open_throttles_roster_request() {
    let env = load_communities();
    env.exec("A_Admin.SetManualClock(10)").unwrap();
    env.process_timers().unwrap();
    event_log::install(&env);
    open_guild_info(&env);
    close_communities(&env);
    open_guild_info(&env);
    env.exec("A_Admin.AdvanceTime(10)").unwrap();
    close_communities(&env);
    open_guild_info(&env);
    assert_eq!(event_log::count_after_pass(&env, "GUILD_ROSTER_UPDATE"), 2);
}

#[test]
fn communities_guild_news_open_drops_throttled_request() {
    let env = load_communities();
    let updates: i32 = env.eval(GUILD_NEWS_CONSUMER_SCRIPT).unwrap();
    assert_eq!(updates, 5);
}

#[cfg(feature = "client-wowforever")]
fn open_supplied_guild_details() -> WowLuaEnv {
    let env = load_communities();
    crate::common::supply_connected_battle_net(&env);
    env.exec("A_Admin.SetGuildInfo('Audit Guild', 'Guild Master', 2)")
        .unwrap();
    env.set_screen_size(1600.0, 1200.0);
    env.exec(r#"
        A_Admin.SetManualClock(100)
        local popup = StaticPopup_FindVisible('RPE_TURNSTRAFE_CHANGED')
        if popup then popup:GetButton2():Click() end
        A_Admin.SetGuildMOTD('Old message')
        A_Admin.SetGuildInfoText('Old details')
        A_Admin.SetGuildChallenges({{challengeType=1,current=1,max=7,gold=10,maxGold=50}})
        ToggleGuildFrame()
        A_Admin.AdvanceTime(0.6)
        CommunitiesFrame.GuildInfoTab:Click()
        A_Admin.AdvanceTime(0.6)
        local d = CommunitiesFrame.GuildDetailsFrame
        assert(d.Info:IsVisible() and d.News:IsVisible())
        assert(debug.getinfo(d.Info:GetScript('OnEvent'), 'S').source:find('GuildInfo.lua', 1, true))
        assert(debug.getinfo(d.News:GetScript('OnEvent'), 'S').source:find('GuildNews.lua', 1, true))
    "#).unwrap();
    env
}

#[cfg(feature = "client-wowforever")]
fn assert_motd_notification(value: &str) {
    open_supplied_guild_details().exec(&format!(r#"
        local d = CommunitiesFrame.GuildDetailsFrame
        assert(d.Info:IsEventRegistered('GUILD_MOTD') and d.News:IsEventRegistered('GUILD_MOTD'))
        local motd = d.Info.MOTDScrollFrame.MOTD
        -- The MOTD is a SimpleHTML, which has no GetText in the wowless Forever list.
        local function motd_text() return motd:GetTextData()[1].text end
        local function news_has(expected)
            local found = false
            d.News.ScrollBox:ForEachFrame(function(row)
                if row:IsVisible() and row.text:GetText() == 'MotD: '..expected then found = true end
            end)
            return found
        end
        assert(motd:IsVisible() and motd_text() == 'Old message' and news_has('Old message'))
        A_Admin.SetGuildMOTD('{value}')
        A_Admin.AdvanceTime(0.6)
        assert(C_GuildInfo.GetMOTD() == '{value}')
        assert(motd_text() == '{value}', 'MOTD text must refresh')
        assert(news_has('{value}'), 'visible news row must refresh')
    "#)).unwrap();
}

#[cfg(feature = "client-wowforever")]
fn assert_details_notification(value: &str) {
    open_supplied_guild_details()
        .exec(&format!(
            r#"
        local info = CommunitiesFrame.GuildDetailsFrame.Info
        assert(info:IsEventRegistered('GUILD_ROSTER_UPDATE'))
        local details = info.DetailsFrame:GetScrollChild().Details
        assert(details:IsVisible() and details:GetText() == 'Old details')
        A_Admin.SetGuildInfoText('{value}')
        A_Admin.AdvanceTime(0.6)
        assert(C_GuildInfo.GetInfoText() == '{value}')
        assert(details:GetText() == '{value}', 'guild details text must refresh')
    "#
        ))
        .unwrap();
}

#[cfg(feature = "client-wowforever")]
fn assert_challenge_notification(count: i32, gold: i32) {
    open_supplied_guild_details().exec(&format!(r#"
        local info = CommunitiesFrame.GuildDetailsFrame.Info
        assert(info:IsEventRegistered('GUILD_CHALLENGE_UPDATED'))
        local row
        for _, candidate in ipairs(info.Challenges) do
            if candidate.orderIndex == 1 then row = candidate end
        end
        assert(row and row:IsVisible() and row.count:GetText() == '1 / 7')
        A_Admin.SetGuildChallenges({{{{challengeType=1,current={count},max=7,gold=20,maxGold={gold}}}}})
        A_Admin.AdvanceTime(0.6)
        local _, current, max = GetGuildChallengeInfo(1)
        assert(current == {count} and max == 7)
        assert(row.count:GetText() == '{count} / 7', 'visible dungeon challenge count must refresh')
        A_Admin.SetMouseOverFrame(row)
        row:GetScript('OnEnter')(row)
        assert(GameTooltip:IsVisible() and GameTooltip:GetLeftLine(1):GetText() == 'Guild Dungeon Challenge')
    "#)).unwrap();
}

#[cfg(feature = "client-wowforever")]
#[test]
fn forever_motd_notification_two() {
    assert_motd_notification("New message 2");
}
#[cfg(feature = "client-wowforever")]
#[test]
fn forever_motd_notification_four() {
    assert_motd_notification("New message 4");
}
#[cfg(feature = "client-wowforever")]
#[test]
fn forever_details_notification_two() {
    assert_details_notification("New details 2");
}
#[cfg(feature = "client-wowforever")]
#[test]
fn forever_details_notification_four() {
    assert_details_notification("New details 4");
}
#[cfg(feature = "client-wowforever")]
#[test]
fn forever_challenge_notification_two() {
    assert_challenge_notification(2, 200);
}
#[cfg(feature = "client-wowforever")]
#[test]
fn forever_challenge_notification_four() {
    assert_challenge_notification(4, 400);
}

#[cfg(feature = "client-wowforever")]
#[test]
fn forever_sparse_guild_challenge_ordinals_display_correct_row() {
    let env = load_communities();
    env.set_screen_size(1600.0, 1200.0);
    env.exec(include_str!("fixtures/forever-challenge-ordinal-proof.lua"))
        .unwrap();
}

#[cfg(feature = "client-wowforever")]
#[test]
fn forever_guild_challenge_getters_scan_positive_maximum_slots() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(include_str!(
        "fixtures/forever-challenge-ordinal-getters.lua"
    ))
    .unwrap();
}
