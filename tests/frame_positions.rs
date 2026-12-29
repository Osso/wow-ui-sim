//! Regression test: verify key frame positions in the default startup canvas.
//! Raid-warning geometry and managed-container identity are grounded in the
//! live capture and causal replay documented in frame-position-baseline-drift.md.
//!
//! Loads all Blizzard addons at 1600x1200, fires startup events (same sequence
//! as the dump-tree/screenshot headless path), then checks that important UI
//! elements are positioned correctly.
//!
//! Uses `harness = false` with a custom main to load the Blizzard UI once and
//! run all position checks against the shared environment.

#[cfg(target_os = "linux")]
extern crate wow_ui_sim_dylib;

#[cfg(feature = "client-mists")]
#[path = "common/watched_reputation.rs"]
mod watched_reputation;

use std::path::PathBuf;
use wow_ui_sim::loader::{
    discover_all_blizzard_addons, discover_blizzard_startup_addons_for_screen, load_addon,
    load_startup_addon, register_load_with_addons,
};
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::screen::ScreenKind;
use wow_ui_sim::startup::{fire_one_on_update_tick, fire_startup_events, process_pending_timers};

fn blizzard_ui_dir() -> PathBuf {
    wow_ui_sim::client_profile::blizzard_ui_addons_dir_under(std::path::Path::new(env!(
        "WOW_UI_SIM_TEST_SOURCE_ROOT"
    )))
}

/// Loads the files in the order of wow_sim/addon_loading.rs: Wrath's top-level
/// FrameXML first, then the startup addons, with the `LoadWith` followers registered
/// before both. On Era, Anniversary and Mists Blizzard_UIErrorsFrame is such a follower,
/// and RaidWarning.xml anchors to its UIErrorsFrame.
fn load_game_ui(env: &WowLuaEnv) {
    env.set_screen_mode(ScreenKind::Game);
    register_load_with_addons(
        &env.loader_env(),
        &discover_all_blizzard_addons(&blizzard_ui_dir()),
    );
    if let Some(toc) = wow_ui_sim::client_profile::blizzard_ui_framexml_toc() {
        load_addon(&env.loader_env(), &toc).expect("load the top-level FrameXML");
    }
    for addon in discover_blizzard_startup_addons_for_screen(&blizzard_ui_dir(), ScreenKind::Game) {
        if let Err(e) = load_startup_addon(&env.loader_env(), &addon.toc_path, addon.kind, None) {
            eprintln!("[load {}] FAILED: {e}", addon.name);
        }
        if addon.name == "Blizzard_EnvironmentCleanup" {
            env.restore_post_cleanup_globals();
        }
    }
    env.sync_string_metatable_to_global_string();
}

fn create_env() -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("Failed to create Lua environment");
    env.set_screen_size(1600.0, 1200.0);
    // A chat style that the host saved must not decide if the edit box shows.
    env.exec("SetCVar('chatStyle', GetCVarDefault('chatStyle'))")
        .expect("use the chat style of a fresh client");

    {
        let mut state = env.state().borrow_mut();
        state.addon_base_paths = vec![blizzard_ui_dir()];
    }

    load_game_ui(&env);
    env.apply_post_load_workarounds();

    // Same sequence as run_headless_startup in main.rs
    fire_startup_events(&env);
    #[cfg(feature = "client-mists")]
    watched_reputation::supply_watched_reputation(&env);
    env.apply_post_event_workarounds();
    env.state().borrow_mut().widgets.rebuild_anchor_index();
    process_pending_timers(&env);
    fire_one_on_update_tick(&env);
    let _ = wow_ui_sim::lua_api::globals::global_frames::hide_runtime_hidden_frames(&*env.rilua());

    // Allow timer-driven layout callbacks to become due (real wall clock via Instant)
    std::thread::sleep(std::time::Duration::from_secs(2));

    // Extra update ticks — drain timers and fire OnUpdate (same as main.rs)
    for _ in 0..3 {
        env.state().borrow_mut().ensure_layout_rects();
        fire_one_on_update_tick(&env);
        process_pending_timers(&env);
    }

    env
}

/// Query a frame's computed rect: (x, y, width, height) via layout's compute_frame_rect.
fn frame_rect(env: &WowLuaEnv, name: &str) -> (f32, f32, f32, f32) {
    use sim_gui::iced_app::layout::compute_frame_rect;
    let state = env.state().borrow();
    let id = state
        .widgets
        .get_id_by_name(name)
        .unwrap_or_else(|| panic!("Frame '{}' not found", name));
    let rect = compute_frame_rect(&state.widgets, id, 1600.0, 1200.0);
    (rect.x, rect.y, rect.width, rect.height)
}

fn frame_alpha(env: &WowLuaEnv, name: &str) -> f32 {
    let state = env.state().borrow();
    let id = state
        .widgets
        .get_id_by_name(name)
        .unwrap_or_else(|| panic!("Frame '{}' not found", name));
    state.widgets.get(id).map(|f| f.alpha).unwrap_or(1.0)
}

/// Assert frame position, size, and alpha within tolerance (±1px position, ±0.02 alpha).
fn assert_frame_rect(env: &WowLuaEnv, name: &str, ex: f32, ey: f32, ew: f32, eh: f32, ea: f32) {
    let (x, y, w, h) = frame_rect(env, name);
    let alpha = frame_alpha(env, name);
    let tol = 1.0;
    let atol = 0.02;
    assert!(
        (x - ex).abs() <= tol
            && (y - ey).abs() <= tol
            && (w - ew).abs() <= tol
            && (h - eh).abs() <= tol
            && (alpha - ea).abs() <= atol,
        "{name}: expected ({ex}, {ey}, {ew}x{eh}, alpha={ea}), got ({x}, {y}, {w}x{h}, alpha={alpha})"
    );
}

/// (test_name, frame_name, x, y, width, height, alpha)
type TestCase = (&'static str, &'static str, f32, f32, f32, f32, f32);

/// Expected frame positions at 1600x1200 after full startup.
///
/// Each entry is checked as an individual named test by the custom main().
/// PetFrame is omitted (hidden — no pet in simulator).
#[rustfmt::skip]
const POSITION_TESTS: &[TestCase] = &[
    // Player / Target / Group frames
    ("player_frame",               "PlayerFrame",                    268.0,  850.0,  232.0, 100.0, 1.0),
    ("target_frame",               "TargetFrame",                   1100.0,  850.0,  232.0, 100.0, 1.0),
    // The preset has UseLargerFrame off: TargetFrame.lua SetSmallSize scales 232x100 by 0.75. The bottom stays at 1200-265.
    ("focus_frame",                "FocusFrame",                    1320.0,  860.0, 174.0,  75.0, 1.0),
    // VERIFIED in Retail source: PaladinPowerBarFrame inherits PlayerBottomManagedFrameTemplate without an EditMode system template, so the original OnShow -> AddManagedFrame path replaces its XML anchor with the player-container layout.
    ("paladin_power_bar",          "PaladinPowerBarFrame",           341.5,  922.0,  150.0,  43.0, 1.0),
    ("party_frame",                "PartyFrame",                      22.0,  147.0,  120.0, 244.0, 1.0),
    ("compact_party_frame",        "CompactPartyFrame",               22.0,  147.0,   98.0, 234.0, 1.0),
    // HUD elements
    ("minimap",                    "Minimap",                       1391.0,   44.0,  198.0, 198.0, 1.0),
    ("minimap_cluster",            "MinimapCluster",                1360.0,    0.0,  240.0, 252.0, 1.0),
    // VERIFIED from Retail source: the one-unit widget row and 10-unit spacing move the tracker down 11 and reduce its height by 11.
    ("objective_tracker",          "ObjectiveTrackerFrame",         1335.0,  271.0,  260.0, 836.5, 1.0),
    ("bags_bar",                   "BagsBar",                       1386.0, 1104.0,  208.0,  47.0, 1.0),
    ("micro_button_bags_bar",      "MicroButtonAndBagsBar",         1362.0, 1114.0,  232.0,  80.0, 1.0),
    ("micro_menu",                 "MicroMenu",                     1265.0, 1154.0,  329.0,  40.0, 1.0),
    ("micro_menu_container",       "MicroMenuContainer",            1205.0, 1149.0,  389.0,  45.0, 1.0),
    ("buff_frame",                 "BuffFrame",                      945.0,   10.0,  400.0, 135.0, 1.0),
    ("debuff_frame",               "DebuffFrame",                   1050.0,  155.0,  280.0,  90.0, 1.0),
    // Chat
    ("chat_frame",                 "ChatFrame1",                      35.0,  980.0,  430.0, 170.0, 1.0),
    // The box ends 8 right of the ScrollBar (Mainline/FloatingChatFrame.xml: Retail:544, PTR:561,
    // Forever:559), which is 8 wide (MinimalScrollBar.xml:16): 5+430+8+8.
    ("chat_edit_box",              "ChatFrame1EditBox",                30.0, 1152.0,  451.0,  32.0, 0.35),
    ("general_dock_manager",       "GeneralDockManager",              35.0,  951.0,  430.0,  26.0, 1.0),
    // Action bars
    ("main_action_bar",            "MainActionBar",                  519.0, 1110.0,  562.0,  45.0, 1.0),
    ("status_tracking_bar",        "StatusTrackingBarManager",       514.0, 1166.0,  571.0,  34.0, 1.0),
    // Overlay / warning frames
    ("ui_errors_frame",            "UIErrorsFrame",                  544.0,  122.0,  512.0,  60.0, 1.0),
    ("raid_boss_emote_anchor",     "PrivateRaidBossEmoteFrameAnchor",400.0,  182.0,  800.0,  80.0, 1.0),
    ("critical_encounter_warnings","CriticalEncounterWarnings",      500.0,   40.0,  600.0,  48.0, 1.0),
    ("medium_encounter_warnings",  "MediumEncounterWarnings",        525.0,   90.0,  550.0,  36.0, 1.0),
    ("minor_encounter_warnings",   "MinorEncounterWarnings",         550.0,  130.0,  500.0,  36.0, 1.0),
    // Managed containers
    ("right_managed_container",    "RightManagedFrameContainer",     1335.0, 260.0, 260.0, 847.0, 1.0),
    // Shown cast bar in the managed container. From the screen bottom: MainActionBar 45+45, spacer 5, StanceBar 30,
    // container margin 15, spacing 10 before EncounterBar and bottomPadding 8 = 158, so y = 1200-158-11.
    ("casting_bar",                "PlayerCastingBarFrame",              696.0, 1031.0,  208.0,  11.0, 1.0),
];

