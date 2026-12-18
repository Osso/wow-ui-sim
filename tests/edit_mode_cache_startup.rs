//! File-cache import before whole Game startup; no mocked EditMode consumer.
#![cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]

use std::path::Path;
use std::process::Command;
use wow_ui_sim::loader::{
    StartupAddonLoadKind, discover_blizzard_startup_addons_for_screen, load_startup_addon,
};
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::saved_variables::{SavedVariablesManager, WtfConfig};
use wow_ui_sim::screen::ScreenKind;

#[path = "common/bounded_process.rs"]
mod bounded_process;

#[cfg(feature = "client-wowforever")]
const ACCOUNT_CACHE: &[u8] =
    include_bytes!("fixtures/frame_position_replay/edit-mode-cache-account-forever.txt");
#[cfg(not(feature = "client-wowforever"))]
const ACCOUNT_CACHE: &[u8] =
    include_bytes!("fixtures/frame_position_replay/edit-mode-cache-account.txt");
#[cfg(feature = "client-wowforever")]
const FIRST_LAYOUT_TOKENS: usize = 457;
#[cfg(not(feature = "client-wowforever"))]
const FIRST_LAYOUT_TOKENS: usize = 561;
const CHARACTER_CACHE: &[u8] = b"2 2 2 2 0\0";
const MISALIGNED_CHARACTER_CACHE: &[u8] = b"2 2 2 4 0\0";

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
                assert(layouts[1].layoutName == '{name}' and #layouts[1].systems == 52,
                    'complete first layout must survive')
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
        stderr.contains("EditMode account cache declares layout rows that are missing"),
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
        let text = text.replace("Ultrawide", "LayoutOne").replace("Widescreen", "LayoutTwo");
        let temp = tempfile::tempdir().expect("isolated cache");
        let env = WowLuaEnv::new().expect("fresh environment");
        import_cache(&env, temp.path(), text.as_bytes(), CHARACTER_CACHE);
        load_whole_game_ui(&env);
        dispatch_specialization_change(&env);
        env.exec(r#"
            local layouts = C_EditMode.GetLayouts().layouts
            assert(#layouts == 2, 'both saved layouts')
            assert(layouts[1].layoutName == 'LayoutOne' and #layouts[1].systems == 52)
            assert(layouts[2].layoutName == 'LayoutTwo' and #layouts[2].systems == 52)
            local presets = EditModePresetLayoutManager:GetCopyOfPresetLayouts()
            assert(#EditModeManagerFrame.layoutInfo.layouts == #presets + 2,
                'presets and saved layouts')
            assert(PlayerFrame:GetNumPoints() > 0, 'PlayerFrame must retain anchors')
        "#).expect("original EditMode manager initialization");
    }
}

// Forever micro-button row differs from Retail; selection kept as before lt-cd7b.
#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn native_preset_index_two_keeps_classic_and_horizontal_micro_menu() {
    test_timeout! {
        let temp = tempfile::tempdir().expect("create isolated cache fixture");
        let env = WowLuaEnv::new().expect("fresh pre-addon environment");
        env.set_display_size(1920.0, 1080.0).expect("display input");
        import_cache(&env, temp.path(), ACCOUNT_CACHE, CHARACTER_CACHE);
        env.exec("assert(C_EditMode.GetLayouts().activeLayout == 2, 'native cache-index readiness')")
            .expect("unaltered character-cache active index");
        let warnings = load_whole_game_ui(&env);
        env.exec(r#"
            local layout = EditModeManagerFrame:GetActiveLayoutInfo()
            local classic = EditModePresetLayoutManager:GetCopyOfPresetLayouts()[2]
            assert(layout.layoutName == classic.layoutName,
                'native cached preset index 2 must select Classic, not saved Widescreen')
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

fn assert_startup_consumer_layout(env: &WowLuaEnv) {
    if cfg!(feature = "client-wowforever") {
        env.exec(
            r#"
            assert(C_EditMode.GetLayouts().activeLayout == 0,
                "Forever selected 2 publishes preferred 0")
            assert(EditModeManagerFrame:GetActiveLayoutInfo() == nil,
                "preferred 0 has no row 0")
            "#,
        )
        .expect("original Forever startup consumer selection");
        return;
    }
    env.exec(
        r#"
        assert(EditModeManagerFrame:GetActiveLayoutInfo().layoutName == "Classic",
            "original startup consumer selects cached Classic")
        "#,
    )
    .expect("original startup consumer selects cached Classic");
}

fn call_original_layout_selector(env: &WowLuaEnv) -> (bool, String, i32) {
    env.eval(
        r#"
        local presetCount = #EditModePresetLayoutManager:GetCopyOfPresetLayouts()
        local savedIndex = presetCount + 2
        local ok, err = pcall(
            EditModeManagerFrame.SelectLayout,
            EditModeManagerFrame,
            savedIndex
        )
        return ok, tostring(err or ""), savedIndex
        "#,
    )
    .expect("call original EditMode layout selector")
}

fn assert_original_selector_result(ok: bool, error: &str) {
    if cfg!(feature = "client-wowforever") {
        eprintln!("KNOWN GAP (native SetActiveLayout notification timing UNKNOWN): {error}");
        assert!(!ok, "Forever original selector hits the recorded gap");
        assert!(
            error.contains("EditModeManager.lua:") && error.contains("nil value"),
            "observable manager notify error: {error}"
        );
        return;
    }
    assert!(ok, "original selector succeeds: {error}");
}

fn switch_to_saved_layout_after_startup(env: &WowLuaEnv) {
    assert_startup_consumer_layout(env);
    let (ok, error, saved_index) = call_original_layout_selector(env);
    assert_original_selector_result(ok, &error);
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
        import_cache(&env, temp.path(), ACCOUNT_CACHE, MISALIGNED_CHARACTER_CACHE);
        load_whole_game_ui(&env);
        open_edit_mode_through_game_menu(&env);
        switch_to_saved_layout_after_startup(&env);
    }
}

fn open_new_layout_dialog_from_empty_cache(env: &WowLuaEnv) -> Vec<String> {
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

fn assert_empty_cache_new_layout_gap(env: &WowLuaEnv) {
    let errors = open_new_layout_dialog_from_empty_cache(env);
    eprintln!("KNOWN GAP (UNKNOWN native empty-cache choice): {errors:?}");
    // KNOWN GAP: UNKNOWN native empty-cache choice; no value is invented.
    assert!(
        errors.iter().any(|error| {
            error.contains("EditModeManager.lua:")
                && error.contains("attempt to index local 'layout' (a nil value)")
        }),
        "UNKNOWN native empty-cache manager choice must expose the nil layout error, got {errors:?}"
    );
}

#[test]
fn empty_cache_edit_mode_opens_through_game_menu() {
    test_timeout! {
        // VERIFIED (Q7): raw active is 0 on an empty cache. No fallback
        // preset selection is invented for the manager copy.
        let env = WowLuaEnv::new().expect("fresh pre-addon environment");
        load_whole_game_ui(&env);
        let raw: i32 = env
            .eval("return C_EditMode.GetLayouts().activeLayout")
            .expect("raw unset active");
        assert_eq!(raw, 0, "VERIFIED (Q7): unset active is 0");
        env.exec(
            "assert(EditModeManagerFrame.layoutInfo.activeLayout == 0, \
             'manager copy keeps the unmodified raw sentinel')",
        )
        .expect("no manager-copy sentinel remap");
        env.exec("A_Admin.SetManualClock(100)")
            .expect("fixed clock for dropdown actions");
        open_edit_mode_through_game_menu(&env);
        assert_empty_cache_new_layout_gap(&env);
        let after: i32 = env
            .eval("return C_EditMode.GetLayouts().activeLayout")
            .expect("raw unset active after opening");
        assert_eq!(after, 0, "opening Edit Mode does not invent activeLayout");
    }
}
