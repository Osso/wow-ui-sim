#![cfg(any(feature = "client-retail", feature = "client-wowforever"))]

use std::path::PathBuf;
use wow_ui_sim::loader::discover_blizzard_addons_for_screen;
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::screen::ScreenKind;

fn load_game_ui() -> WowLuaEnv {
    let root = wow_ui_sim::paths::default_blizzard_ui_addons_path()
        .expect("Blizzard UI cache should be available");
    let addons = discover_blizzard_addons_for_screen(&root, ScreenKind::Game);
    assert_selected(&addons, "Blizzard_QueueStatusFrame");
    assert_selected(&addons, "Blizzard_UnitFrame");

    let env = WowLuaEnv::new().expect("Failed to create Lua environment");
    env.set_screen_size(1024.0, 768.0);
    crate::common::load_game_startup_inventory(&env);
    env.apply_post_load_workarounds();
    wow_ui_sim::startup::fire_startup_events_for_screen(&env, ScreenKind::Game);
    env
}

fn assert_selected(addons: &[(String, PathBuf)], addon: &str) {
    assert!(
        addons.iter().any(|(name, _)| name == addon),
        "{addon} must be selected for the Game screen"
    );
}

#[test]
fn battlefield_queue_consumer_reads_each_supplied_queue_index() {
    let env = load_game_ui();
    env.exec(
        r#"
        assert(GetMaxBattlefieldID() == 0, "no queue slot was given out")
        A_Admin.SetBattlefieldQueue(1, true)
        QueueStatusFrame:Update()
        assert(GetMaxBattlefieldID() == 1, "the maximum must follow the first slot")
        assert(QueueStatusButton:IsShown(), "queue index 1 must appear")
        assert(GetBattlefieldStatus(2) == "none", "unsupplied queue index 2 must be empty")
        assert(GetBattlefieldStatus(3) == "none", "unsupplied queue index 3 must be empty")

        A_Admin.SetBattlefieldQueue(2, true)
        QueueStatusFrame:Update()
        assert(GetMaxBattlefieldID() == 2, "the maximum must rise to the highest slot")
        assert(GetBattlefieldStatus(1) == "none", "unsupplied queue index 1 must be empty")
        assert(GetBattlefieldStatus(3) == "none", "unsupplied queue index 3 must remain empty")
        assert(QueueStatusButton:IsShown(), "queue index 2 must appear")

        A_Admin.SetMaxBattlefieldID(3)
        assert(GetMaxBattlefieldID() == 3, "the host can supply the maximum")
        "#,
    )
    .expect("original QueueStatusFrame consumer must read the supplied queue state");
}

#[test]
fn arena_party_visibility_consumer_reads_arena_state() {
    let env = load_game_ui();
    env.exec(
        r#"
        A_Admin.SetBattlefieldArena(false, false)
        local arenaActive, hasArenaRecord = IsActiveBattlefieldArena()
        assert(not arenaActive and not hasArenaRecord,
            "inactive arena must return both false values")
        assert(not ShouldShowArenaParty(), "party frames must not use arena layout outside arena")

        A_Admin.SetBattlefieldArena(true, true)
        arenaActive, hasArenaRecord = IsActiveBattlefieldArena()
        assert(arenaActive and hasArenaRecord,
            "active arena must return active state and current-record state")
        assert(ShouldShowArenaParty(), "original arena visibility helper must detect arena")
        "#,
    )
    .expect("original GroupFrameVisibility consumer must read supplied arena state");
}

#[test]
fn player_frame_timer_consumer_reads_timer_state() {
    let env = load_game_ui();
    env.exec(
        r#"
        A_Admin.SetManualClock(10)
        A_Admin.SetPlayerPresent(false)
        assert(GetPVPTimer() == 0, "missing player must produce zero")

        A_Admin.SetPlayerPresent(true)
        A_Admin.SetPVPTimer(false, 0)
        assert(GetPVPTimer() == 301000, "cleared PvP status must use the native fallback")
        assert(not IsPVPTimerRunning(), "cleared PvP status must not be running")
        PlayerFrame_OnEvent(PlayerFrame, "PVP_TIMER_UPDATE")
        assert(not PlayerPVPTimerText:IsShown(), "stopped PvP timer must be hidden")

        A_Admin.SetPVPTimer(true, 15000)
        assert(IsPVPTimerRunning(), "supplied PvP status must be running")
        assert(GetPVPTimer() == 6000, "unexpired deadline must use the simulator clock")
        PlayerFrame_OnEvent(PlayerFrame, "PVP_TIMER_UPDATE")
        assert(PlayerPVPTimerText:IsShown(), "running PvP timer must be shown")
        assert(PlayerPVPTimerText.timeLeft == 6000, "consumer must display computed remaining time")

        A_Admin.SetPVPTimer(true, 5000)
        assert(GetPVPTimer() == 999, "expired active timer must use the native active fallback")
        A_Admin.AdvanceTime(0.1)
        assert(not IsPVPTimerRunning(), "the simulated server ends the countdown")
        assert(GetPVPTimer() == 301000 and not PlayerPVPTimerText:IsShown())
        "#,
    )
    .expect("original PlayerFrame consumer must read supplied timer state");
}

#[cfg(feature = "client-retail")]
fn open_quick_match(env: &WowLuaEnv) {
    env.exec(
        r#"
        A_Admin.SetManualClock(100)
        A_Admin.SetPartySize(0)
        TogglePVPUI()
        A_Admin.AdvanceTime(.3)
        assert(HonorFrame:IsVisible())
    "#,
    )
    .unwrap();
}