/// ActionButton1 only checks x position (y/size depend on bar layout).
fn check_action_button(env: &WowLuaEnv, expected_x: f32) {
    let (x, _y, _w, _h) = frame_rect(env, "ActionButton1");
    let alpha = frame_alpha(env, "ActionButton1");
    assert!(
        (x - expected_x).abs() <= 1.0,
        "ActionButton1 x: expected {expected_x}, got {x}"
    );
    assert!(
        (alpha - 1.0).abs() <= 0.02,
        "ActionButton1 alpha: expected 1.0, got {alpha}"
    );
}

fn assert_native_minimap_inputs(env: &WowLuaEnv) {
    use wow_ui_sim::client_profile::{ACTIVE, ClientProfile};

    let side = match ACTIVE {
        ClientProfile::Mists | ClientProfile::Era | ClientProfile::Anniversary => 140,
        _ => 198,
    };
    env.exec(&format!(
        r#"
        assert(UIParent:GetEffectiveScale() == 1, "default canvas scale")
        assert(Minimap:GetParent() == MinimapCluster.MinimapContainer, "native minimap parent")
        assert(Minimap:GetWidth() == {side} and Minimap:GetHeight() == {side}, "native minimap dimensions")
        assert(MinimapCluster.MinimapContainer:GetScale() == 1, "default minimap scale")
        local point, relative, relativePoint, x, y = Minimap:GetPoint(1)
        assert(point == "CENTER" and relative == MinimapCluster.MinimapContainer and relativePoint == "CENTER")
        assert(x == 0 and y == 0, "native minimap center")
        point, relative, relativePoint, x, y = MinimapCluster:GetPoint(1)
        assert(point == "TOPRIGHT" and relative == UIParent and relativePoint == "TOPRIGHT")
        assert(x == 0 and y == 0, "native minimap preset anchor")
        "#
    ))
    .expect("native minimap fixture inputs");
}

