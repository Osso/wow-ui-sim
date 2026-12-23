#![cfg(any(feature = "client-retail", feature = "client-wowforever"))]

use std::path::PathBuf;

use wow_ui_sim::loader::discover_blizzard_addons_for_screen;
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::paths::default_blizzard_ui_addons_path;
use wow_ui_sim::screen::ScreenKind;
use wow_ui_sim::startup::fire_startup_events_for_screen;

fn blizzard_ui_dir() -> PathBuf {
    default_blizzard_ui_addons_path().expect("Blizzard UI cache should be available")
}

fn load_calendar_addon(env: &WowLuaEnv) {
    let addon_dir = blizzard_ui_dir().join("Blizzard_Calendar");
    let toc = wow_ui_sim::loader::find_toc_file(&addon_dir)
        .expect("Blizzard_Calendar TOC should resolve");
    wow_ui_sim::loader::load_addon(&env.loader_env(), &toc).expect("Blizzard_Calendar should load");
}

fn load_full_game_ui() -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("Lua environment should initialize");
    env.set_screen_size(1024.0, 768.0);
    env.set_screen_mode(ScreenKind::Game);
    env.state().borrow_mut().addon_base_paths = vec![blizzard_ui_dir()];
    wow_ui_sim::xml::register_intrinsic_templates();
    let ui = blizzard_ui_dir();
    let addons = discover_blizzard_addons_for_screen(&ui, ScreenKind::Game);
    for (name, toc_path) in &addons {
        wow_ui_sim::loader::load_addon(&env.loader_env(), toc_path)
            .unwrap_or_else(|err| panic!("[load {name}] FAILED: {err}"));
    }
    crate::common::load_startup_bootstraps(&env);
    env.apply_post_load_workarounds();
    fire_startup_events_for_screen(&env, ScreenKind::Game);
    env
}

#[test]
fn club_calendar_tooltip_renders_only_in_range_events() {
    let env = load_full_game_ui();
    env.exec(
        r#"
        A_Admin.SetCalendarClubEvents('[{"clubId":"guild-0","title":"In range one","inviteStatus":0,"startTime":{"year":2026,"month":4,"monthDay":15,"weekday":4,"hour":13,"minute":0}},{"clubId":"guild-0","title":"In range two","inviteStatus":0,"startTime":{"year":2026,"month":4,"monthDay":17,"weekday":6,"hour":13,"minute":0}},{"clubId":"guild-0","title":"Outside range","inviteStatus":0,"startTime":{"year":2026,"month":4,"monthDay":20,"weekday":2,"hour":13,"minute":0}}]')
        CommunitiesFrame:Show()
        CommunitiesFrame:SelectClub('guild-0')
        CommunitiesFrame.CommunitiesCalendarButton:OnEnter()
        local lines = {}
        for index = 1, GameTooltip:NumLines() do
            local line = _G['GameTooltipTextLeft' .. index]
            if line and line:GetText() then table.insert(lines, line:GetText()) end
        end
        local text = table.concat(lines, '\n')
        assert(text:find('In range one', 1, true), text)
        assert(text:find('In range two', 1, true), text)
        assert(not text:find('Outside range', 1, true), text)
        "#,
    )
    .expect("CommunitiesCalendar's real tooltip should render supplied in-range events");
}

#[test]
fn calendar_create_event_dropdown_renders_supplied_types() {
    let env = load_full_game_ui();
    load_calendar_addon(&env);
    env.exec(
        r#"
        A_Admin.SetCalendarEventTypes('[{"displayString":"CALENDAR_TYPE_PVP","eventType":2},{"displayString":"CALENDAR_TYPE_MEETING","eventType":3}]')
        CalendarCreateEventFrame:Show()
        local dropdown = CalendarCreateEventFrame.EventTypeDropdown
        dropdown:Show()
        dropdown:GenerateMenu()
        dropdown:OpenMenu()
        local menu = Menu.GetManager():GetOpenMenu()
        assert(menu, 'calendar event type menu should open')
        local labels = {}
        for _, child in ipairs({menu:GetChildren()}) do
            if child.fontString then table.insert(labels, child.fontString:GetText()) end
        end
        local text = table.concat(labels, '\n')
        assert(text:find(CALENDAR_TYPE_PVP, 1, true), text)
        assert(text:find(CALENDAR_TYPE_MEETING, 1, true), text)
        "#,
    )
    .expect("the real create-event dropdown should render supplied type labels");
}

