//! File-cache import before whole Game startup; no mocked EditMode consumer.
#![cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]

use std::path::Path;
use std::process::Command;
use wow_ui_sim::edit_mode_store::EditModeStorage;
use wow_ui_sim::loader::{
    StartupAddonLoadKind, discover_blizzard_startup_addons_for_screen, load_startup_addon,
};
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::saved_variables::{SavedVariablesManager, WtfConfig};
use wow_ui_sim::screen::ScreenKind;

#[path = "common/bounded_process.rs"]
mod bounded_process;

/// Captured version 2 file, which every client reads (item 67c).
const ACCOUNT_CACHE: &[u8] =
    include_bytes!("fixtures/frame_position_replay/edit-mode-cache-account.txt");
const FIRST_LAYOUT_TOKENS: usize = 561;
/// The systems of a saved layout after startup. Retail accepts all 52 rows of the file.
/// PTR and Forever drop the row of system 26, which has an index there (item 71), and
/// Blizzard's reconcile step adds the systems that the file does not have.
#[cfg(feature = "client-retail")]
const SAVED_SYSTEMS: &str = "52";
#[cfg(not(feature = "client-retail"))]
const SAVED_SYSTEMS: &str = "#EditModePresetLayoutManager:GetModernSystems()";
/// Version 2 and five 0-based slots (item 68a), so 2 is the first saved layout after
/// two presets. The value is from commit db58baf7c2, which does not name its source.
#[cfg(feature = "client-retail")]
const CHARACTER_CACHE: &[u8] = b"2 2 2 2 0 0\0";
#[cfg(feature = "client-retail")]
const CLASSIC_CHARACTER_CACHE: &[u8] = b"2 1 1 1 0 0\0";
/// Version 5 files with one bank per interface style (item 67b), after three presets.
#[cfg(not(feature = "client-retail"))]
const CHARACTER_CACHE: &[u8] = b"5 3 3 3 3 0 -1 -1 -1 -1 -1\0";
#[cfg(not(feature = "client-retail"))]
const CLASSIC_CHARACTER_CACHE: &[u8] = b"5 1 1 1 1 0 -1 -1 -1 -1 -1\0";

fn import_cache(env: &WowLuaEnv, root: &Path, account_cache: &[u8], character_cache: &[u8]) {
    let wtf = root.join("WTF");
    let account = wtf.join("Account/TestAccount");
    let character = account.join("Test Realm/Testchar");
    std::fs::create_dir_all(&character).expect("create isolated cache tree");
    std::fs::write(account.join("edit-mode-cache-account.txt"), account_cache)
        .expect("write supplied account cache");
    std::fs::write(
        character.join("edit-mode-cache-character.txt"),
        character_cache,
    )
    .expect("write native character-cache indices");
    let mut manager = SavedVariablesManager::with_storage_dir(root.join("local-sv"));
    manager.set_wtf_config(WtfConfig::new(
        &wtf,
        "TestAccount",
        "Test Realm",
        "Testchar",
    ));
    env.state().borrow_mut().player.active_spec_index = 1;
    let loaded = env
        .loader_env()
        .with_state(|state| manager.load_edit_mode_cache(state))
        .expect("production file-cache import");
    assert!(loaded, "provided cache must be imported");
}

fn load_and_dispatch_startup_addon(
    env: &WowLuaEnv,
    name: &str,
    toc: &Path,
    kind: StartupAddonLoadKind,
) -> Vec<String> {
    let result = load_startup_addon(&env.loader_env(), toc, kind, None)
        .unwrap_or_else(|error| panic!("whole Game startup load {name}: {error}"));
    for warning in &result.warnings {
        eprintln!("startup {name}: {warning}");
    }
    if kind == StartupAddonLoadKind::Full {
        env.fire_event_with_args("ADDON_LOADED", &[env.lua_string(name)])
            .unwrap_or_else(|error| panic!("startup ADDON_LOADED {name}: {error}"));
    }
    if name == "Blizzard_EnvironmentCleanup" {
        env.restore_post_cleanup_globals();
    }
    result.warnings
}