fn expected_position(test: TestCase) -> TestCase {
    use wow_ui_sim::client_profile::{ACTIVE, ClientProfile};

    let (name, frame, ..) = test;
    match (ACTIVE, name) {
        (ClientProfile::Ptr, "minimap") => (name, frame, 1389.5, 44.0, 198.0, 198.0, 1.0),
        (ClientProfile::Ptr, "minimap_cluster") => (name, frame, 1357.0, 0.0, 243.0, 252.5, 1.0),
        (ClientProfile::Ptr, "micro_menu_container") => {
            (name, frame, 1265.0, 1154.0, 329.0, 40.0, 1.0)
        }
        (ClientProfile::WowForever, "minimap") => (name, frame, 1393.5, 44.0, 198.0, 198.0, 1.0),
        (ClientProfile::WowForever, "minimap_cluster") => {
            (name, frame, 1365.0, 0.0, 235.0, 256.0, 1.0)
        }
        // Camelot bag buttons/preset: source derivation in frame-position-baseline-drift.md.
        (ClientProfile::WowForever, "bags_bar") => (name, frame, 1088.0, 1153.0, 315.0, 45.0, 1.0),
        // The status-bar preset anchors child containers; the manager stays UIParent-bottom.
        (ClientProfile::WowForever, "status_tracking_bar") => {
            (name, frame, 204.0, 1183.0, 1192.0, 17.0, 1.0)
        }
        // Camelot's right managed container is sized from visible managed children.
        (ClientProfile::WowForever, "right_managed_container") => {
            (name, frame, 1335.0, 260.0, 260.0, 844.0, 1.0)
        }
        (ClientProfile::WowForever, "micro_menu")
        | (ClientProfile::WowForever, "micro_menu_container") => {
            (name, frame, 752.0, 1154.0, 329.0, 40.0, 1.0)
        }
        (ClientProfile::WowForever, "main_action_bar") => {
            (name, frame, 185.5, 1153.0, 562.0, 45.0, 1.0)
        }
        (ClientProfile::Era | ClientProfile::Anniversary, "micro_menu")
        | (ClientProfile::Era | ClientProfile::Anniversary, "micro_menu_container") => {
            (name, frame, 840.0, 1161.0, 211.0, 37.0, 1.0)
        }
        (ClientProfile::Era | ClientProfile::Anniversary, "bags_bar") => {
            // Classic/MainMenuBarBagButtonsConsts.lua:2-4 sets five buttons to 37 and
            // Classic/EditModePresetLayoutConstants.lua:5-6 sets padding 5 and offset -6.
            // Shared/BagsBar.lua:40-67 counts every registered button, and Classic/Keyring.lua:4-9
            // registers the 18-wide KeyRingButton while IsKeyRingEnabled() is true (native value
            // INFERRED): width 5*37+18+5*5 = 228. BOTTOMRIGHT (-6,2) of the art frame, whose right
            // side is 1312: left 1306-228 = 1078.
            (name, frame, 1078.0, 1161.0, 228.0, 37.0, 1.0)
        }
        (ClientProfile::Era | ClientProfile::Anniversary, "buff_frame") => {
            (name, frame, 1013.0, 13.0, 400.0, 135.0, 1.0)
        }
        (ClientProfile::Era | ClientProfile::Anniversary, "debuff_frame") => {
            (name, frame, 1118.0, 152.0, 280.0, 90.0, 1.0)
        }
        (ClientProfile::Era | ClientProfile::Anniversary, "main_action_bar") => {
            (name, frame, 296.0, 1160.0, 498.0, 36.0, 1.0)
        }
        (ClientProfile::Era | ClientProfile::Anniversary, "status_tracking_bar") => {
            (name, frame, 288.0, 1137.0, 1024.0, 23.0, 1.0)
        }
        // INFERRED: Era and Anniversary start with the Classic preset, as VERIFIED on Mists
        // (clean-room item 66c). EditModePresetLayouts.lua:752-933:
        // Player TOPLEFT (-1,0), Target (232,0), Focus (174,-178) at scale 0.75.
        (ClientProfile::Era | ClientProfile::Anniversary, "player_frame") => {
            (name, frame, -1.0, 0.0, 232.0, 100.0, 1.0)
        }
        (ClientProfile::Era | ClientProfile::Anniversary, "target_frame") => {
            (name, frame, 232.0, 0.0, 232.0, 100.0, 1.0)
        }
        (ClientProfile::Era | ClientProfile::Anniversary, "focus_frame") => {
            (name, frame, 174.0, 178.0, 174.0, 75.0, 1.0)
        }
        // Chat: Classic preset :878-892 gives 430x120 at (35,110).
        // UIParentPanelManagerOverrides.lua:73-78,141-156 adds
        // Clamp(bottomLeftYOffset - 30, 0, 28) = 10 (stance bar 30 + 10, no status bar at the level cap): y=1200-120-120.
        (ClientProfile::Era | ClientProfile::Anniversary, "chat_frame") => {
            (name, frame, 35.0, 960.0, 430.0, 120.0, 1.0)
        }
        (ClientProfile::Mists, "paladin_power_bar") => {
            // The XML template routes this plain frame through UIParent's managed-frame layout:
            // PlayerFrameTemplates.xml:4-9 selects PlayerFrameBottomManagedFramesContainer;
            // PlayerFrame.xml:381-387 gives it width160 and TOP at PlayerFrame BOTTOM (10,36).
            // PaladinPowerBar.xml:54-55 adds leftPadding30/topPadding1. LayoutFrame.lua:347-349
            // centers with a +15 x offset and -1 y offset. PlayerFrame starts at (-1,0),
            // so the bar starts at (72,65).
            (name, "PaladinPowerBar", 72.0, 65.0, 136.0, 39.0, 1.0)
        }
        (ClientProfile::Mists, "bags_bar") => {
            // Mists/MainMenuBarBagButtonsConsts.lua:2-5 sets five buttons
            // to width30; Shared/BagsBar.lua:41-68 adds four 2-unit gaps.
            // Classic preset:440-454 anchors BOTTOMRIGHT at(-4,2).
            (name, frame, 1150.0, 1161.0, 158.0, 37.0, 1.0)
        }
        (ClientProfile::Mists, "buff_frame") => {
            // Classic preset:362-377 sets 11 icons,100% scale,padding5,
            // TOPRIGHT(-187,-13); BuffFrame.lua:2-3,132-144,257-279 gives
            // 32 icons at30x40 plus the 15px collapse button.
            (name, frame, 1013.0, 13.0, 400.0, 135.0, 1.0)
        }
        (ClientProfile::Mists, "debuff_frame") => {
            // Classic preset:379-394 sets 8 icons,100% scale,padding5,
            // TOPRIGHT(-202,-152); BuffFrame.lua:2-3,132-144,257-279 gives
            // 16 icons at30x40 without a collapse button.
            (name, frame, 1118.0, 152.0, 280.0, 90.0, 1.0)
        }
        (ClientProfile::Mists, "main_action_bar") => {
            // Classic preset:17-34 gives 12 icons, one row, padding6,
            // 100% scale and BOTTOMLEFT(8,4). ActionButtonTemplate.xml:20
            // sets36x36, so width=12*36+11*6=498.
            (name, frame, 296.0, 1160.0, 498.0, 36.0, 1.0)
        }
        (ClientProfile::Mists, "status_tracking_bar") => {
            // Classic/StatusTrackingBar.xml:144-153 gives1024x23 and
            // BOTTOM to MainMenuBar.TOP(0,-13). The manager selects scale1.015.
            (name, frame, 280.32, 1136.85, 1039.36, 23.345, 1.0)
        }
        (ClientProfile::Mists, "right_managed_container") => {
            // UIParentPanelManager.lua:780-787 gives height1200-165-100;
            // EditModeUtil.lua:51-54 and Classic preset :12 give TOPRIGHT(-5,-192).
            // Mists' selected Wrath/WatchFrame.xml:343-350 puts a 204-wide
            // WatchFrame in the stack; the below-minimap widget contributes1.
            // The 204-wide WatchFrame determines the right container's width.
            (
                name,
                "UIParentRightManagedFrameContainer",
                1391.0,
                192.0,
                204.0,
                935.0,
                1.0,
            )
        }
        (ClientProfile::Mists, "chat_frame") => {
            // Classic/EditModePresetLayouts.lua:398-409 anchors BOTTOMLEFT
            // at (35,110). UIParentPanelManagerOverrides.lua:141-168:
            // secondary status15 + stance30 + padding10 = 55; its :77 chat offset
            // is clamp(55-30,0,28)=25. SetToLayoutAnchor adds 25
            // (EditModeManager.lua:278-292), so bottom=135.
            // The preset size is 430x120: y=1200-135-120=945.
            (name, frame, 35.0, 945.0, 430.0, 120.0, 1.0)
        }
        (ClientProfile::Mists, "minimap")
        | (ClientProfile::Era, "minimap")
        | (ClientProfile::Anniversary, "minimap") => (name, frame, 1441.5, 22.0, 140.0, 140.0, 1.0),
        (ClientProfile::Mists, "minimap_cluster")
        | (ClientProfile::Era, "minimap_cluster")
        | (ClientProfile::Anniversary, "minimap_cluster") => {
            (name, frame, 1423.0, 0.0, 177.0, 165.0, 1.0)
        }
        (ClientProfile::Mists, "party_frame")
        | (ClientProfile::Era, "party_frame")
        | (ClientProfile::Anniversary, "party_frame") => {
            // Classic/Blizzard_CompactRaidFrameManager.lua:153-155 + XML:62:
            // right = -182 + 200 = 18. Classic/EditModePresetLayouts.lua:292-297:
            // TOPLEFT to manager TOPRIGHT (0,12): y = 140 - 12 = 128.
            // Classic/PartyFrameTemplates.xml:70-71: members128x53;
            // Shared/PartyFrame.xml:9,35: height = 4*53 + 3*10 + 2 = 244.
            (name, frame, 18.0, 128.0, 128.0, 244.0, 1.0)
        }
        (ClientProfile::Mists, "compact_party_frame")
        | (ClientProfile::Era, "compact_party_frame")
        | (ClientProfile::Anniversary, "compact_party_frame") => {
            // Shared/CompactPartyFrame.lua:5: parent PartyFrame; same origin.
            // Keep its separate 98x234 compact-group size, not party width128.
            (name, frame, 18.0, 128.0, 98.0, 234.0, 1.0)
        }
        // Mainline/EditModePresetLayouts.lua:502-516 (Modern) gives 430x170 at BOTTOMLEFT
        // (35, CHAT_FRAME_ANCHOR_OFFSET_Y). Camelot/EditModePresetLayoutConstants.lua:66
        // sets 145; Standard (Retail:33, PTR:59) sets 50: y = 1200-145-170.
        (ClientProfile::WowForever, "chat_frame") => (name, frame, 35.0, 885.0, 430.0, 170.0, 1.0),
        // Two below the chat frame, as on Retail and PTR.
        (ClientProfile::WowForever, "chat_edit_box") => {
            (name, frame, 30.0, 1057.0, 451.0, 32.0, 0.35)
        }
        // Camelot measures the bottom bars from MicroMenuContainer (6+40). Margin 15,
        // spacing 10 and bottomPadding 8 follow, and 20 of game rule 33
        // (UIParentPanelManager.lua:808): 1200-99-11.
        (ClientProfile::WowForever, "casting_bar") => {
            (name, frame, 696.0, 1090.0, 208.0, 11.0, 1.0)
        }
        // Mists starts with the Classic preset: Classic/EditModePresetLayouts.lua:746-788
        // anchors Player TOPLEFT (-1,0), Target (232,0) and Focus (174,-178). Player and
        // Target are 232x100; UseLargerFrame is off, so Focus has scale 0.75.
        (ClientProfile::Mists, "player_frame") => (name, frame, -1.0, 0.0, 232.0, 100.0, 1.0),
        (ClientProfile::Mists, "target_frame") => (name, frame, 232.0, 0.0, 232.0, 100.0, 1.0),
        (ClientProfile::Mists, "focus_frame") => (name, frame, 174.0, 178.0, 174.0, 75.0, 1.0),
        // Classic preset:935-948 anchors BOTTOMLEFT to MainMenuBarArtFrame BOTTOM (36,2).
        // Eleven 29x37 buttons with childXPadding -4 give 279x37.
        (ClientProfile::Mists, "micro_menu" | "micro_menu_container") => {
            (name, frame, 836.0, 1161.0, 279.0, 37.0, 1.0)
        }
        // Classic/CastingBarFrame.xml:148-152 gives 195x13 and bottomPadding 70 in
        // UIParentBottomManagedFrameContainer, which sits 101 above the screen bottom.
        (ClientProfile::Mists, "casting_bar") => (name, frame, 702.5, 1016.0, 195.0, 13.0, 1.0),
        // Shown bar in UIParentBottomManagedFrameContainer, 91 above the screen bottom,
        // with bottomPadding 70.
        (ClientProfile::Era, "casting_bar") | (ClientProfile::Anniversary, "casting_bar") => {
            (name, frame, 702.5, 1031.0, 195.0, 13.0, 1.0)
        }
        (ClientProfile::Mists, "raid_boss_emote_anchor")
        | (ClientProfile::Era, "raid_boss_emote_anchor")
        | (ClientProfile::Anniversary, "raid_boss_emote_anchor") => {
            (name, "RaidBossEmoteFrame", 544.0, 252.0, 512.0, 80.0, 1.0)
        }
        _ => test,
    }
}