#[test]
fn calendar_event_type_names_follow_supplied_catalog() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(r#"
        A_Admin.SetCalendarEventTypes('[]')
        assert(#C_Calendar.EventGetTypes() == 0)
        A_Admin.SetCalendarEventTypes('[{"displayString":"Meeting","eventType":3},{"displayString":"Raid","eventType":1}]')
        local types = C_Calendar.EventGetTypes()
        assert(#types == 2 and types[1] == "Meeting" and types[2] == "Raid")
        types[1] = "Modified"
        assert(C_Calendar.EventGetTypes()[1] == "Meeting")
        A_Admin.SetCalendarEventTypes('[{"displayString":"Dungeon","eventType":2}]')
        local types = C_Calendar.EventGetTypes()
        assert(#types == 1 and types[1] == "Dungeon")
    "#).unwrap();
}

#[test]
fn calendar_invite_sort_button_reorders_supplied_rows() {
    let env = load_full_game_ui();
    load_calendar_addon(&env);
    env.exec(r#"
        C_Calendar.CreatePlayerEvent()
        A_Admin.SetCalendarEventInvites('[{"inviteId":"1","name":"Zora","guid":"Player-1-00000001"},{"inviteId":"2","name":"Aria","guid":"Player-1-00000002"}]')
        local button = CalendarCreateEventInviteListNameSortButton
        button:Click()
        assert(C_Calendar.EventGetInvite(1).name == 'Aria')
        button:Click()
        assert(C_Calendar.EventGetInvite(1).name == 'Zora')
    "#).unwrap();
}

#[test]
fn calendar_original_context_callbacks_update_selected_attendance() {
    let env = load_full_game_ui();
    load_calendar_addon(&env);
    env.exec(CALENDAR_ATTENDANCE_SCENARIO).unwrap();
}

const CALENDAR_ATTENDANCE_SCENARIO: &str = r#"
        assert(C_AddOns.IsAddOnLoaded('Blizzard_Calendar'))
        local C = C_Calendar
        local S = Enum.CalendarStatus
        A_Admin.SetCalendarDayEventRows(0,15,[[ [
            {"eventId":"701","title":"Raid","calendarType":"PLAYER","inviteType":0,"inviteStatus":0},
            {"eventId":"702","title":"Guild raid","calendarType":"GUILD_EVENT","inviteType":1,"inviteStatus":7}
        ] ]])
        local function status(i) return C.GetDayEvent(0,15,i).inviteStatus end
        C.ContextMenuSelectEvent(0,15,1)
        CalendarDayContextMenu_AcceptInvite(); assert(status(1)==S.Available and status(2)==S.NotSignedup)
        CalendarDayContextMenu_TentativeInvite(); assert(status(1)==S.Tentative)
        CalendarDayContextMenu_DeclineInvite(); assert(status(1)==S.Declined)
        C.ContextMenuSelectEvent(0,15,2)
        CalendarDayContextMenu_SignUp(); assert(status(2)==S.Signedup)
        assert(not C.IsEventOpen()); assert(C.OpenEvent(0,15,1)); assert(C.IsEventOpen())
        C.EventAvailable(); assert(status(1)==S.Available)
        C.EventTentative(); assert(status(1)==S.Tentative)
        C.EventDecline(); assert(status(1)==S.Declined)
        C.CloseEvent(); assert(not C.IsEventOpen())
        assert(C.OpenEvent(0,15,2)); C.EventTentative(); assert(status(2)==S.Tentative)
        C.EventSignUp(); assert(status(2)==S.Signedup)
        C.ContextMenuSelectEvent(0,15,1); CalendarDayContextMenu_RemoveInvite()
        assert(C.GetNumDayEvents(0,15)==1 and status(1)==S.Signedup)
        C.ContextMenuSelectEvent(0,15,1); CalendarDayContextMenu_RemoveInvite()
        assert(C.GetNumDayEvents(0,15)==0)
    "#;

#[test]
fn calendar_invite_directory_filters_and_event_views() {
    let env = load_full_game_ui();
    load_calendar_addon(&env);
    env.exec(CALENDAR_DIRECTORY_SCENARIO).unwrap();
}

const CALENDAR_DIRECTORY_SCENARIO: &str = r#"
        local C=C_Calendar
        assert(not C.CanAddEvent() and not C.CanSendInvite())
        C.CreatePlayerEvent(); assert(C.CanAddEvent() and C.CanSendInvite())
        A_Admin.SetCalendarEventInvites('[{"inviteId":"unknown","guid":"Player-1-Unknown"}]')
        assert(not C.AreNamesReady())
        A_Admin.SetCalendarEventInvites('[]'); assert(C.AreNamesReady())
        A_Admin.SetCalendarInviteDirectory([[ [
            {"invite":{"inviteId":"a","name":"Aria","guid":"Player-1-111","level":80},"clubId":21,"rankOrder":1},
            {"invite":{"inviteId":"b","name":"Bela","guid":"Player-1-222","level":60},"clubId":21,"rankOrder":2},
            {"invite":{"inviteId":"c","name":"Cora","guid":"Player-1-333","level":70},"clubId":22,"rankOrder":1}
        ] ]])
        C.EventInvite('Aria'); assert(C.GetNumInvites()==1)
        C.EventInvite('Aria'); assert(C.GetNumInvites()==1)
        A_Admin.SetGuildClubId('21'); C.MassInviteGuild(55,65,1); assert(C.GetNumInvites()==1)
        C.MassInviteGuild(55,65,2); assert(C.GetNumInvites()==2)
        C.MassInviteCommunity(22,70,80); assert(C.GetNumInvites()==3)
        A_Admin.SetCalendarActionPending(true); assert(not C.CanAddEvent() and not C.CanSendInvite())
        A_Admin.SetCalendarActionPending(false)
        A_Admin.SetCalendarDayEventRows(0,15,[[ [
            {"eventId":"731","title":"First","calendarType":"PLAYER","startTime":{"year":2026,"month":4,"monthDay":15,"hour":15}},
            {"eventId":"732","title":"Second","calendarType":"PLAYER","startTime":{"year":2026,"month":4,"monthDay":15,"hour":19}}
        ] ]])
        A_Admin.SetCalendarEventDetails('731','{"description":"First description","maxSize":20}')
        A_Admin.SetCalendarEventDetails('732','{"description":"Second description","maxSize":40}')
        assert(C.OpenEvent(0,15,1)); local a=C.GetEventInfo(); assert(a.title=='First' and a.description=='First description' and a.maxSize==20 and a.time.hour==15)
        assert(C.OpenEvent(0,15,2)); local b=C.GetEventInfo(); assert(b.title=='Second' and b.description=='Second description' and b.maxSize==40 and b.time.hour==19)
        C.CloseEvent(); assert(C.GetEventInfo()==nil)
        A_Admin.SetCalendarClubEvents([[ [
            {"eventId":"741","title":"Guild first","calendarType":"GUILD_EVENT","clubId":"21","iconTexture":134400},
            {"eventId":"742","title":"Guild second","calendarType":"GUILD_ANNOUNCEMENT","clubId":"21","iconTexture":134401},
            {"eventId":"743","title":"Community","calendarType":"COMMUNITY_EVENT","clubId":"22"}
        ] ]])
        assert(C.GetNumGuildEvents()==2 and C.GetGuildEventInfo(1).title=='Guild first' and C.GetGuildEventInfo(2).title=='Guild second')
        assert(C.GetGuildEventInfo(3)==nil)
        A_Admin.SetCalendarClubEvents('[]'); assert(C.GetNumGuildEvents()==0)
        local f=C.GetDefaultGuildFilter(); assert(f.minLevel==1 and f.maxLevel==GetMaxLevelForLatestExpansion())
        local min,max=C.GetMinDate(), C.GetMaxCreateDate(); assert(min.year<max.year and max.month>=1 and max.month<=12)
        C.OpenCalendar()
    "#;