pub(crate) fn load_whole_game_ui(env: &WowLuaEnv) -> Vec<String> {
    let ui = wow_ui_sim::client_profile::blizzard_ui_addons_dir();
    env.set_screen_mode(ScreenKind::Game);
    env.state().borrow_mut().addon_base_paths = vec![ui.clone()];
    wow_ui_sim::xml::register_intrinsic_templates();
    let mut warnings = Vec::new();
    if let Some(toc) = wow_ui_sim::client_profile::blizzard_ui_framexml_toc() {
        warnings.extend(load_and_dispatch_startup_addon(
            env,
            "FrameXML",
            &toc,
            StartupAddonLoadKind::Full,
        ));
    }
    for addon in discover_blizzard_startup_addons_for_screen(&ui, ScreenKind::Game) {
        warnings.extend(load_and_dispatch_startup_addon(
            env,
            &addon.name,
            &addon.toc_path,
            addon.kind,
        ));
    }
    env.sync_string_metatable_to_global_string();
    env.sync_addon_names_to_lua();
    env.apply_post_load_workarounds();
    wow_ui_sim::startup::fire_startup_events(env);
    wow_ui_sim::startup::process_pending_timers(env);
    wow_ui_sim::startup::fire_one_on_update_tick(env);
    warnings
}

fn open_edit_mode_through_game_menu(env: &WowLuaEnv) {
    env.send_key_press("ESCAPE", None).expect("open Game Menu");
    env.exec(
        r#"
        assert(GameMenuFrame:IsShown(), "Game Menu is shown")
        local editButton
        local pool = GameMenuFrame.buttonPool
        if pool then
            for button in pool:EnumerateActive() do
                if button:GetText() == HUD_EDIT_MODE_MENU then editButton = button end
            end
        end
        for _, button in ipairs(GameMenuFrame.buttons or {}) do
            if button:GetText() == HUD_EDIT_MODE_MENU then editButton = button end
        end
        assert(editButton, "Edit Mode button")
        editButton:Click()
        assert(EditModeManagerFrame:IsEditModeActive(), "Edit Mode opens")
        "#,
    )
    .expect("enter Edit Mode through the Game Menu");
}

fn dispatch_specialization_change(env: &WowLuaEnv) {
    env.exec("beforeEditModeDispatch = EditModeManagerFrame.layoutInfo")
        .expect("record prior layout");
    crate::common::panel_fixtures::clear_recorded_lua_errors(env);
    env.fire_event_with_args("PLAYER_SPECIALIZATION_CHANGED", &[env.lua_string("player")])
        .expect("dispatch specialization change");
    let errors = crate::common::panel_fixtures::recorded_lua_errors(env);
    assert!(
        errors.is_empty(),
        "specialization dispatch errors: {errors:?}"
    );
    env.exec("assert(EditModeManagerFrame.layoutInfo ~= beforeEditModeDispatch, 'EditMode handler did not run')")
        .expect("registered EditMode handler ran");
}