/// The native Wrath frame and rectangle for a case, or `None` when Wrath has no
/// such frame. Every value comes from anchors and sizes in the Wrath FrameXML;
/// y counts from the top of the 1600x1200 canvas.
#[rustfmt::skip]
fn wrath_position(test: &str) -> Option<(&'static str, f32, f32, f32, f32, f32)> {
    Some(match test {
        // PlayerFrame.xml:7-17: 232x100, TOPLEFT (-19,-4).
        "player_frame" => ("PlayerFrame", -19.0, 4.0, 232.0, 100.0, 1.0),
        // TargetFrame.xml:632-639: TOPLEFT (250,-4), 232x100 from TargetFrameTemplate.
        "target_frame" => ("TargetFrame", 250.0, 4.0, 232.0, 100.0, 1.0),
        // TargetFrame.xml:658-665: TOPLEFT (250,-240). TargetFrame.lua:221,994-1001 sets
        // scale 0.75 while fullSizeFocusFrame is off (INFERRED default).
        "focus_frame" => ("FocusFrame", 187.5, 180.0, 174.0, 75.0, 1.0),
        // PartyFrame.xml:6-13: TOPLEFT (10,-160); PartyFrameTemplates.xml:235-238: 128x53.
        "party_frame" => ("PartyMemberFrame1", 10.0, 160.0, 128.0, 53.0, 1.0),
        // Minimap.xml:29-35: 192x192 at TOPRIGHT.
        "minimap_cluster" => ("MinimapCluster", 1408.0, 0.0, 192.0, 192.0, 1.0),
        // Minimap.xml:90-100: 140x140, CENTER at the cluster TOP (9,-92).
        "minimap" => ("Minimap", 1443.0, 22.0, 140.0, 140.0, 1.0),
        // WatchFrame.lua:4,1324-1327: width 204 for watchFrameWidth "0". UIParent.lua:1934-1941:
        // top 20 above the cluster bottom, bottom at CONTAINER_OFFSET_Y = 55 + 10 (:1169,1199).
        "objective_tracker" => ("WatchFrame", 1396.0, 172.0, 204.0, 963.0, 1.0),
        // MainMenuBarBagButtons.xml:77-87: 37x37, BOTTOMRIGHT (-6,2) of the 1024 wide bar.
        "bags_bar" => ("MainMenuBarBackpackButton", 1269.0, 1161.0, 37.0, 37.0, 1.0),
        // MainMenuBarMicroButtons.xml:5-7,33-39: 28x58, BOTTOMLEFT (552,2) of the bar.
        "micro_menu" => ("CharacterMicroButton", 840.0, 1140.0, 28.0, 58.0, 1.0),
        // BuffFrame.xml:100-110: 50x50. With no weapon enchant BuffFrame.lua:381-405 moves it
        // to the TOPRIGHT of ConsolidatedBuffs, which is at (-180,-13) (BuffFrame.xml:118-125).
        "buff_frame" => ("BuffFrame", 1370.0, 13.0, 50.0, 50.0, 1.0),
        // FloatingChatFrame.xml:871-874,894: 430x120, left clamp inset -35. UIParent.lua:1187:
        // BOTTOMLEFT (32, 55 + 40 + 35 for the shown stance bar); the clamp moves x to 35.
        "chat_frame" => ("ChatFrame1", 35.0, 950.0, 430.0, 120.0, 1.0),
        // FloatingChatFrame.xml:681-696: height 32, 5 wider on each side, 2 below the chat
        // frame. ChatFrame.lua:3418: alpha 0.35 while inactive.
        "chat_edit_box" => ("ChatFrame1EditBox", 30.0, 1072.0, 440.0, 32.0, 0.35),
        // FloatingChatFrame.xml:196-197: height 26; FloatingChatFrame.lua:1934-1935: 6 above.
        "general_dock_manager" => ("GeneralDockManager", 35.0, 918.0, 430.0, 26.0, 1.0),
        // MainMenuBar.xml:4-10: 1024x53 at BOTTOM.
        "main_action_bar" => ("MainMenuBar", 288.0, 1147.0, 1024.0, 53.0, 1.0),
        // MainMenuBar.xml:12-18: 1024x13 at the bar TOP.
        "status_tracking_bar" => ("MainMenuExpBar", 288.0, 1147.0, 1024.0, 13.0, 1.0),
        // UIErrorsFrame.xml:4-14: 512x60, TOP (0,-122).
        "ui_errors_frame" => ("UIErrorsFrame", 544.0, 122.0, 512.0, 60.0, 1.0),
        // RaidWarning.xml:5-11,35-41: 512x80 below the 512x70 RaidWarningFrame.
        "raid_boss_emote_anchor" => ("RaidBossEmoteFrame", 544.0, 252.0, 512.0, 80.0, 1.0),
        // CastingBarFrame.xml:101-111: 195x13. UIParent.lua:1186 replaces the XML offset
        // with BOTTOM 55 + 40 + 35 for the shown stance bar.
        "casting_bar" => ("CastingBarFrame", 702.5, 1057.0, 195.0, 13.0, 1.0),
        _ => return None,
    })
}

fn assert_wrath_position(env: &WowLuaEnv, test: &str, modern_frame: &str) {
    let Some((frame, x, y, width, height, alpha)) = wrath_position(test) else {
        assert_frame_absent(env, modern_frame);
        return;
    };
    if frame != modern_frame {
        assert_frame_absent(env, modern_frame);
    }
    if matches!(test, "chat_frame" | "casting_bar") {
        env.exec(
            "assert(ShapeshiftBarFrame:IsShown(), 'the Paladin fixture shows its stance bar')",
        )
        .expect("Wrath managed-frame inputs");
    }
    assert_frame_rect(env, frame, x, y, width, height, alpha);
}

fn expects_missing_frame(test: &str) -> bool {
    use wow_ui_sim::client_profile::{ACTIVE, ClientProfile};

    match test {
        // The selected Classic UI has no ObjectiveTrackerFrame producer.
        "objective_tracker" => matches!(
            ACTIVE,
            ClientProfile::Mists | ClientProfile::Era | ClientProfile::Anniversary
        ),
        "paladin_power_bar" => matches!(
            ACTIVE,
            ClientProfile::WowForever | ClientProfile::Era | ClientProfile::Anniversary
        ),
        "critical_encounter_warnings"
        | "medium_encounter_warnings"
        | "minor_encounter_warnings" => matches!(
            ACTIVE,
            ClientProfile::WowForever
                | ClientProfile::Mists
                | ClientProfile::Era
                | ClientProfile::Anniversary
        ),
        _ => false,
    }
}

fn assert_frame_absent(env: &WowLuaEnv, name: &str) {
    let global_exists: bool = env
        .eval(&format!("return _G[{name:?}] ~= nil"))
        .expect("read native frame global");
    let widget_exists = env.state().borrow().widgets.get_id_by_name(name).is_some();
    assert!(
        !global_exists && !widget_exists,
        "{name} is excluded from this profile's selected Blizzard UI source"
    );
}

/// With the captured `chatStyle` "classic" the edit box is hidden until the player types.
/// Only `Deactivate` with the "im" style sets the alpha 0.35 (`ChatFrameEditBox.lua:549`).
fn assert_chat_edit_box_layout(env: &WowLuaEnv) {
    let (chat_x, chat_y, chat_width, chat_height) = frame_rect(env, "ChatFrame1");
    env.exec(
        r#"
        local point, relative, relativePoint, x, y = ChatFrame1EditBox:GetPoint(1)
        assert(point == "TOPLEFT" and relative == ChatFrame1 and relativePoint == "BOTTOMLEFT")
        assert(x == -5 and y == -2)
        point, relative, relativePoint, x, y = ChatFrame1EditBox:GetPoint(2)
        assert(point == "TOPRIGHT" and relative == ChatFrame1 and relativePoint == "BOTTOMRIGHT")
        assert(x == 5 and y == -2)
        assert(not ChatFrame1EditBox:IsShown())
        "#,
    )
    .expect("check native chat edit-box anchors");
    assert_frame_rect(
        env,
        "ChatFrame1EditBox",
        chat_x - 5.0,
        chat_y + chat_height + 2.0,
        chat_width + 10.0,
        32.0,
        1.0,
    );
}

