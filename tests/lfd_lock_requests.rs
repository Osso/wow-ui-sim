//! The dungeon lock requests (clean room answer 645) and their stock consumers on Retail.
#![cfg(feature = "client-retail")]
use wow_ui_sim::lua_api::WowLuaEnv;

/// One call in 1 s and two in 10 s; the player and the party have their own windows.
#[test]
fn lfd_lock_requests_return_whether_the_throttle_admits_them() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        A_Admin.SetManualClock(1000)
        assert(select('#', RequestLFDPlayerLockInfo({}, 'extra', nil)) == 1)
        assert(RequestLFDPlayerLockInfo() == false, 'second call in one second')
        assert(RequestLFDPartyLockInfo() == true, 'the party has its own windows')
        A_Admin.AdvanceTime(1)
        assert(RequestLFDPlayerLockInfo() == true)
        A_Admin.AdvanceTime(1)
        assert(RequestLFDPlayerLockInfo() == false, 'third call in ten seconds')
        A_Admin.AdvanceTime(8)
        assert(RequestLFDPlayerLockInfo() == true, 'the ten seconds are over')
    "#,
    )
    .unwrap();
    // Without a connection an admitted call sends nothing.
    let state = env.state().borrow();
    assert!(state.lfd_lock_requests.submitted_player_flags.is_empty());
}

#[test]
fn the_world_entry_requests_the_player_locks_and_gets_the_reply() {
    let env = WowLuaEnv::new().unwrap();
    env.state().borrow_mut().populate_shipped_scenario();
    env.exec(
        r#"
        LoginEvents = {}
        local listener = CreateFrame('Frame')
        for _, event in ipairs({
            'PLAYER_ENTERING_WORLD', 'LFG_LOCK_INFO_RECEIVED', 'LFG_UPDATE_RANDOM_INFO',
        }) do
            listener:RegisterEvent(event)
        end
        listener:SetScript('OnEvent', function(_, event) table.insert(LoginEvents, event) end)
    "#,
    )
    .unwrap();
    wow_ui_sim::startup::settle_headless_startup(&env);
    let events: String = env.eval("return table.concat(LoginEvents, ' ')").unwrap();
    assert_eq!(
        events,
        "PLAYER_ENTERING_WORLD LFG_LOCK_INFO_RECEIVED LFG_UPDATE_RANDOM_INFO"
    );
    let state = env.state().borrow();
    assert_eq!(state.lfd_lock_requests.submitted_player_flags, vec![true]);
}

#[test]
fn lfd_lock_requests_api_connected_flags_without_synchronous_lock_data() {
    let env = WowLuaEnv::new().unwrap();
    env.state()
        .borrow_mut()
        .lfd_lock_requests
        .connection_present = true;
    env.exec(
        r#"
        LFGLockList = { [42] = {reason = 7} }
        local before = LFGLockList
        local beforeChoice = { GetLFDLockInfo(1, 1) }
        assert(RequestLFDPlayerLockInfo())
        assert(RequestLFDPartyLockInfo())
        assert(LFGLockList == before and LFGLockList[42].reason == 7)
        local afterChoice = { GetLFDLockInfo(1, 1) }
        assert(#beforeChoice == #afterChoice)
        for i, value in ipairs(beforeChoice) do assert(afterChoice[i] == value) end
    "#,
    )
    .unwrap();
    assert_eq!(
        env.state()
            .borrow()
            .lfd_lock_requests
            .submitted_player_flags,
        vec![true, false]
    );
}

#[test]
fn lfd_lock_requests_original_group_finder_queue_updater_submits_both_flags() {
    use wow_ui_sim::loader::{discover_blizzard_addons_for_screen, find_toc_file};
    use wow_ui_sim::screen::ScreenKind;
    use wow_ui_sim::toc::TocFile;
    let root = wow_ui_sim::client_profile::blizzard_ui_addons_dir();
    let dir = root.join("Blizzard_GroupFinder");
    let selected = find_toc_file(&dir).expect("SETUP: selected GroupFinder TOC");
    assert!(selected.ends_with("Blizzard_GroupFinder_Mainline.toc"));
    assert!(
        discover_blizzard_addons_for_screen(&root, ScreenKind::Game)
            .iter()
            .any(|(name, path)| name == "Blizzard_GroupFinder" && path == &selected)
    );
    let toc = TocFile::from_file(&selected).unwrap();
    assert!(
        toc.files
            .iter()
            .any(|p| p.to_string_lossy().replace('\\', "/") == "Mainline/QueueUpdater.lua")
    );
    let path = dir.join("Mainline/QueueUpdater.lua");
    let env = WowLuaEnv::new().unwrap();
    env.exec_named(
        &std::fs::read_to_string(&path).unwrap(),
        &format!("@{}", path.display()),
    )
    .unwrap();
    env.state()
        .borrow_mut()
        .lfd_lock_requests
        .connection_present = true;
    env.exec("QueueUpdater:RequestInfo()").unwrap();
    assert_eq!(
        env.state()
            .borrow()
            .lfd_lock_requests
            .submitted_player_flags,
        vec![true, false]
    );
}

#[test]
fn raid_finder_lock_reply_updates_original_dropdown_on_next_tick() {
    crate::common::blizzard_addon_harness::with_blizzard_addon_startup_shape(
        &["Blizzard_GroupFinder"],
        &[],
        |env, _| {
            env.state().borrow_mut().populate_shipped_scenario();
            env.exec(OPEN_RAID_FINDER_WITH_PENDING_REQUESTS).unwrap();
            env.process_timers().unwrap();
            env.exec(ASSERT_FIRST_LOCK_REPLY).unwrap();
            env.process_timers().unwrap();
            env.exec("assert(LockReplyCount == 1); A_Admin.AdvanceTime(1)")
                .unwrap();
            env.exec("RaidFinderQueueFrame_SetRaid(3316); QueueUpdater:RequestInfo()")
                .unwrap();
            env.process_timers().unwrap();
            env.exec("assert(LockReplyCount == 2 and RaidFinderQueueFrame.SelectionDropdown:GetText() == 'The Soulcoilers')").unwrap();
            env.process_timers().unwrap();
            env.exec("assert(LockReplyCount == 2)").unwrap();
        },
    );
}

const OPEN_RAID_FINDER_WITH_PENDING_REQUESTS: &str = r#"
    A_Admin.SetManualClock(1000)
    LockReplyCount = 0
    local listener = CreateFrame('Frame')
    listener:RegisterEvent('LFG_LOCK_INFO_RECEIVED')
    listener:SetScript('OnEvent', function() LockReplyCount = LockReplyCount + 1 end)
    PVEFrame_ShowFrame('GroupFinderFrame', 'RaidFinderFrame')
    QueueUpdater:RequestInfo()
    QueueUpdater:RequestInfo()
    assert(LockReplyCount == 0, 'request must not reply synchronously')
"#;

const ASSERT_FIRST_LOCK_REPLY: &str = r#"
    assert(LockReplyCount == 1, 'pending player and party requests coalesce')
    assert(RaidFinderFrame:IsVisible())
    assert(RaidFinderQueueFrame.SelectionDropdown:GetText() == "The Unbinding of Kith'ix")
"#;