#[test]
fn truncated_account_cache_does_not_fabricate_layouts() {
    test_timeout! {
        let text = std::str::from_utf8(ACCOUNT_CACHE).expect("fixture text");
        let cache = text.split_whitespace().take(FIRST_LAYOUT_TOKENS).collect::<Vec<_>>().join(" ");
        for name in ["LayoutOne", "LayoutTwo"] {
            let cache = cache.replace("Ultrawide", name);
            let temp = tempfile::tempdir().expect("isolated cache");
            let env = WowLuaEnv::new().expect("fresh environment");
            import_cache(&env, temp.path(), cache.as_bytes(), CHARACTER_CACHE);
            load_whole_game_ui(&env);
            dispatch_specialization_change(&env);
            env.exec(&format!(r#"
                local layouts = C_EditMode.GetLayouts().layouts
                assert(#layouts == 1, 'one real layout and no phantom saved layouts')
                assert(layouts[1].layoutName == '{name}' and #layouts[1].systems == {SAVED_SYSTEMS},
                    'complete first layout must survive')
                assert(layouts[1].systems[1].anchorInfo.offsetX == -407.5, 'the file position')
                -- PTR manager :5-32 includes Gamepad; Retail has two presets.
                -- Shared/EditModeManager.lua:1018-1020 prepends that source list.
                local presets = EditModePresetLayoutManager:GetCopyOfPresetLayouts()
                assert(#EditModeManagerFrame.layoutInfo.layouts == #presets + 1,
                    'presets plus one saved layout')
                assert(PlayerFrame:GetNumPoints() > 0, 'PlayerFrame must retain anchors')
            "#)).expect("original EditMode manager initialization");
        }
    }
}

fn run_truncated_startup(
    temp: &tempfile::TempDir,
    wtf: &Path,
    cache: String,
) -> std::process::Output {
    let account = wtf.join("Account/TestAccount");
    let character = account.join("Test Realm/Testchar");
    std::fs::create_dir_all(&character).expect("create cache tree");
    std::fs::write(account.join("edit-mode-cache-account.txt"), cache).expect("write cache");
    std::fs::write(
        character.join("edit-mode-cache-character.txt"),
        CHARACTER_CACHE,
    )
    .expect("write character cache");
    bounded_process::output(
        90,
        Command::new(env!("CARGO_BIN_EXE_wow-sim"))
            .arg("--session-wtf-path")
            .arg(temp.path().join("data/wow-sim"))
            .args(["--no-addons", "--no-saved-vars", "lua-errors"])
            .env("WOW_SIM_WTF_PATH", wtf)
            .env("WOW_SIM_WTF_ACCOUNT", "TestAccount")
            .env("WOW_SIM_WTF_REALM", "Test Realm")
            .env("WOW_SIM_WTF_CHARACTER", "Testchar")
            .env_remove("RUST_LOG"),
    )
    .expect("run default startup")
}

fn assert_truncated_startup_warns(keep: usize, header: &[&str]) {
    let temp = tempfile::tempdir().expect("isolated cache");
    let wtf = temp.path().join("WTF");
    let cache = header[..keep].join(" ");
    let output = run_truncated_startup(&temp, &wtf, cache);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        output.status.success(),
        "startup failed for keep {keep}: {stderr}"
    );
    assert!(
        stderr.contains("edit-mode-cache-account.txt was not fully read"),
        "missing default warning for keep {keep}: {stderr}"
    );
}

#[test]
fn truncated_account_cache_warns_during_default_startup() {
    test_timeout! {
        let text = std::str::from_utf8(ACCOUNT_CACHE).expect("fixture text");
        // VERIFIED (Q2): token0 is version 2, token1 is 36 setting values, so
        // the first layout header starts at token 38.
        let header = text.split_whitespace().take(120).collect::<Vec<_>>();
        for keep in [39usize, 120] {
            assert_truncated_startup_warns(keep, &header);
        }
    }
}

#[test]
fn complete_account_cache_preserves_both_layouts() {
    test_timeout! {
        let text = std::str::from_utf8(ACCOUNT_CACHE).expect("fixture text");
        let text = text.replace("Ultrawide", "LayoutOne").replace("Widescreen", "Layout Two");
        let temp = tempfile::tempdir().expect("isolated cache");
        let env = WowLuaEnv::new().expect("fresh environment");
        import_cache(&env, temp.path(), text.as_bytes(), CHARACTER_CACHE);
        load_whole_game_ui(&env);
        dispatch_specialization_change(&env);
        env.exec(&format!(r#"
            local layouts = C_EditMode.GetLayouts().layouts
            assert(#layouts == 2, 'both saved layouts')
            assert(layouts[1].layoutName == 'LayoutOne' and #layouts[1].systems == {SAVED_SYSTEMS})
            assert(layouts[2].layoutName == 'Layout Two' and #layouts[2].systems == {SAVED_SYSTEMS})
            local presets = EditModePresetLayoutManager:GetCopyOfPresetLayouts()
            assert(#EditModeManagerFrame.layoutInfo.layouts == #presets + 2,
                'presets and saved layouts')
            assert(PlayerFrame:GetNumPoints() > 0, 'PlayerFrame must retain anchors')
        "#)).expect("original EditMode manager initialization");
    }
}

// Forever micro-button row differs from Retail; selection kept as before lt-cd7b.
#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn file_slot_one_selects_classic_with_a_horizontal_micro_menu() {
    test_timeout! {
        let temp = tempfile::tempdir().expect("create isolated cache fixture");
        let env = WowLuaEnv::new().expect("fresh pre-addon environment");
        env.set_display_size(1920.0, 1080.0).expect("display input");
        import_cache(&env, temp.path(), ACCOUNT_CACHE, CLASSIC_CHARACTER_CACHE);
        env.exec("assert(C_EditMode.GetLayouts().activeLayout == 2, 'file slot 1 is index 2')")
            .expect("character-cache active index");
        let warnings = load_whole_game_ui(&env);
        env.exec(r#"
            local layout = EditModeManagerFrame:GetActiveLayoutInfo()
            local classic = EditModePresetLayoutManager:GetCopyOfPresetLayouts()[2]
            assert(layout.layoutName == classic.layoutName,
                'index 2 must select Classic')
            local width, height = MicroMenu:GetSize()
            assert(width > 0 and height > 0, 'actual micro-menu geometry readiness')
            assert(width > height, 'Classic micro menu must have horizontal geometry')
            local _, firstY = CharacterMicroButton:GetCenter()
            local _, secondY = PlayerSpellsMicroButton:GetCenter()
            assert(firstY and secondY and math.abs(firstY - secondY) <= 1,
                'first microbuttons must share a horizontal row')
        "#).expect("unchanged Classic/micro-menu consumer result");
        assert!(warnings.is_empty(), "startup warnings retained: {warnings:?}");
    }
}

/// The captured account selected Ultrawide (frame-position-baseline-drift.md).
#[cfg(feature = "client-retail")]
#[test]
fn character_file_selects_the_first_saved_layout() {
    test_timeout! {
        let temp = tempfile::tempdir().expect("create isolated cache fixture");
        let env = WowLuaEnv::new().expect("fresh pre-addon environment");
        import_cache(&env, temp.path(), ACCOUNT_CACHE, CHARACTER_CACHE);
        load_whole_game_ui(&env);
        env.exec(r#"
            assert(C_EditMode.GetLayouts().activeLayout == 3)
            assert(EditModeManagerFrame:GetActiveLayoutInfo().layoutName == "Ultrawide")
        "#).expect("manager selects the captured layout");
    }
}

/// A game session that reads and writes the simulator copies in `root`.
fn start_saving_session(root: &Path) -> (WowLuaEnv, Option<SavedVariablesManager>) {
    let env = WowLuaEnv::new().expect("fresh environment");
    env.state().borrow_mut().player.active_spec_index = 1;
    let mut manager = SavedVariablesManager::with_storage_dir(root.join("local-sv"));
    manager.set_edit_mode_storage(EditModeStorage::ReadWrite);
    env.loader_env()
        .with_state(|state| manager.load_edit_mode_cache(state))
        .expect("load the Edit Mode copies");
    load_whole_game_ui(&env);
    (env, Some(manager))
}

const OPEN_NEW_LAYOUT_LUA: &str = r#"
    ShowUIPanel(EditModeManagerFrame)
    local layout = EditModePresetLayoutManager:GetCopyOfPresetLayouts()[1]
    local function change(system, index, values, point, x, y)
        for _, info in ipairs(layout.systems) do
            if info.system == system and info.systemIndex == index then
                for _, row in ipairs(info.settings) do row.value = values[row.setting] or row.value end
                if point then
                    info.isInDefaultPosition = false
                    info.anchorInfo = { point = point, relativeTo = "UIParent", relativePoint = point,
                        offsetX = x, offsetY = y }
                end
            end
        end
    end
"#;
const SAVE_NEW_LAYOUT_LUA: &str = r#"
    EditModeManagerFrame:MakeNewLayout(layout, Enum.EditModeLayoutType.Account, "Changed", false)
"#;

/// Save a layout with the original manager, close the session and start again.
fn restart_with_saved_layout(changes: &str) -> WowLuaEnv {
    let root = tempfile::tempdir().expect("isolated storage");
    let (mut env, mut manager) = start_saving_session(root.path());
    env.exec(&format!(
        "{OPEN_NEW_LAYOUT_LUA}{changes}{SAVE_NEW_LAYOUT_LUA}"
    ))
    .expect("save the layout with the original manager");
    env.finalize_session(&mut manager)
        .expect("close the session");
    drop(env);

    let (env, _manager) = start_saving_session(root.path());
    wow_ui_sim::startup::run_extra_update_ticks(&env, 3);
    env.exec("assert(EditModeManagerFrame:GetActiveLayoutInfo().layoutName == 'Changed')")
        .expect("the saved layout is active");
    env
}

/// Anchor and size of a frame that has one anchor.
fn place_and_size(env: &WowLuaEnv, frame: &str) -> String {
    env.eval(&format!(
        r#"
        local frame = {frame}
        local point, relative, relativePoint, x, y = frame:GetPoint(1)
        return ("%d %s %s %s %g %g %gx%g"):format(frame:GetNumPoints(), point, relative:GetName(),
            relativePoint, x, y, frame:GetWidth(), frame:GetHeight())
        "#
    ))
    .expect("read place and size")
}

#[test]
fn saved_chat_place_and_size_survive_a_restart() {
    test_timeout! {
        let env = restart_with_saved_layout(r#"
            local chat = Enum.EditModeChatFrameSetting
            change(Enum.EditModeSystem.ChatFrame, nil, {
                [chat.WidthHundreds] = 5, [chat.WidthTensAndOnes] = 12,
                [chat.HeightHundreds] = 2, [chat.HeightTensAndOnes] = 34,
            }, "BOTTOMLEFT", 300, 400)
        "#);
        assert_eq!(place_and_size(&env, "ChatFrame1"), "1 BOTTOMLEFT UIParent BOTTOMLEFT 300 400 512x234");
    }
}

/// Two rows of six 45x45 buttons with padding 2 are 280x92; 150% gives 420x138.
#[test]
fn saved_action_bar_rows_and_icon_size_survive_a_restart() {
    test_timeout! {
        let env = restart_with_saved_layout(r#"
            local bar = Enum.EditModeActionBarSetting
            change(Enum.EditModeSystem.ActionBar, Enum.EditModeActionBarSystemIndices.MainBar,
                { [bar.NumRows] = 2, [bar.IconSize] = 10 }, "CENTER", 100, 50)
        "#);
        assert_eq!(place_and_size(&env, "MainActionBar"), "1 CENTER UIParent CENTER 100 50 420x138");
        env.exec(r#"
            local first, last = MainActionBarButtonContainer1, MainActionBarButtonContainer12
            assert(MainActionBar:GetScale() == 1 and first:GetScale() == 1.5)
            assert(math.abs(first:GetLeft() * 1.5 - MainActionBar:GetLeft()) < 0.1, "first button")
            assert(math.abs(last:GetRight() * 1.5 - MainActionBar:GetRight()) < 0.1, "last button")
            assert(math.abs(last:GetTop() * 1.5 - MainActionBar:GetTop()) < 0.1, "second row")
        "#).expect("the buttons fill the bar");
    }
}

/// `anchorInfo` of the main bar in the Modern preset. Retail and PTR center the row of 562 on
/// MAIN_ACTION_BAR_OFFSET_X; Forever takes the place itself (Camelot constants).
#[cfg(not(feature = "client-wowforever"))]
const DEFAULT_MAIN_BAR: &str = "1 BOTTOMLEFT UIParent BOTTOM -281 45 562x45";
#[cfg(feature = "client-wowforever")]
const DEFAULT_MAIN_BAR: &str = "1 BOTTOMRIGHT MicroMenuContainer BOTTOMLEFT -4.5 -4 562x45";

/// Five members of 120x56 below the title of 14, and PartyFrame with 2 more on each side.
#[test]
fn saved_raid_style_party_size_survives_a_restart() {
    test_timeout! {
        let env = restart_with_saved_layout(r#"
            local unit = Enum.EditModeUnitFrameSetting
            change(Enum.EditModeSystem.UnitFrame, Enum.EditModeUnitFrameSystemIndices.Party, {
                [unit.UseRaidStylePartyFrames] = 1, [unit.FrameWidth] = 48, [unit.FrameHeight] = 20,
            })
        "#);
        let read_size = |frame: &str| -> String {
            env.eval(&format!("return ('%gx%g'):format({frame}:GetSize())")).expect("read size")
        };
        assert_eq!(read_size("CompactPartyFrameMember1"), "120x56");
        assert_eq!(read_size("CompactPartyFrame"), "120x294");
        assert_eq!(read_size("PartyFrame"), "124x296");
        assert_eq!(place_and_size(&env, "MainActionBar"), DEFAULT_MAIN_BAR);
        #[cfg(feature = "client-wowforever")]
        env.exec("assert(StanceBar:IsShown() and select(4, StanceBar:GetPoint(1)) == BOTTOM_ACTION_BAR_DEFAULT_OFFSET_X)")
            .expect("the stance bar has the indent of the preset");
        env.exec("A_Admin.SetPartySize(2) A_Admin.FireEvent('GROUP_ROSTER_UPDATE')")
            .expect("two members leave");
        wow_ui_sim::startup::run_extra_update_ticks(&env, 1);
        assert_eq!(read_size("CompactPartyFrame"), "120x182");
    }
}

fn assert_startup_consumer_layout(env: &WowLuaEnv) {
    env.exec(
        r#"
        assert(EditModeManagerFrame:GetActiveLayoutInfo().layoutName == "Classic",
            "original startup consumer selects cached Classic")
        "#,
    )
    .expect("original startup consumer selects cached Classic");
}

fn call_original_layout_selector(env: &WowLuaEnv) -> i32 {
    env.eval(
        r#"
        local presetCount = #EditModePresetLayoutManager:GetCopyOfPresetLayouts()
        local savedIndex = presetCount + 2
        EditModeManagerFrame:SelectLayout(savedIndex)
        return savedIndex
        "#,
    )
    .expect("call original EditMode layout selector")
}

fn switch_to_saved_layout_after_startup(env: &WowLuaEnv) {
    assert_startup_consumer_layout(env);
    let saved_index = call_original_layout_selector(env);
    let active: i32 = env
        .eval("return C_EditMode.GetLayouts().activeLayout")
        .expect("read active after original selector");
    assert_eq!(
        active, saved_index,
        "original selector stores the combined index"
    );
    dispatch_specialization_change(env);
    env.exec(
        r#"
        assert(EditModeManagerFrame:GetActiveLayoutInfo().layoutName == "Widescreen",
            "original manager applies the saved layout after specialization change")
        "#,
    )
    .expect("original EditMode layout switch");
}

#[test]
fn original_edit_mode_consumer_switches_to_saved_layout_after_startup() {
    test_timeout! {
        let temp = tempfile::tempdir().expect("create isolated cache fixture");
        let env = WowLuaEnv::new().expect("fresh pre-addon environment");
        import_cache(&env, temp.path(), ACCOUNT_CACHE, CLASSIC_CHARACTER_CACHE);
        load_whole_game_ui(&env);
        open_edit_mode_through_game_menu(&env);
        switch_to_saved_layout_after_startup(&env);
    }
}

fn open_new_layout_dialog(env: &WowLuaEnv) -> Vec<String> {
    crate::common::panel_fixtures::clear_recorded_lua_errors(env);
    env.exec(
        r#"
        local function menuRow(text)
            local f = EnumerateFrames()
            while f do
                if f:IsVisible() and f:IsObjectType('Button') then
                    if f:GetText() == text then return f end
                    for _, region in ipairs({f:GetRegions()}) do
                        if region:IsObjectType('FontString') and region:GetText() == text then return f end
                    end
                end
                f = EnumerateFrames(f)
            end
        end
        local frame = EditModeManagerFrame
        frame.LayoutDropdown:OpenMenu()
        A_Admin.AdvanceTime(.3)
        local row = assert(menuRow(EditModeLayoutManagerUtil.GetNewLayoutText(false)), 'New Layout row missing')
        row:Click('LeftButton')
        A_Admin.AdvanceTime(.3)
        "#,
    )
    .expect("real New Layout dropdown action executes");
    crate::common::panel_fixtures::recorded_lua_errors(env)
}

#[test]
fn empty_cache_edit_mode_opens_through_game_menu() {
    test_timeout! {
        // VERIFIED (item 55): a new account has layout 1 active.
        let env = WowLuaEnv::new().expect("fresh pre-addon environment");
        load_whole_game_ui(&env);
        env.exec(r#"
            assert(C_EditMode.GetLayouts().activeLayout == 1)
            local modern = EditModePresetLayoutManager:GetCopyOfPresetLayouts()[1]
            assert(EditModeManagerFrame:GetActiveLayoutInfo().layoutName == modern.layoutName)
            A_Admin.SetManualClock(100)
        "#).expect("manager selects the first preset");
        open_edit_mode_through_game_menu(&env);
        let errors = open_new_layout_dialog(&env);
        assert!(errors.is_empty(), "New Layout errors: {errors:?}");
        env.exec("assert(EditModeLayoutDialog:IsShown() and C_EditMode.GetLayouts().activeLayout == 1)")
            .expect("New Layout dialog opens for the active preset");
    }
}