/// QuestWatchFrame is a managed frame of the Era and Anniversary right container
/// (Vanilla/QuestLogFrame.xml:951). Its width follows the longest quest line.
fn assert_quest_watch_container_layout(env: &WowLuaEnv) {
    let width: f32 = env
        .eval("return QuestWatchFrame:GetWidth()")
        .expect("read the quest watch width");
    assert!(width > 0.0, "watched quests give the container a width");
    assert_frame_rect(
        env,
        "UIParentRightManagedFrameContainer",
        1595.0 - width,
        192.0,
        width,
        935.0,
        1.0,
    );
}

fn assert_below_minimap_widget_container_layout(env: &WowLuaEnv) {
    env.exec(
        r#"
        local widgetContainer = UIWidgetBelowMinimapContainerFrame
        assert(widgetContainer:IsShown(), "below-minimap widget container is shown")
        assert(widgetContainer:GetParent() == RightManagedFrameContainer, "widget container parent")
        assert(widgetContainer.IsInDefaultPosition == nil, "plain managed widget container has no EditMode method")
        assert(widgetContainer.layoutIndex == 1, "widget container is first in layout order")
        assert(widgetContainer:GetNumWidgetsShowing() == 0, "empty widget container")
        assert(widgetContainer:GetHeight() == 1, "empty resize-layout frame uses the source default size")

        local widgetIsLaidOut = false
        for _, child in ipairs(RightManagedFrameContainer:GetLayoutChildren()) do
            widgetIsLaidOut = widgetIsLaidOut or child == widgetContainer
        end
        assert(widgetIsLaidOut, "plain widget container participates in managed layout")
        "#,
    )
    .expect("plain below-minimap widget container must participate in managed layout");
}

fn assert_objective_tracker_layout(env: &WowLuaEnv) {
    let (container_x, container_y, container_width, container_height) =
        frame_rect(env, "RightManagedFrameContainer");
    assert_frame_rect(
        env,
        "ObjectiveTrackerFrame",
        container_x,
        container_y + 26.0,
        container_width,
        container_height - 26.0,
        1.0,
    );
}

fn assert_chat_dock_layout(env: &WowLuaEnv) {
    use wow_ui_sim::client_profile::{ACTIVE, ClientProfile};

    let (chat_x, chat_y, chat_width, _) = frame_rect(env, "ChatFrame1");
    let (expected_x, expected_y, expected_width, anchor_check) = match ACTIVE {
        ClientProfile::Ptr | ClientProfile::WowForever => {
            let (has_scrollbar, quick_button_height): (bool, f32) = env
                .eval(
                    r#"
                    return ChatFrame1.ScrollBar ~= nil,
                        (CombatLogQuickButtonFrame and CombatLogQuickButtonFrame:GetHeight()) or 0
                    "#,
                )
                .expect("read native chat background extents");
            let scrollbar_width = if has_scrollbar { 8.0 } else { 0.0 };
            (
                chat_x - 2.0,
                chat_y - 29.0 - quick_button_height,
                chat_width + 9.0 + scrollbar_width,
                r#"
                local point, relative, relativePoint, x, y = GeneralDockManager:GetPoint(1)
                assert(point == "BOTTOMLEFT" and relative == ChatFrame1.Background and relativePoint == "TOPLEFT")
                assert(x == 0 and y == 0)
                "#,
            )
        }
        ClientProfile::Mists | ClientProfile::Era | ClientProfile::Anniversary => (
            chat_x,
            chat_y - 32.0,
            chat_width,
            r#"
            local point, relative, relativePoint, x, y = GeneralDockManager:GetPoint(1)
            assert(point == "BOTTOMLEFT" and relative == ChatFrame1 and relativePoint == "TOPLEFT")
            assert(x == 0 and y == 6)
            "#,
        ),
        ClientProfile::Retail | ClientProfile::Wrath => {
            unreachable!("Retail and Wrath compare the dock with their own fixed rectangles")
        }
    };
    env.exec(anchor_check)
        .expect("check native chat dock anchor");
    assert_frame_rect(
        env,
        "GeneralDockManager",
        expected_x,
        expected_y,
        expected_width,
        26.0,
        1.0,
    );
}

/// Mists Classic/EditModePresetLayouts.lua:746-788 gives the anchors of the Classic
/// preset. UseLargerFrame is off, so FocusFrame has scale 0.75, and ApplySystemAnchor
/// divides the preset offsets by the scale.
fn assert_mists_unit_frame_anchor(env: &WowLuaEnv, test: &str) {
    let (frame, point, relative_point, x, y, scale) = match test {
        "player_frame" => ("PlayerFrame", "TOPLEFT", "TOPLEFT", -1, 0, 1.0),
        "target_frame" => ("TargetFrame", "TOPLEFT", "TOPLEFT", 232, 0, 1.0),
        "focus_frame" => ("FocusFrame", "TOPLEFT", "TOPLEFT", 174, -178, 0.75),
        _ => return,
    };
    env.exec(&format!(
        r#"
        local frame = {frame}
        assert(frame:GetParent() == UIParent, "native unit-frame parent")
        assert(frame:GetScale() == {scale}, "native default frame scale")
        local point, relative, relativePoint, x, y = frame:GetPoint(1)
        assert(point == "{point}" and relative == UIParent and relativePoint == "{relative_point}", "native unit-frame anchor")
        assert(math.abs(x * {scale} - {x}) < 0.01 and math.abs(y * {scale} - {y}) < 0.01, "native unit-frame anchor offsets")
        "#
    ))
    .unwrap_or_else(|error| panic!("{test} native anchor: {error}"));
}

fn assert_mists_chat_frame_position_inputs(env: &WowLuaEnv) {
    env.exec(
        r#"
        local className = UnitClass("player")
        assert(className == "Paladin", "configured Mists fixture character is Paladin")
        assert(GetNumShapeshiftForms() == 3, "three seals of the configured Paladin")

        local chatInfo = EditModeManagerFrame:GetActiveLayoutSystemInfo(
            Enum.EditModeSystem.ChatFrame,
            nil
        )
        local anchor = chatInfo.anchorInfo
        assert(anchor.point == "BOTTOMLEFT" and anchor.relativeTo == "UIParent")
        assert(anchor.relativePoint == "BOTTOMLEFT" and anchor.offsetX == 35 and anchor.offsetY == 110)

        assert(SecondaryStatusTrackingBarContainer:IsShown())
        assert(SecondaryStatusTrackingBarContainer:IsInDefaultPosition())
        assert(StanceBar:IsShown() and StanceBar:IsInDefaultPosition())
        assert(StanceBar:GetHeight() == 30)
        assert(StanceBar:IsSystemSettingDefault(Enum.EditModeActionBarSetting.Orientation))
        assert(StanceBar:IsSystemSettingDefault(Enum.EditModeActionBarSetting.NumRows))
        assert(StanceBar:IsSystemSettingDefault(Enum.EditModeActionBarSetting.IconSize))
        assert(not MultiBarBottomLeft:IsShown() and not MultiBarBottomRight:IsShown())
        assert(not PetActionBar:IsShown() and not PossessActionBar:IsShown())
        assert(not MainMenuBarVehicleLeaveButton:IsShown())

        local point, relative, relativePoint, x, y = ChatFrame1:GetPoint(1)
        assert(point == "BOTTOMLEFT" and relative == UIParent and relativePoint == "BOTTOMLEFT")
        assert(x == 35 and y == 135, "native managed chat anchor")
        "#,
    )
    .expect("native Mists chat position inputs");
}