#[cfg(feature = "client-retail")]
prefork_full_ui_case! {
fn original_skirmish_queue_button_submits_and_clears(env: &WowLuaEnv) {
    open_quick_match(env);
    assert_eq!(env.eval::<bool>("return C_PvP.GetSkirmishInfo(4)==nil").unwrap(), true);
    use wow_ui_sim::c_api::c_pvp::catalog::SkirmishInfo;
    for (name, max_players) in [("Solo Test", 1), ("Group Test", 3)] {
        env.state().borrow_mut().pvp_catalog.skirmishes.insert(4, SkirmishInfo {
            name: name.into(), matchmaking_type: 0, min_players: 0, max_players,
            icon: 1, long_description: "Long".into(), short_description: "Short".into(),
        });
        let observed: (String, i32) = env.eval("local i=C_PvP.GetSkirmishInfo(4); return i.name,i.maxPlayers").unwrap();
        assert_eq!(observed, (name.into(), max_players as i32));
    }
    env.state().borrow_mut().pvp_catalog.skirmishes.clear();
    env.exec(r#"
        local h=HonorFrame
        h.BonusFrame.Arena1Button:Click()
        A_Admin.AdvanceTime(.3)
        assert(h.QueueButton:IsEnabled())
        h.QueueButton:Click()
        A_Admin.AdvanceTime(.5)
        assert(GetBattlefieldStatus(1)=="queued" and QueueStatusButton:IsVisible())
        LeaveBattlefield()
        A_Admin.AdvanceTime(.5)
        assert(GetBattlefieldStatus(1)=="none" and not QueueStatusButton:IsVisible())
    "#).unwrap();
}
}

#[cfg(feature = "client-retail")]
prefork_full_ui_case! {
fn original_random_battleground_queue_uses_visible_slot(env: &WowLuaEnv) {
    open_quick_match(env);
    env.exec(r#"
        local h=HonorFrame
        h.BonusFrame.RandomBGButton:Click()
        A_Admin.AdvanceTime(.3)
        assert(h.QueueButton:IsEnabled())
        h.QueueButton:Click()
        A_Admin.AdvanceTime(.5)
        assert(GetBattlefieldStatus(1)=="queued" and QueueStatusButton:IsVisible())
        assert(GetBattlefieldStatus(0)=="none")
        LeaveBattlefield()
        A_Admin.AdvanceTime(.5)
        assert(GetBattlefieldStatus(1)=="none" and not QueueStatusButton:IsVisible())
    "#).unwrap();
}
}

#[cfg(feature = "client-retail")]
prefork_full_ui_case! {
fn original_specific_list_shows_the_battlegrounds_for_the_player_level(env: &WowLuaEnv) {
    open_quick_match(env);
    env.exec(r#"
        function SPECIFIC_ROWS()
            HonorFrame_SetType("specific")
            HonorFrameSpecificList_Update()
            local names = {}
            for _, row in HonorFrame.SpecificScrollBox:GetDataProvider():Enumerate() do
                names[#names + 1] = row.localizedName
                assert(row.iconTexture and row.maxPlayers >= 10)
            end
            return #names, names[1], names[#names]
        end
    "#).unwrap();
    let read = || env.eval::<(i32, String, String)>("return SPECIFIC_ROWS()").unwrap();
    assert_eq!(read(), (13, "Warsong Gulch".into(), "Deepwind Gorge".into()));
    env.state().borrow_mut().player.level = 90;
    assert_eq!(read(), (15, "Warsong Gulch".into(), "Slayer's Rise".into()));
}
}

#[cfg(feature = "client-retail")]
#[test]
fn original_arena_dropdown_tracks_supplied_surrender_permission() {
    let env = load_game_ui();
    env.exec(r#"
        A_Admin.SetManualClock(100)
        A_Admin.SetBattlefieldArena(true, true)
        A_Admin.SetBattlefieldWinner(nil)
        for _, case in ipairs({{true, false, true, 0, 12000}, {false, false, false, 1, 8000}, {true, true, false, 0, 0}}) do
            local allowed, shuffle, enabled, mode, remainingMs = unpack(case)
            A_Admin.SetBattlefieldActiveQueue(1, "Nagrand Arena", remainingMs)
            A_Admin.SetCommentatorReadings(('{"mode":%d}'):format(mode))
            PVP_UpdateStatus()
            assert(BATTLEFIELD_SHUTDOWN_TIMER == remainingMs / 1000)
            A_Admin.SetArenaSurrenderAllowed(allowed)
            A_Admin.SetPvPMatch({brawl=false, soloShuffle=shuffle, factional=false})
            local description = MenuUtil.CreateRootMenuDescription(MenuVariants.GetDefaultContextMenuMixin())
            QueueStatusDropdown_AddBattlefieldButtons(description, 1)
            local button, scoreboard
            for _, row in description:EnumerateElementDescriptions() do
                if MenuUtil.GetElementText(row) == SURRENDER_ARENA then button = row end
                if MenuUtil.GetElementText(row) == TOGGLE_SCOREBOARD then scoreboard = row end
            end
            assert(button and button:IsEnabled() == enabled, 'arena surrender menu permission')
            assert((scoreboard ~= nil) == (mode > 0), 'commentator scoreboard permission')
            assert(C_PvP.CanSurrenderArena() == allowed)
        end
    "#).unwrap();
}