/// Pinned Mists Classic/Mists TOCs select these original layout consumers.
/// The source arithmetic is recorded in frame-position-baseline-drift.md.
fn assert_mists_residual_inputs(env: &WowLuaEnv, test: &str) {
    let assertion = match test {
        "bags_bar" => {
            r#"
            assert(BagsBar:GetScale() == 1 and BagsBar.initialHeight == 37)
            assert(BagsBar.hideExpandToggle and BagsBar.bagPadding == 2)
            assert(BagsBar:IsHorizontal() and BagsBar:IsDirectionLeft())
            local count = 0
            for _, button in MainMenuBarBagManager:EnumerateBagButtons() do
                count = count + 1
                assert(button:GetWidth() == 30, "Mists bag button width")
            end
            assert(count == 5, "Mists backpack and four bag slots")
            local point, relative, relativePoint, x, y = BagsBar:GetPoint(1)
            assert(point == "BOTTOMRIGHT" and relative == MainMenuBarArtFrame and relativePoint == "BOTTOMRIGHT")
            assert(x == -4 and y == 2)
        "#
        }
        "micro_menu" | "micro_menu_container" => {
            r#"
            assert(MicroMenu:GetParent() == MicroMenuContainer)
            assert(MicroMenu:GetScale() == 1 and MicroMenu.childXPadding == -4)
            assert(MicroMenu.isHorizontal and MicroMenu.numButtons == 13)
            local point, relative, relativePoint, x, y = MicroMenuContainer:GetPoint(1)
            assert(point == "BOTTOMLEFT" and relative == MainMenuBarArtFrame and relativePoint == "BOTTOM")
            assert(x == 36 and y == 2)
        "#
        }
        "buff_frame" | "debuff_frame" => {
            r#"
            assert(BUFF_MAX_DISPLAY == 32 and DEBUFF_MAX_DISPLAY == 16)
            assert(BuffFrame.maxAuras == 32 and DebuffFrame.maxAuras == 16)
            assert(BuffFrame.CollapseAndExpandButton:GetWidth() == 15)
            for _, frame in ipairs({BuffFrame, DebuffFrame}) do
                assert(frame:GetScale() == 1 and frame.AuraContainer.iconScale == 1)
                assert(frame.AuraContainer.iconPadding == 5)
            end
            assert(BuffFrame.AuraContainer.iconStride == 11 and DebuffFrame.AuraContainer.iconStride == 8)
            local point, relative, relativePoint, x, y = BuffFrame:GetPoint(1)
            assert(point == "TOPRIGHT" and relative == UIParent and relativePoint == "TOPRIGHT")
            assert(x == -187 and y == -13)
            point, relative, relativePoint, x, y = DebuffFrame:GetPoint(1)
            assert(point == "TOPRIGHT" and relative == UIParent and relativePoint == "TOPRIGHT")
            assert(x == -202 and y == -152)
        "#
        }
        "main_action_bar" | "action_button_1_position" => {
            r#"
            assert(MainMenuBar:GetWidth() == 1024 and MainMenuBar:GetHeight() == 53)
            assert(MainActionBar:GetScale() == 1 and MainActionBar.numRows == 1)
            assert(MainActionBar.buttonPadding == 6 and #MainActionBar.shownButtonContainers == 12)
            assert(ActionButton1:GetWidth() == 36 and ActionButton1:GetHeight() == 36)
            local point, relative, relativePoint, x, y = MainActionBar:GetPoint(1)
            assert(point == "BOTTOMLEFT" and relative == MainMenuBarArtFrame and relativePoint == "BOTTOMLEFT")
            assert(x == 8 and y == 4)
        "#
        }
        "status_tracking_bar" => {
            r#"
            assert(ClassicExpansionAtLeast(LE_EXPANSION_WRATH_OF_THE_LICH_KING))
            assert(StatusTrackingBarManager:GetWidth() == 1024 and StatusTrackingBarManager:GetHeight() == 23)
            assert(math.abs(StatusTrackingBarManager:GetScale() - 1.015) < 0.0001)
            local point, relative, relativePoint, x, y = StatusTrackingBarManager:GetPoint(1)
            assert(point == "BOTTOM" and relative == MainMenuBar and relativePoint == "TOP")
            assert(x == 0 and y == -13)
        "#
        }
        "right_managed_container" => {
            r#"
            assert(not MultiBarLeft:IsShown() and not MultiBarRight:IsShown())
            local managed = UIParentRightManagedFrameContainer:GetLayoutChildren()
            local watchFrameManaged = false
            for _, child in ipairs(managed) do
                if child == WatchFrame then
                    watchFrameManaged = true
                end
            end
            assert(watchFrameManaged, "native WatchFrame participates in the right stack")
            assert(WatchFrame:GetParent() == UIParentRightManagedFrameContainer)
            assert(WatchFrame:IsShown() and not WatchFrame.collapsed)
            assert(WatchFrame:GetWidth() == 204, "native WatchFrame width")
            assert(UIWidgetBelowMinimapContainerFrame:GetNumWidgetsShowing() == 0, "empty widget-set fixture")
            assert(not DurabilityFrame:IsShown(), "no fixture durability alerts")
            assert(not QuestTimerFrame:IsShown() and not VehicleSeatIndicator:IsShown())
            assert(MinimapCluster:GetHeight() == 165)
            local point, relative, relativePoint, x, y = UIParentRightManagedFrameContainer:GetPoint(1)
            assert(point == "TOPRIGHT" and relative == UIParent and relativePoint == "TOPRIGHT")
            assert(x == -5 and y == -192)
        "#
        }
        _ => return,
    };
    env.exec(assertion)
        .unwrap_or_else(|error| panic!("{test} Mists native source inputs: {error}"));
}

/// Era and Anniversary Classic inputs; source derivations are in the frame-position investigation.
fn assert_classic_residual_inputs(env: &WowLuaEnv, test: &str) {
    use wow_ui_sim::client_profile::{ACTIVE, ClientProfile};

    if !matches!(ACTIVE, ClientProfile::Era | ClientProfile::Anniversary) {
        return;
    }
    let assertion = match test {
        "micro_menu" | "micro_menu_container" => {
            r#"
            assert(MicroMenu:GetParent() == MicroMenuContainer)
            assert(MicroMenu:GetScale() == 1 and MicroMenuContainer:GetScale() == 1)
            assert(MicroMenu.isHorizontal and MicroMenu.childXPadding == -3)
            assert(QueueStatusButton == nil, "Classic menu has no queue-status extension")
            assert(SocialsMicroButton:IsShown() ~= GuildMicroButton:IsShown())
            local count = 0
            for _, child in ipairs({MicroMenu:GetChildren()}) do
                if child.layoutIndex and child:IsShown() and not child.ignoreInLayout then
                    assert(child:GetWidth() == 29 and child:GetHeight() == 37)
                    count = count + 1
                end
            end
            assert(count == 8, "eight visible native micro buttons")
            local point, relative, relativePoint, x, y = MicroMenuContainer:GetPoint(1)
            assert(point == "BOTTOMLEFT" and relative == MainMenuBarArtFrame and relativePoint == "BOTTOM")
            assert(x == 40 and y == 2)
        "#
        }
        "buff_frame" | "debuff_frame" => {
            r#"
            local buff = BuffFrame.AuraContainer
            local debuff = DebuffFrame.AuraContainer
            assert(buff.isHorizontal and debuff.isHorizontal)
            assert(buff.iconStride == 11 and debuff.iconStride == 8)
            assert(buff.iconScale == 1 and debuff.iconScale == 1)
            assert(buff.iconPadding == 5 and debuff.iconPadding == 5)
            assert(BuffFrame.maxAuras == 32 and DebuffFrame.maxAuras == 16)
            assert(not BuffFrame.ignoreDisabledAurasForSize and not DebuffFrame.ignoreDisabledAurasForSize)
            assert(BuffFrame.CollapseAndExpandButton:GetWidth() == 15)
            local point, relative, relativePoint, x, y = BuffFrame:GetPoint(1)
            assert(point == "TOPRIGHT" and relative == UIParent and relativePoint == "TOPRIGHT")
            assert(x == -187 and y == -13)
            point, relative, relativePoint, x, y = DebuffFrame:GetPoint(1)
            assert(point == "TOPRIGHT" and relative == UIParent and relativePoint == "TOPRIGHT")
            assert(x == -202 and y == -152)
        "#
        }
        "main_action_bar" | "action_button_1_position" => {
            r#"
            assert(MainMenuBar:GetWidth() == 1024 and MainMenuBar:GetHeight() == 53)
            assert(MainMenuBar:GetScale() == 1)
            local point, relative, relativePoint, x, y = MainMenuBar:GetPoint(1)
            assert(point == "BOTTOM" and relative == UIParent and relativePoint == "BOTTOM")
            assert(x == 0 and y == 0)
            point, relative, relativePoint, x, y = MainActionBar:GetPoint(1)
            assert(point == "BOTTOMLEFT" and relative == MainMenuBarArtFrame and relativePoint == "BOTTOMLEFT")
            assert(x == 8 and y == 4)
            assert(MainActionBar.isHorizontal and MainActionBar.numRows == 1)
            assert(MainActionBar.buttonPadding == 6 and #MainActionBar.shownButtonContainers == 12)
            for _, container in ipairs(MainActionBar.shownButtonContainers) do
                assert(container:GetWidth() == 36 and container:GetHeight() == 36 and container:GetScale() == 1)
            end
            assert(ActionButton1:GetParent() == MainActionBar.shownButtonContainers[1])
        "#
        }
        "status_tracking_bar" => {
            r#"
            assert(MainMenuBar:GetWidth() == 1024 and MainMenuBar:GetHeight() == 53)
            local point, relative, relativePoint, x, y = StatusTrackingBarManager:GetPoint(1)
            assert(point == "BOTTOM" and relative == MainMenuBar and relativePoint == "TOP")
            assert(x == 0 and y == -13)
            assert(StatusTrackingBarManager:GetWidth() == 1024 and StatusTrackingBarManager:GetHeight() == 23)
        "#
        }
        "right_managed_container" => {
            r#"
            assert(MinimapCluster:GetHeight() == 165)
            assert(EditModeUtil:GetRightActionBarWidth() == 0)
            assert(QuestWatchFrame:IsShown() and QuestWatchFrame:GetParent() == UIParentRightManagedFrameContainer)
            assert(UIParentRightManagedFrameContainer.fixedHeight == 1200 - 165 - 100)
            local point, relative, relativePoint, x, y = UIParentRightManagedFrameContainer:GetPoint(1)
            assert(point == "TOPRIGHT" and relative == UIParent and relativePoint == "TOPRIGHT")
            assert(x == -5 and y == -192)
        "#
        }
        _ => return,
    };
    env.exec(assertion)
        .unwrap_or_else(|error| panic!("{test} native Classic inputs: {error}"));
}

fn assert_layout_state(env: &WowLuaEnv, test: &str) {
    use wow_ui_sim::client_profile::{ACTIVE, ClientProfile};

    assert_classic_residual_inputs(env, test);
    if matches!(test, "minimap" | "minimap_cluster") {
        assert_native_minimap_inputs(env);
    }
    if ACTIVE == ClientProfile::Mists {
        assert_mists_unit_frame_anchor(env, test);
        assert_mists_residual_inputs(env, test);
        if test == "chat_frame" {
            assert_mists_chat_frame_position_inputs(env);
        }
    }
    if test == "objective_tracker"
        && matches!(
            ACTIVE,
            ClientProfile::Retail | ClientProfile::Ptr | ClientProfile::WowForever
        )
    {
        assert_below_minimap_widget_container_layout(env);
    }
    let assertion = match (ACTIVE, test) {
        (ClientProfile::Mists | ClientProfile::Era | ClientProfile::Anniversary, "casting_bar") => {
            // Only a shown frame is managed. The idle bar is hidden in a stock start.
            r#"
            PlayerCastingBarFrame:Show()
            assert(PlayerCastingBarFrame:IsInDefaultPosition())
            assert(PlayerCastingBarFrame:GetParent() == UIParentBottomManagedFrameContainer)
            local point, relative, relativePoint, x, y = PlayerCastingBarFrame:GetPoint(1)
            assert(point == "TOP" and relative == UIParentBottomManagedFrameContainer)
            assert(relativePoint == "TOP" and x == 0 and y == 0)
            "#
        }
        (ClientProfile::Retail | ClientProfile::Ptr | ClientProfile::WowForever, "casting_bar") => {
            // Mainline/EditModePresetLayouts.lua: the preset anchor "doesn't actually get applied
            // because cast bar is a bottom managed frame". Only a shown frame is managed.
            r#"
            PlayerCastingBarFrame:Show()
            assert(PlayerCastingBarFrame:IsVisible() and PlayerCastingBarFrame:IsInDefaultPosition())
            assert(PlayerCastingBarFrame:GetParent() == BottomManagedFrameContainer)
            local point, relative, relativePoint, x, y = PlayerCastingBarFrame:GetPoint(1)
            assert(point == "TOP" and relative == BottomManagedFrameContainer and relativePoint == "TOP")
            assert(x == 0 and y == 0)
            "#
        }
        (
            ClientProfile::Mists | ClientProfile::Era | ClientProfile::Anniversary,
            "raid_boss_emote_anchor",
        ) => {
            r#"
            local point, relative, relativePoint = RaidBossEmoteFrame:GetPoint(1)
            assert(point == "TOP" and relative == RaidWarningFrame and relativePoint == "BOTTOM")
            "#
        }
        (
            ClientProfile::Retail | ClientProfile::Ptr | ClientProfile::WowForever,
            "raid_boss_emote_anchor",
        ) => {
            r#"
            assert(UIParent:GetEffectiveScale() == 1)
            assert(RaidWarningFrame:GetLowestMessage() == nil)
            assert(not DeadlyDebuffFrame:IsShown())
            local point, relative, relativePoint, x, y = PrivateRaidBossEmoteFrameAnchor:GetPoint(1)
            assert(point == "TOP" and relative == RaidWarningFrame and relativePoint == "TOP")
            assert(x == 0 and y == 0)
            "#
        }
        (
            ClientProfile::Mists | ClientProfile::Era | ClientProfile::Anniversary,
            "party_frame" | "compact_party_frame",
        ) => {
            r#"
            assert(CompactRaidFrameManager.collapsed == true)
            local point, relative, relativePoint, x, y = CompactRaidFrameManager:GetPoint(1)
            assert(point == "TOPLEFT" and relative == UIParent and relativePoint == "TOPLEFT")
            assert(x == -182 and y == -140)
            point, relative, relativePoint, x, y = PartyFrame:GetPoint(1)
            assert(point == "TOPLEFT" and relative == CompactRaidFrameManager and relativePoint == "TOPRIGHT")
            assert(x == 0 and y == 12)
            "#
        }
        (ClientProfile::WowForever, "micro_menu" | "micro_menu_container" | "main_action_bar") => {
            // Camelot/MicroMenuContainerOverrides.lua:2-20; Mainline/MainMenuBarMicroMenuTemplate.xml:9;
            // MainMenuBarMicroButtons.xml:18 declares 32x40; 12 visible children => 12*32-11*5=329.
            r#"
            assert(MicroMenu:GetParent() == MicroMenuContainer and MicroMenu:GetScale() == 1)
            assert(MicroMenu.isHorizontal and MicroMenu.childXPadding == -5)
            local buttons=MicroMenu:GetLayoutChildren()
            assert(#buttons==12, 'Camelot layout button count')
            for _,button in ipairs(buttons) do
                assert(button:GetWidth()==32 and button:GetHeight()==40)
            end
            "#
        }
        (ClientProfile::WowForever, "bags_bar") => {
            // Camelot/MainMenuBarBagButtons.xml:9,53-63,78-94; Shared/BagsBar.lua:43-70.
            r#"
            assert(BagsBar:GetParent() == UIParent and BagsBar:GetScale() == 1)
            assert(BagsBar:IsHorizontal() and BagsBar:IsDirectionLeft())
            assert(not BagsBar:ShouldShowExpandToggle() and BagsBar.bagPadding == 2)
            local expected = {
                MainMenuBarBackpackButton, CharacterBag0Slot, CharacterBag1Slot,
                CharacterBag2Slot, CharacterBag3Slot, CharacterReagentBag0Slot, KeyRingButton,
            }
            local count = 0
            for index, button in MainMenuBarBagManager:EnumerateBagButtons() do
                count = count + 1
                assert(button == expected[index], "native bag-button registration order")
                assert(button:GetWidth() == (button == KeyRingButton and 33 or 45))
                assert(button:GetHeight() == 45)
            end
            assert(count == 7 and BagsBar.initialHeight == 45)
            local point, relative, relativePoint, x, y = BagsBar:GetPoint(1)
            assert(point == "BOTTOMLEFT" and relative == MicroMenuContainer and relativePoint == "BOTTOMRIGHT")
            assert(x == 7 and y == -4, "Camelot bag preset anchor")
            "#
        }
        (ClientProfile::WowForever, "status_tracking_bar") => {
            // Camelot/StatusTrackingBarConstants.lua:1-7; Mainline/StatusTrackingBar.xml:35-39.
            r#"
            assert(not InputUtil.IsGamepadUIEnabled(), "keyboard/mouse fixture")
            assert(StatusTrackingBarManager:GetParent() == UIParent)
            assert(StatusTrackingBarManager:GetScale() == 1)
            assert(STATUS_BAR_MANAGER_WIDTH == 1192 and STATUS_BAR_MANAGER_HEIGHT == 17)
            local point, relative, relativePoint, x, y = StatusTrackingBarManager:GetPoint(1)
            assert(point == "BOTTOM" and relative == UIParent and relativePoint == "BOTTOM")
            assert(x == 0 and y == 0, "native manager anchor, not a child-bar preset")
            "#
        }
        (ClientProfile::WowForever, "right_managed_container") => {
            // UIParentPanelManager.lua:822-830; SharedXML/LayoutFrame.lua:244-252,277-312.
            r#"
            assert(RightManagedFrameContainer:GetParent() == UIParent)
            assert(RightManagedFrameContainer:GetScale() == 1)
            assert(MinimapCluster:GetHeight() == 256)
            assert(EditModeUtil:GetRightActionBarWidth() == 0)
            assert(RightManagedFrameContainer.fixedHeight == UIParent:GetHeight() - 256 - 100)
            assert(ObjectiveTrackerFrame:GetParent() == RightManagedFrameContainer)
            assert(ObjectiveTrackerFrame:IsShown() and ObjectiveTrackerFrame:GetWidth() == 260)
            local includesTracker = false
            for _, child in ipairs(RightManagedFrameContainer:GetLayoutChildren()) do
                assert(child:GetWidth() * child:GetScale() <= 260, "no wider managed child")
                includesTracker = includesTracker or child == ObjectiveTrackerFrame
            end
            assert(includesTracker, "tracker participates in native container width")
            local point, relative, relativePoint, x, y = RightManagedFrameContainer:GetPoint(1)
            assert(point == "TOPRIGHT" and relative == UIParent and relativePoint == "TOPRIGHT")
            assert(x == -5 and y == -260, "native managed-right anchor")
            "#
        }
        (ClientProfile::Mists, "paladin_power_bar") => {
            r#"
            assert(PaladinPowerBar:GetParent() == PlayerFrameBottomManagedFramesContainer)
            assert(PaladinPowerBar:GetWidth() == 136 and PaladinPowerBar:GetHeight() == 39)
            local point, relative, relativePoint, x, y = PaladinPowerBar:GetPoint(1)
            assert(point == "TOP" and relative == PlayerFrameBottomManagedFramesContainer and relativePoint == "TOP")
            assert(x == 15 and y == -1)
            "#
        }
        (ClientProfile::Retail, "objective_tracker") => {
            r#"
            assert(ObjectiveTrackerFrame:IsInDefaultPosition(), "tracker default-position state")
            assert(ObjectiveTrackerFrame:GetParent() == RightManagedFrameContainer, "tracker parent")
            local _, relative, _, _, offsetY = ObjectiveTrackerFrame:GetPoint(1)
            assert(relative == RightManagedFrameContainer and offsetY == -11,
                "one-unit widget row plus ten-unit container spacing")
            assert(math.abs(ObjectiveTrackerFrame:GetHeight() - (RightManagedFrameContainer:GetHeight() - 11)) < 0.001,
                "tracker height follows the preceding managed widget row")
            "#
        }
        (ClientProfile::Ptr | ClientProfile::WowForever, "objective_tracker") => {
            r#"
            assert(ObjectiveTrackerFrame:IsInDefaultPosition(), "tracker default-position state")
            assert(ObjectiveTrackerFrame:GetParent() == RightManagedFrameContainer, "tracker parent")
            local _, relative, _, _, offsetY = ObjectiveTrackerFrame:GetPoint(1)
            assert(relative == RightManagedFrameContainer and offsetY == -26,
                "one-unit widget row, ten-unit spacing, and fifteen-unit top padding")
            assert(math.abs(ObjectiveTrackerFrame:GetHeight() - (RightManagedFrameContainer:GetHeight() - 26)) < 0.001,
                "tracker height follows its managed top padding and preceding widget row")
            "#
        }
        _ => return,
    };
    env.exec(assertion)
        .unwrap_or_else(|error| panic!("{test} fixture state: {error}"));
}

fn run_tests(env: &WowLuaEnv) -> (usize, usize) {
    let mut passed = 0;
    let mut failed = 0;

    for test in POSITION_TESTS {
        let (name, frame, ..) = *test;
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            if wow_ui_sim::client_profile::ACTIVE
                == wow_ui_sim::client_profile::ClientProfile::Wrath
            {
                assert_wrath_position(env, name, frame);
            } else if expects_missing_frame(name) {
                assert_frame_absent(env, frame);
            } else if name == "general_dock_manager" {
                if wow_ui_sim::client_profile::ACTIVE
                    == wow_ui_sim::client_profile::ClientProfile::Retail
                {
                    let (_, frame, ex, ey, ew, eh, ea) = expected_position(*test);
                    assert_frame_rect(env, frame, ex, ey, ew, eh, ea);
                } else {
                    assert_chat_dock_layout(env);
                }
            } else if name == "objective_tracker"
                && matches!(
                    wow_ui_sim::client_profile::ACTIVE,
                    wow_ui_sim::client_profile::ClientProfile::Ptr
                        | wow_ui_sim::client_profile::ClientProfile::WowForever
                )
            {
                assert_layout_state(env, name);
                assert_objective_tracker_layout(env);
            } else if name == "chat_edit_box"
                && matches!(
                    wow_ui_sim::client_profile::ACTIVE,
                    wow_ui_sim::client_profile::ClientProfile::Mists
                        | wow_ui_sim::client_profile::ClientProfile::Era
                        | wow_ui_sim::client_profile::ClientProfile::Anniversary
                )
            {
                assert_chat_edit_box_layout(env);
            } else if name == "right_managed_container"
                && matches!(
                    wow_ui_sim::client_profile::ACTIVE,
                    wow_ui_sim::client_profile::ClientProfile::Era
                        | wow_ui_sim::client_profile::ClientProfile::Anniversary
                )
            {
                assert_layout_state(env, name);
                assert_quest_watch_container_layout(env);
            } else {
                assert_layout_state(env, name);
                let (_, frame, ex, ey, ew, eh, ea) = expected_position(*test);
                assert_frame_rect(env, frame, ex, ey, ew, eh, ea);
            }
        }));
        report_result(&result, name, &mut passed, &mut failed);
    }

    let expected_action_button_x = match wow_ui_sim::client_profile::ACTIVE {
        wow_ui_sim::client_profile::ClientProfile::WowForever => 172.0,
        // Wrath: ActionBarFrame.xml:41-48, BOTTOMLEFT (8,4) of the 1024 wide bar.
        wow_ui_sim::client_profile::ClientProfile::Wrath
        | wow_ui_sim::client_profile::ClientProfile::Mists
        | wow_ui_sim::client_profile::ClientProfile::Era
        | wow_ui_sim::client_profile::ClientProfile::Anniversary => 296.0,
        _ => 519.0,
    };
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        match wow_ui_sim::client_profile::ACTIVE {
            wow_ui_sim::client_profile::ClientProfile::Mists => {
                assert_mists_residual_inputs(env, "action_button_1_position");
            }
            wow_ui_sim::client_profile::ClientProfile::Era
            | wow_ui_sim::client_profile::ClientProfile::Anniversary => {
                assert_classic_residual_inputs(env, "action_button_1_position");
            }
            _ => {}
        }
        check_action_button(env, expected_action_button_x);
    }));
    report_result(
        &result,
        "action_button_1_position",
        &mut passed,
        &mut failed,
    );

    (passed, failed)
}

fn report_result(
    result: &Result<(), Box<dyn std::any::Any + Send>>,
    name: &str,
    passed: &mut usize,
    failed: &mut usize,
) {
    match result {
        Ok(()) => {
            *passed += 1;
            eprintln!("test {name} ... ok");
        }
        Err(e) => {
            *failed += 1;
            let msg = e
                .downcast_ref::<String>()
                .map(|s| s.as_str())
                .or_else(|| e.downcast_ref::<&str>().copied())
                .unwrap_or("(unknown panic)");
            eprintln!("test {name} ... FAILED\n  {msg}");
        }
    }
}

fn main() {
    let (tx, rx) = std::sync::mpsc::channel();
    let handle = std::thread::spawn(move || {
        let env = create_env();
        let (passed, failed) = run_tests(&env);
        let _ = tx.send((passed, failed));
    });

    match rx.recv_timeout(std::time::Duration::from_secs(120)) {
        Ok((passed, failed)) => {
            handle.join().expect("test thread panicked");
            let total = passed + failed;
            eprintln!(
                "\ntest result: {}. {passed} passed; {failed} failed; 0 ignored; \
                      0 measured; 0 filtered out",
                if failed == 0 { "ok" } else { "FAILED" }
            );
            if failed > 0 {
                std::process::exit(1);
            }
            assert_eq!(total, 28, "Expected 28 tests, ran {total}");
        }
        Err(_) => {
            eprintln!("\ntest timed out after 120s");
            std::process::exit(1);
        }
    }
}
