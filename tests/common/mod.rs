//! Shared test helpers.

include!("profile_fixtures.rs");

#[cfg(feature = "client-wrath")]
pub mod action_bar_fixture;
pub mod addon_coverage_baseline;
pub mod api_documentation;
pub mod api_surface_probe;
pub mod area_points;
pub mod auction_fixtures;
#[cfg(feature = "retail-12-1-0")]
pub mod aura_container_harness;
pub mod blizzard_addon_harness;
pub mod blizzard_addon_manifest;
pub mod collection_rows;
pub mod cpu_timer;
mod event_helpers;
pub mod event_log;
pub mod example_activities;
pub mod game_menu_fixture;
pub mod grouped_fixture;
pub mod guild;
#[cfg(modern_retail_api)]
pub mod housing_market;
pub mod item_use;
pub mod lua_error_assertions;
pub mod named_spells;
pub mod panel_fixtures;
#[cfg(modern_retail_api)]
pub mod placed_decor;
pub mod player_cast;
#[cfg(target_os = "linux")]
pub(crate) mod prefork_process;
#[cfg(feature = "client-retail")]
pub(crate) mod publication_sweep;
pub mod spell_tooltip;
#[cfg(feature = "client-retail")]
pub mod store_catalog_fixture;
#[cfg(feature = "client-retail")]
pub(crate) mod sweep_registers;
#[cfg(target_os = "linux")]
pub(crate) mod timeout_reexec;
#[cfg(modern_retail_api)]
pub mod unit_name_consumer;
#[cfg(not(modern_retail_api))]
pub mod watched_faction;
mod watched_reputation;
pub(crate) mod workload_gate;
mod workload_gate_core;
pub mod wowless_loader_fixture;
pub mod wrath_achievement_fixtures;
pub mod wrath_autocomplete;
pub mod wrath_watch_fixture;

use std::ops::Deref;
use std::path::{Path, PathBuf};
use wow_ui_sim::loader::{find_toc_file, load_addon};
use wow_ui_sim::lua_api::WowLuaEnv;

/// Start or end the state of the XML inside `<ScopedModifier forbidden="true">`.
pub fn set_xml_forbidden_scope(env: &WowLuaEnv, active: bool) {
    let scope = active.then_some(wow_ui_sim::widget::ForbiddenCreation::XmlScope);
    env.state().borrow_mut().widgets.forbidden_creation = scope;
}

/// Declare bindings as a client's binding file does, for a test that does not
/// load the Blizzard UI: load a `Bindings.xml` that holds `declarations`.
pub fn declare_bindings(env: &WowLuaEnv, declarations: &str) {
    let directory = tempfile::tempdir().expect("temporary addon directory");
    let toc = directory.path().join("DeclaredBindings.toc");
    std::fs::write(
        directory.path().join("Bindings.xml"),
        format!("<Bindings>{declarations}</Bindings>"),
    )
    .expect("write binding file");
    std::fs::write(&toc, "## AllowLoad: 1\nBindings.xml\n").expect("write TOC");
    load_addon(&env.loader_env(), &toc).expect("load bindings");
}

/// Type `text` into the EditBox that the Lua expression `field` names, as a player does: a
/// box flagged by `SetSecurityDisableSetText` rejects Lua writes. Shows the box and its
/// ancestors first, because only a visible box takes the focus.
#[cfg(not(feature = "client-wrath"))]
pub fn type_into_editbox(env: &WowLuaEnv, field: &str, text: &str) {
    env.exec(&format!(
        "local box = {field}
         local function show(region)
             if region then show(region:GetParent()); region:Show() end
         end
         show(box)
         box:SetFocus()
         assert(box:HasFocus(), 'no focus on {field}')"
    ))
    .expect("focus the EditBox");
    env.send_key_press("A", Some(text)).expect("type the text");
}

/// Construct the headless environment used by cursor consumer fixtures.
pub fn new_headless_cursor_env() -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("create headless cursor environment");
    let fonts = wow_ui_sim::render::font::WowFontSystem::new_without_casc();
    env.set_font_system(std::rc::Rc::new(std::cell::RefCell::new(fonts)));
    env
}

/// Expose the active profile's private-aura API route to Lua behavior fixtures.
pub fn install_private_aura_api_alias(env: &WowLuaEnv) {
    let namespace = if cfg!(feature = "client-wrath") {
        "C_UnitAurasPrivate"
    } else {
        "__secureenv.C_UnitAurasPrivate"
    };
    env.exec(&format!("SecurePrivateAuras = {namespace}"))
        .expect("install private-aura API fixture alias");
}

/// Run a test closure with a per-call timeout.
/// Default 120s — enough for full Blizzard UI load + test logic.
#[cfg(target_os = "linux")]
pub fn with_timeout<F: FnOnce() + Send + 'static>(secs: u64, f: F) {
    timeout_reexec::run(secs, workload_gate::Mode::Shared, f);
}

#[cfg(target_os = "linux")]
pub fn with_performance_timeout<F: FnOnce() + Send + 'static>(secs: u64, f: F) {
    timeout_reexec::run(secs, workload_gate::Mode::Exclusive, f);
}

#[cfg(target_os = "linux")]
pub(crate) const TIMEOUT_FIXTURE_CAPACITY_ENV: &str = "WOW_SIM_TIMEOUT_FIXTURE_CAPACITY";

#[cfg(target_os = "linux")]
pub(crate) fn with_timeout_fixture_capacity<T>(body: impl FnOnce() -> T) -> T {
    workload_gate::with_lock(workload_gate::Mode::Exclusive, body)
}

#[cfg(target_os = "linux")]
pub(crate) fn with_performance_timeout_at<F: FnOnce() + Send + 'static>(
    secs: u64,
    path: &Path,
    f: F,
) {
    timeout_reexec::run_at(secs, path, workload_gate::Mode::Exclusive, f);
}

#[cfg(not(target_os = "linux"))]
pub fn with_timeout<F: FnOnce() + Send + 'static>(secs: u64, f: F) {
    let (tx, rx) = std::sync::mpsc::channel();
    let handle = std::thread::spawn(move || {
        f();
        let _ = tx.send(());
    });
    match rx.recv_timeout(std::time::Duration::from_secs(secs)) {
        Ok(()) => handle.join().expect("test thread panicked"),
        Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {
            panic!("test timed out after {secs}s")
        }
        Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => {
            handle.join().expect("test thread panicked")
        }
    }
}

#[cfg(not(target_os = "linux"))]
pub fn with_performance_timeout<F: FnOnce() + Send + 'static>(secs: u64, f: F) {
    with_timeout(secs, f);
}

/// Run an ordinary expensive workload alongside other shared workloads.
pub fn with_shared_workload<T>(f: impl FnOnce() -> T) -> T {
    workload_gate::with_lock(workload_gate::Mode::Shared, f)
}

/// Run a performance workload without competing test processes.
pub fn with_exclusive_workload<T>(f: impl FnOnce() -> T) -> T {
    workload_gate::with_lock(workload_gate::Mode::Exclusive, f)
}

/// Existing full-UI call sites are ordinary shared workloads.
pub fn with_perf_lock<T>(f: impl FnOnce() -> T) -> T {
    with_shared_workload(f)
}

/// Keep a `WowLuaEnv` under the shared workload gate for the lifetime of a test.
pub struct LockedEnv {
    _permit: workload_gate::Permit,
    env: WowLuaEnv,
}

pub fn lock_env(build: impl FnOnce() -> WowLuaEnv) -> LockedEnv {
    let permit = workload_gate::acquire(workload_gate::Mode::Shared)
        .unwrap_or_else(|error| panic!("acquire shared workload gate: {error}"));
    let env = build();
    LockedEnv {
        _permit: permit,
        env,
    }
}

impl Deref for LockedEnv {
    type Target = WowLuaEnv;

    fn deref(&self) -> &Self::Target {
        &self.env
    }
}

#[macro_export]
macro_rules! prefork_full_ui_case {
    (fn $name:ident($env:ident: &WowLuaEnv) $body:block) => {
        pub(crate) mod $name {
            use super::*;

            pub(crate) fn run($env: &WowLuaEnv) $body
        }
    };
}

/// Emit a prefork case for an explicit fixture group, not the generated Game registry.
#[macro_export]
macro_rules! prefork_fixture_case {
    ($($case:tt)*) => {
        prefork_full_ui_case! { $($case)* }
    };
}

/// Convenience macro: wraps a test body with a 120s timeout.
///
/// ```ignore
/// #[test]
/// fn my_test() {
///     test_timeout! {
///         let env = WowLuaEnv::new().unwrap();
///         // ... test body ...
///     }
/// }
/// ```
#[macro_export]
macro_rules! test_timeout {
    ($($body:tt)*) => {
        $crate::common::with_timeout(120, move || { $($body)* })
    };
}

/// Run a performance test under the existing 120-second child timeout.
#[macro_export]
macro_rules! perf_test_timeout {
    ($($body:tt)*) => {
        $crate::common::with_performance_timeout(120, move || { $($body)* })
    };
}

/// Keeps test GPU resources inside the headless renderer's lifetime lock.
#[cfg(feature = "gui")]
pub struct TestGpuDevice {
    pub device: wgpu::Device,
    pub queue: wgpu::Queue,
    // Fields drop in declaration order: release the lock after GPU handles.
    _lifetime: std::sync::MutexGuard<'static, ()>,
}

/// Try to create a wgpu device for GPU tests.
/// Returns None if no adapter is available (e.g., headless CI).
#[cfg(feature = "gui")]
pub fn try_create_gpu_device() -> Option<TestGpuDevice> {
    let lifetime = sim_gui::render::headless::lock_gpu_device_lifetime();
    let instance = wgpu::Instance::new(&wgpu::InstanceDescriptor {
        backends: wgpu::Backends::all(),
        ..Default::default()
    });

    let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
        power_preference: wgpu::PowerPreference::LowPower,
        compatible_surface: None,
        force_fallback_adapter: false,
    }))
    .ok()?;

    eprintln!("test GPU adapter: {:?}", adapter.get_info());
    let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
        label: Some("Test GPU Device"),
        ..Default::default()
    }))
    .ok()?;

    Some(TestGpuDevice {
        device,
        queue,
        _lifetime: lifetime,
    })
}

/// Rows that a message frame holds. A plain `MessageFrame` has no Lua reader for them.
pub fn message_texts(env: &WowLuaEnv, name: &str) -> Vec<String> {
    let sim = env.state().borrow();
    let id = sim.widgets.get_id_by_name(name).unwrap();
    let messages = &sim.message_frames[&id].messages;
    messages
        .iter()
        .map(|message| message.text.clone())
        .collect()
}

#[cfg(feature = "client-retail")]
pub fn assert_ui_globals(env: &WowLuaEnv, present: &[&str], tables: &[&str]) {
    for name in present {
        let exists: bool = env.eval(&format!("return _G.{name} ~= nil")).unwrap();
        assert!(exists, "missing UI global: {name}");
    }
    for name in tables {
        let kind: String = env.eval(&format!("return type(_G.{name})")).unwrap();
        assert_eq!(kind, "table", "UI global: {name}");
    }
}

/// Load the vendor `Color.lua`, which creates the colour globals from the
/// GlobalColor rows. Wrath has no rows and has them from startup.
pub fn load_color_globals(env: &WowLuaEnv) {
    use wow_ui_sim::client_profile::{ACTIVE, ClientProfile};
    if ACTIVE != ClientProfile::Wrath {
        let ui = blizzard_ui_dir();
        load_blizzard_addon_lua_files(env, &ui, "Blizzard_SharedXMLBase", &["Color.lua"]);
    }
}

/// Active profile's `AddOns` directory, resolved by production code.
pub fn blizzard_ui_dir() -> PathBuf {
    wow_ui_sim::client_profile::blizzard_ui_addons_dir_under(std::path::Path::new(env!(
        "WOW_UI_SIM_TEST_SOURCE_ROOT"
    )))
}

/// Root of the Blizzard UI cache, holding one subdirectory per client profile.
///
/// Resolved by production code, so tests read the same tree as the loader on
/// every platform (`%LOCALAPPDATA%` on Windows, `~/.cache` on Linux).
pub fn blizzard_ui_cache_root() -> PathBuf {
    wow_ui_sim::blizzard_ui_sync::default_cache_root_path()
        .expect("Blizzard UI cache root should be resolvable")
}

/// Active profile's cache directory (`<root>/<profile>`), which holds `AddOns`
/// and, for profiles that predate split addons, `FrameXML`.
pub fn blizzard_ui_cache_profile_dir() -> PathBuf {
    blizzard_ui_cache_root().join(wow_ui_sim::client_profile::ACTIVE.cache_subdir())
}

pub fn load_required_blizzard_addon(env: &WowLuaEnv, ui: &Path, addon_name: &str) {
    let addon_dir = ui.join(addon_name);
    let toc_path = find_toc_file(&addon_dir).unwrap_or_else(|| {
        panic!(
            "required Blizzard addon `{addon_name}` has no compatible TOC under {}",
            addon_dir.display()
        )
    });
    load_addon(&env.loader_env(), &toc_path).unwrap_or_else(|error| {
        panic!(
            "failed to load required Blizzard addon `{addon_name}` from {}: {error}",
            toc_path.display()
        )
    });
}

/// Load one Blizzard addon's public bootstrap publisher without loading its LoD UI.
pub fn load_blizzard_addon_bootstrap(
    env: &WowLuaEnv,
    ui: &Path,
    addon_name: &str,
    bootstrap_file: &str,
) {
    exec_addon_lua_file(
        env,
        addon_name,
        create_addon_table(env, addon_name),
        &ui.join(addon_name).join(bootstrap_file),
    );
}

/// Load named Lua files of one Blizzard addon the way `load_addon` does: every file
/// receives the addon name and one private addon table as varargs, shares that table,
/// and loads in TOC order. A name the active profile's TOC does not declare is not
/// loaded, so profile-specific producers (`[Family]`/`[Game]` variants) resolve without
/// per-profile test code; the files a test depends on still fail loudly when missing.
pub fn load_blizzard_addon_lua_files(env: &WowLuaEnv, ui: &Path, addon_name: &str, files: &[&str]) {
    let addon_dir = ui.join(addon_name);
    let toc_path = find_toc_file(&addon_dir).unwrap_or_else(|| {
        panic!(
            "required Blizzard addon `{addon_name}` has no compatible TOC under {}",
            addon_dir.display()
        )
    });
    let toc = wow_ui_sim::toc::TocFile::from_file(&toc_path)
        .unwrap_or_else(|error| panic!("failed to parse {}: {error}", toc_path.display()));
    let wanted: Vec<String> = files.iter().map(|file| addon_path_key(file)).collect();
    let addon_table = create_addon_table(env, addon_name);
    for entry in &toc.files {
        let relative = addon_path_key(&entry.to_string_lossy());
        if !wanted
            .iter()
            .any(|file| relative == *file || relative.ends_with(&format!("/{file}")))
        {
            continue;
        }
        exec_addon_lua_file(env, addon_name, addon_table, &addon_dir.join(entry));
    }
}

/// Compare addon file names the way the loader resolves them: separators are `/` and
/// case does not matter.
fn addon_path_key(path: &str) -> String {
    path.replace('\\', "/").to_ascii_lowercase()
}

fn create_addon_table(env: &WowLuaEnv, addon_name: &str) -> rilua::Val {
    env.create_addon_table()
        .unwrap_or_else(|error| panic!("failed to create addon table for {addon_name}: {error}"))
}

fn exec_addon_lua_file(env: &WowLuaEnv, addon_name: &str, addon_table: rilua::Val, path: &Path) {
    let source = std::fs::read_to_string(path)
        .unwrap_or_else(|error| panic!("failed to read {}: {error}", path.display()));
    let chunk_name = path.display().to_string();
    env.loader_env()
        .exec_with_varargs(&source, &chunk_name, addon_name, addon_table)
        .unwrap_or_else(|error| panic!("failed to load {}: {error}", path.display()));
}

/// Load an addon's public publisher, keeping its LoD frame unloaded.
/// A client whose manifest does not list the file has no publisher to load.
pub fn load_listed_addon_bootstrap(env: &WowLuaEnv, ui: &Path, addon: &str, file: &str) {
    let listed = format!("{addon}/{file}");
    if wow_ui_sim::blizzard_ui_sync::manifest_entries().any(|entry| entry == listed) {
        load_blizzard_addon_bootstrap(env, ui, addon, file);
    }
}

/// Load only the current Click Binding public publisher.
pub fn load_click_binding_bootstrap(env: &WowLuaEnv, ui: &Path) {
    load_listed_addon_bootstrap(
        env,
        ui,
        "Blizzard_ClickBindingUI",
        "Blizzard_ClickBindingUI_Bootstrap.lua",
    );
}

/// Parse the native core inventory for profiles predating modular Blizzard addons.
pub fn native_framexml_toc() -> wow_ui_sim::toc::TocFile {
    let path = wow_ui_sim::client_profile::blizzard_ui_framexml_toc()
        .expect("native FrameXML cache should be synced");
    wow_ui_sim::toc::TocFile::from_file(&path).expect("native FrameXML TOC should parse")
}

/// Match production's top-level FrameXML load before discovering split addons.
pub fn load_profile_framexml(env: &WowLuaEnv) {
    if let Some(toc) = wow_ui_sim::client_profile::blizzard_ui_framexml_toc() {
        load_addon(&env.loader_env(), &toc).expect("native FrameXML should load");
    }
}

/// Load the client's restricted environment. The `SecureHandler*` and state
/// driver globals exist only through these vendor files.
#[cfg(not(feature = "client-wrath"))]
pub fn restricted_addon_env() -> WowLuaEnv {
    let roots = ["Blizzard_RestrictedAddOnEnvironment"];
    blizzard_addon_harness::build_blizzard_addon_closure_env(&blizzard_ui_dir(), &roots, &[]).0
}

/// Wrath loads these files from FrameXML.
#[cfg(feature = "client-wrath")]
pub fn restricted_addon_env() -> WowLuaEnv {
    let env = blizzard_addon_harness::new_blizzard_addon_env(&blizzard_ui_dir());
    load_profile_framexml(&env);
    env
}

/// Explicit Forever scenario: the player has no outfits. Camelot's spellbook
/// creates a transmog category (Camelot/SpellBook/Blizzard_SpellBookFrame.lua:138+).
/// Transmog is not available in this scenario (Blizzard_SpellBookCategory.lua:506+).
#[cfg(feature = "client-wowforever")]
pub fn supply_empty_forever_spellbook_outfits(env: &WowLuaEnv) {
    env.exec("A_Admin.SetGameRule('TransmogEnabled', nil)")
        .expect("remove the transmog rule");
    let mut state = env.state().borrow_mut();
    state.transmog_outfit_catalog.entries.clear();
}

#[cfg(not(feature = "client-wowforever"))]
pub fn supply_empty_forever_spellbook_outfits(_env: &WowLuaEnv) {}

/// Match production's game-screen startup stream, including bootstrap-only roots.
/// Forever's CharacterFrame hides StatisticsFrame on every tab change; its
/// Blizzard_Statistics.toc:2-3 is an eager Camelot root, not a UIPanels dependency.
/// Load one LoD addon's selected `[Bootstrap]` file through the production
/// startup path, marking its bootstrap phase complete for later full loads.
pub fn load_startup_addon_bootstrap(env: &WowLuaEnv, ui: &Path, addon_name: &str) {
    let addon_dir = ui.join(addon_name);
    let Some(toc_path) = find_toc_file(&addon_dir) else {
        return;
    };
    wow_ui_sim::loader::load_startup_addon(
        &env.loader_env(),
        &toc_path,
        wow_ui_sim::loader::StartupAddonLoadKind::BootstrapOnly,
        None,
    )
    .unwrap_or_else(|error| panic!("load {addon_name} startup bootstrap: {error}"));
}

/// Start the bootstrap-only addons of the current screen after a fixture loaded the eager ones through
/// `discover_blizzard_addons*`. The login handlers call functions from these files, for
/// example `TimeManager_LoadUI`. Clients without `[Bootstrap]` TOCs have none.
pub fn load_startup_bootstraps(env: &WowLuaEnv) {
    use wow_ui_sim::loader::{
        StartupAddonLoadKind, discover_blizzard_startup_addons_for_screen, load_startup_addon,
    };
    let screen = env.state().borrow().screen_kind;
    for addon in discover_blizzard_startup_addons_for_screen(&blizzard_ui_dir(), screen) {
        if addon.kind == StartupAddonLoadKind::BootstrapOnly {
            load_startup_addon(&env.loader_env(), &addon.toc_path, addon.kind, None)
                .unwrap_or_else(|error| panic!("start {} bootstrap: {error}", addon.name));
        }
    }
}

pub fn load_game_startup_inventory(env: &WowLuaEnv) {
    load_game_startup_inventory_with(env, |_, _| {});
}

/// `before_load` runs before each addon.
pub fn load_game_startup_inventory_with(
    env: &WowLuaEnv,
    mut before_load: impl FnMut(&WowLuaEnv, &wow_ui_sim::loader::StartupAddon),
) {
    use wow_ui_sim::loader::discover_blizzard_startup_addons_for_screen;
    let ui = blizzard_ui_dir();
    env.set_screen_mode(wow_ui_sim::screen::ScreenKind::Game);
    blizzard_addon_harness::register_load_with_followers(env, &ui);
    load_profile_framexml(env);
    for addon in
        discover_blizzard_startup_addons_for_screen(&ui, wow_ui_sim::screen::ScreenKind::Game)
    {
        before_load(env, &addon);
        // As in production, a LoadWith follower can be loaded before its own turn.
        if blizzard_addon_harness::is_addon_loaded(env, &addon.name) {
            continue;
        }
        load_startup_addon_as_production(env, &addon.name, &addon.toc_path, addon.kind);
    }
    env.sync_string_metatable_to_global_string();
}

/// Load one startup addon and give it one `ADDON_LOADED`: the loader fires it on some
/// clients, else the caller does (wow_sim/addon_loading.rs).
pub fn load_startup_addon_as_production(
    env: &WowLuaEnv,
    name: &str,
    toc_path: &Path,
    kind: wow_ui_sim::loader::StartupAddonLoadKind,
) -> wow_ui_sim::loader::LoadResult {
    use wow_ui_sim::loader::{
        StartupAddonLoadKind, fires_addon_loaded_before_followers, load_startup_addon,
    };
    let result = load_startup_addon(&env.loader_env(), toc_path, kind, None)
        .unwrap_or_else(|error| panic!("load startup {name}: {error}"));
    if kind == StartupAddonLoadKind::Full && !fires_addon_loaded_before_followers() {
        fire_original_addon_loaded(env, name);
    }
    result
}

/// Classic profiles and Forever load production's selected startup TOCs, not
/// a Retail-shaped addon list: Forever's Camelot `[Game]` variants select
/// different owners (Blizzard_ActionBar.toc MainMenuBarEndCaps, Blizzard_Minimap).
/// Returns true when the fixture needs no hand-written addon list.
pub fn load_non_retail_game_startup_inventory(env: &WowLuaEnv) -> bool {
    if wow_ui_sim::client_profile::ACTIVE != wow_ui_sim::client_profile::ClientProfile::WowForever {
        return load_classic_game_startup_inventory(env);
    }
    load_game_startup_inventory(env);
    true
}

/// The session starts with the saved gamepad style. Call this before the UI files load.
#[cfg(feature = "client-wowforever")]
pub fn start_in_gamepad_style(env: &WowLuaEnv) {
    let mut state = env.state().borrow_mut();
    state.cvars.set_imported("InputDeviceInterfaceStyle", "1");
    state.apply_requested_interface_style();
}

/// Production game-screen startup (inventory, addon load, startup events).
#[cfg(feature = "client-wowforever")]
pub fn forever_game_env() -> WowLuaEnv {
    forever_game_env_with(|_| {})
}

/// [`forever_game_env`] with a step before the UI files load.
#[cfg(feature = "client-wowforever")]
pub fn forever_game_env_with(prepare: impl FnOnce(&WowLuaEnv)) -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("create Forever Lua environment");
    prepare(&env);
    load_game_startup_inventory(&env);
    env.sync_addon_names_to_lua();
    let game = wow_ui_sim::screen::ScreenKind::Game;
    wow_ui_sim::startup::fire_startup_events_for_screen(&env, game);
    env
}

/// Local third-party addon TOC under the gitignored `Interface/AddOns/*`
/// (`.gitignore:8`). A checkout without it cannot run the consumer, so the
/// caller skips with an explicit log line naming the missing path.
#[cfg(feature = "client-wowforever")]
pub fn local_addon_toc_or_skip(test: &str, addon: &str) -> Option<PathBuf> {
    let toc = Path::new(env!("WOW_UI_SIM_TEST_SOURCE_ROOT"))
        .join("Interface/AddOns")
        .join(addon)
        .join(format!("{addon}.toc"));
    if toc.is_file() {
        return Some(toc);
    }
    eprintln!(
        "SKIPPED {test}: local addon TOC {} is absent (gitignored, not part of the repository)",
        toc.display()
    );
    None
}

pub fn is_classic_ui_profile() -> bool {
    matches!(
        wow_ui_sim::client_profile::ACTIVE,
        wow_ui_sim::client_profile::ClientProfile::Mists
            | wow_ui_sim::client_profile::ClientProfile::Era
            | wow_ui_sim::client_profile::ClientProfile::Anniversary
    )
}

/// Use production's selected startup TOCs for the three Classic profiles.
/// Return true when the fixture no longer needs a hand-written addon list.
pub fn load_classic_game_startup_inventory(env: &WowLuaEnv) -> bool {
    if !is_classic_ui_profile() {
        return false;
    }
    load_game_startup_inventory(env);
    true
}

/// Load the active profile's native panel templates, not a synthetic replacement.
pub fn env_with_shared_xml() -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("Failed to create Lua environment");
    if wow_ui_sim::client_profile::ACTIVE == wow_ui_sim::client_profile::ClientProfile::Wrath {
        load_wrath_panel_templates(&env);
    } else {
        let ui = blizzard_ui_dir();
        load_required_blizzard_addon(&env, &ui, "Blizzard_SharedXMLBase");
        load_required_blizzard_addon(&env, &ui, "Blizzard_SharedXML");
    }
    env
}

/// The hero talents start at level 71; a new character of the simulator is below it.
pub fn learn_hero_talents(env: &WowLuaEnv) {
    env.exec("A_Admin.SetPlayerLevel(80)").unwrap();
}

/// Saves the active talents as a new loadout of the active specialization and returns its number.
pub fn save_loadout(env: &WowLuaEnv, name: &str) -> i32 {
    env.exec(&format!(
        "assert(C_ClassTalents.RequestNewConfig('{name}'))"
    ))
    .unwrap();
    env.fire_on_update(0.1).unwrap();
    env.eval(&format!(
        "local ids = C_ClassTalents.GetConfigIDsBySpecID()
         assert(C_Traits.GetConfigInfo(ids[#ids]).name == '{name}')
         return ids[#ids]"
    ))
    .unwrap()
}

/// Give `GameTooltip` its data setters (`SetSpellByID`, ...). They are native methods on Wrath,
/// Mists and Era; Retail, PTR and Forever take them from the original `TooltipDataHandlerMixin`.
pub fn add_tooltip_data_setters(env: &WowLuaEnv) {
    if cfg!(any(
        feature = "client-retail",
        feature = "client-ptr",
        feature = "client-wowforever"
    )) {
        let ui = blizzard_ui_dir();
        for addon in [
            "Blizzard_SharedXMLBase",
            "Blizzard_Colors",
            "Blizzard_SharedXML",
            "Blizzard_SharedXMLGame",
        ] {
            load_required_blizzard_addon(env, &ui, addon);
        }
        // `TooltipDataRules.lua` colors the name of a unit with `GameTooltip_UnitColor`.
        load_blizzard_addon_lua_files(env, &ui, "Blizzard_GameTooltip", &["GameTooltip.lua"]);
        env.exec("Mixin(GameTooltip, TooltipDataHandlerMixin)")
            .expect("add the original tooltip data setters");
    }
    env.exec("GameTooltip:SetOwner(UIParent, 'ANCHOR_NONE')")
        .expect("own GameTooltip");
}

/// The creature display that a scene actor shows. `actor` is a Lua expression.
#[cfg(not(feature = "client-wrath"))]
pub fn actor_display_info(env: &WowLuaEnv, actor: &str) -> Option<i32> {
    let debug_name: String = env
        .eval(&format!("return ({actor}):GetDebugName()"))
        .unwrap();
    let id = debug_name.strip_prefix("Frame:").unwrap().parse().unwrap();
    let sim = env.state().borrow();
    let actor = sim.widgets.get(id).unwrap();
    actor.model_state().model_appearance.display_info
}

/// The level and the slot row of an equippable item; its binding and unique rows stand between them.
/// Wrath shows the level only with its option `showItemLevel`, which is off by default.
pub fn level_and_slot_rows(level: impl std::fmt::Display, slot: &str) -> Vec<String> {
    use wow_ui_sim::client_profile::{ACTIVE, ClientProfile};
    let shows_level = !matches!(
        ACTIVE,
        ClientProfile::Era | ClientProfile::Anniversary | ClientProfile::Wrath
    );
    let level_row = shows_level.then(|| format!("Item Level {level}"));
    level_row.into_iter().chain([slot.to_string()]).collect()
}

/// A new environment with an owned `GameTooltip` that has its data setters.
pub fn env_with_tooltip_data() -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("Failed to create Lua environment");
    add_tooltip_data_setters(&env);
    env
}

/// A model scene of the active client: `SCENE_ID`, its number of actors and script tags of them.
/// `SCENE_TAG` is one of these tags. The only Era scene with an actor has one item.
#[cfg(not(feature = "client-wrath"))]
const MODEL_SCENE: &str = if cfg!(feature = "client-wowforever") {
    "SCENE_ID, SCENE_ACTORS, SCENE_TAGS = 290, 12, {'player', 'tauren-male', 'scourge-female'}; SCENE_TAG = SCENE_TAGS[3]"
} else if cfg!(feature = "client-mists") {
    "SCENE_ID, SCENE_ACTORS, SCENE_TAGS = 290, 19, {'player', 'tauren-male', 'goblin-female'}; SCENE_TAG = SCENE_TAGS[3]"
} else if cfg!(any(feature = "client-era", feature = "client-anniversary")) {
    "SCENE_ID, SCENE_ACTORS, SCENE_TAGS = 10, 1, {'item'}; SCENE_TAG = SCENE_TAGS[1]"
} else {
    "SCENE_ID, SCENE_ACTORS, SCENE_TAGS = 727, 16, {'player', 'voidelf-female', 'earthendwarf-female'}; SCENE_TAG = SCENE_TAGS[2]"
};

/// The original panel templates and `NewScene(name)`: a ModelScene with the original `ModelSceneMixin`.
/// The Wrath client does not ship that mixin.
#[cfg(not(feature = "client-wrath"))]
pub fn env_with_model_scenes() -> WowLuaEnv {
    let env = env_with_shared_xml();
    env.exec(MODEL_SCENE).expect("choose the scene");
    env.exec(
        r#"
        function NewScene(name)
            return CreateFrame("ModelScene", name, UIParent, "ModelSceneMixinTemplate")
        end
        "#,
    )
    .expect("define NewScene");
    env
}

fn load_wrath_panel_templates(env: &WowLuaEnv) {
    let toc_path = wow_ui_sim::client_profile::blizzard_ui_framexml_toc()
        .expect("Wrath FrameXML cache should be synced");
    let root = toc_path
        .parent()
        .expect("FrameXML TOC should have a parent");
    let toc = wow_ui_sim::toc::TocFile::parse(root, "UIPanelTemplates.lua\nUIPanelTemplates.xml\n");
    let result = wow_ui_sim::loader::load_addon_from_toc(&env.loader_env(), &toc)
        .expect("Failed to load native Wrath panel templates");
    assert!(result.warnings.is_empty(), "{:?}", result.warnings);
    assert!(
        result.missing_requirements.is_empty(),
        "{:?}",
        result.missing_requirements
    );
}

/// Both native Faux template layouts publish `$parent` children as named globals.
/// Wrath does not additionally publish the modern parentKey fields.
pub fn template_child_name(parent_name: &str, suffix: &str) -> String {
    format!("{parent_name}{suffix}")
}

pub fn fire_addon_loaded(env: &WowLuaEnv, addon_name: &str) {
    let _ = env.fire_event_with_args("ADDON_LOADED", &[env.lua_string(addon_name)]);
}

/// The login events of `startup::fire_login_sequence` for a fixture that loads part of
/// the UI. Next comes `fire_player_entering_world`. The order is that of the clients other than
/// Mists, whose real start sends the layouts after it.
pub fn fire_login_events(env: &WowLuaEnv) {
    fire_addon_loaded(env, "WoWUISim");
    let _ = env.fire_event("VARIABLES_LOADED");
    if wow_ui_sim::client_profile::ACTIVE.publishes_edit_mode_layouts() {
        let _ = env.fire_edit_mode_layouts_updated();
    }
    let _ = env.fire_event("PLAYER_LOGIN");
}

/// Dispatch the completion event that application startup sends after an addon
/// finishes loading. The low-level `load_addon` path does not send it.
pub fn fire_original_addon_loaded(env: &WowLuaEnv, addon_name: &str) {
    let arguments = wow_ui_sim::loader::addon_loaded_arguments(
        &env.state().borrow(),
        addon_name,
        env.lua_string(addon_name),
    );
    env.fire_event_with_args("ADDON_LOADED", &arguments)
        .expect("original addon owners receive their load-completion event");
}

pub use event_helpers::fire_player_entering_world;
pub use watched_reputation::supply_watched_reputation;

/// The seeded player of Forever, Era and Anniversary is at the level cap, where the XP bar is hidden
/// (GameRulesUtil.lua:134-140). Tests of that bar need a player below the cap.
pub fn supply_levelling_player(env: &WowLuaEnv) {
    use wow_ui_sim::client_profile::DEFAULT_MAX_PLAYER_LEVEL;
    if cfg!(any(feature = "client-wowforever", vanilla_client_api)) {
        env.exec(&format!(
            "A_Admin.SetPlayerLevel({})",
            DEFAULT_MAX_PLAYER_LEVEL - 1
        ))
        .expect("A_Admin.SetPlayerLevel accepts a level below the cap");
    }
}

/// Host input for a connected Battle.net account. Retail, PTR and Forever model the
/// connection since 390f4b6309 (INFERRED R88fi): `BNConnected()` is false until
/// `A_Admin.SetPlayerBattleNetInfo` supplies `connected` (docs/admin-api/battle-net.md).
pub fn supply_connected_battle_net(env: &WowLuaEnv) {
    use wow_ui_sim::client_profile::{ACTIVE, ClientProfile};
    if matches!(
        ACTIVE,
        ClientProfile::Retail | ClientProfile::Ptr | ClientProfile::WowForever
    ) {
        env.exec(
            r#"A_Admin.SetPlayerBattleNetInfo("Uther#1234", 42, nil, nil, nil, nil, nil, true, true)
            assert(BNConnected())"#,
        )
        .expect("A_Admin.SetPlayerBattleNetInfo supplies a connected account");
    }
}

/// The list index of a seeded Battle.net friend. The list order differs per client,
/// so tests find the friend by account name.
pub fn bnet_friend_index(env: &WowLuaEnv, account_name: &str) -> i32 {
    env.eval(&format!(
        r#"
        for index = 1, (BNGetNumFriends()) do
            if C_BattleNet.GetFriendAccountInfo(index).accountName == {account_name:?} then
                return index
            end
        end
        error("no Battle.net friend " .. {account_name:?})
        "#
    ))
    .expect("the friend list has the account")
}

pub fn call_global_if_present(env: &WowLuaEnv, function_name: &str) {
    let is_present = env
        .eval::<bool>(&format!("return type(_G[{function_name:?}]) == 'function'"))
        .unwrap_or(false);
    if is_present {
        let _ = env.exec(&format!(r#"_G[{function_name:?}]()"#));
    }
}

pub fn install_error_collector(env: &WowLuaEnv, global_name: &str) {
    env.exec(&format!(
        r#"
        local target = {global_name:?}
        _G[target] = {{}}
        seterrorhandler(function(msg)
            local trace = ""
            if type(debugstack) == "function" then
                trace = "\n" .. tostring(debugstack())
            end
            table.insert(_G[target], tostring(msg) .. trace)
        end)
        "#
    ))
    .expect("Failed to install test error handler");
}

pub fn drain_string_table(env: &WowLuaEnv, global_name: &str) -> Vec<String> {
    const SEP: char = '\u{1f}';
    let joined = env
        .eval::<String>(&format!(
            r#"
            local target = {global_name:?}
            local values = _G[target]
            if type(values) ~= "table" then
                return ""
            end
            local parts = {{}}
            for i = 1, #values do
                parts[#parts + 1] = tostring(values[i])
            end
            _G[target] = {{}}
            return table.concat(parts, string.char(31))
            "#
        ))
        .unwrap_or_default();
    if joined.is_empty() {
        return Vec::new();
    }
    joined.split(SEP).map(|entry| entry.to_string()).collect()
}

type TimeoutBody = fn();
type PerfBody = fn();
type EnvBuilder = fn() -> WowLuaEnv;

// Each integration test compiles this module separately, so a helper can be
// part of the shared test API while remaining unused in one specific target.
const _: () = {
    let _ = with_timeout::<TimeoutBody> as fn(u64, TimeoutBody);
    let _ = with_performance_timeout::<TimeoutBody> as fn(u64, TimeoutBody);
    let _ = with_perf_lock::<()> as fn(PerfBody);
    let _ = std::mem::size_of::<LockedEnv>();
    let _ = lock_env as fn(EnvBuilder) -> LockedEnv;
    let _ = env_with_shared_xml as fn() -> WowLuaEnv;
    let _ = wrath_autocomplete::load_and_assert_native as fn(&'static str);
    let _ = wrath_watch_fixture::seed_watch_quests as fn(&WowLuaEnv);
    let _ = template_child_name as fn(&str, &str) -> String;
    let _ = fire_addon_loaded as fn(&WowLuaEnv, &str);
    let _ = fire_player_entering_world as fn(&WowLuaEnv, bool, bool);
    let _ = bnet_friend_index as fn(&WowLuaEnv, &str) -> i32;
    let _ = call_global_if_present as fn(&WowLuaEnv, &str);
    let _ = install_error_collector as fn(&WowLuaEnv, &str);
    let _ = drain_string_table as fn(&WowLuaEnv, &str) -> Vec<String>;

    #[cfg(feature = "gui")]
    {
        let _ = try_create_gpu_device as fn() -> Option<TestGpuDevice>;
        let _ = |gpu: &TestGpuDevice| {
            let _ = (&gpu.device, &gpu.queue);
        };
    }
};

/// The texture result of the client as text: a path on Wrath, a file ID on the later clients.
pub fn texture_text(file_id: u32, path: &str) -> String {
    if cfg!(feature = "client-wrath") {
        format!("Interface\\{path}")
    } else {
        file_id.to_string()
    }
}

/// The path that the client gives for a file. The file list names the icon folder `ICONS`;
/// each Wrath stock file writes `Interface\Icons` (`TalentFrameBase.lua:18`, `Minimap.xml:115`).
pub fn texture_file_path(file_id: u32) -> String {
    let path = wow_ui_sim::manifest_interface_data::get_texture_path(file_id)
        .expect("the manifest has the file")
        .replace('/', "\\");
    match path.strip_prefix("ICONS\\") {
        Some(name) if cfg!(feature = "client-wrath") => format!("Interface\\Icons\\{name}"),
        _ => format!("Interface\\{path}"),
    }
}

/// Prefix `code` with a local `GetInventorySlotInfo` bound to the profile's producer.
///
/// 12.1.0 removed the native global; the producer is `C_PaperDollInfo.GetInventorySlotInfo`
/// (Blizzard's `Deprecated_PaperDoll` republishes it as the global after UI load).
pub fn inventory_slot_info_chunk(code: &str) -> String {
    let producer = if cfg!(feature = "retail-12-1-0") {
        "C_PaperDollInfo.GetInventorySlotInfo"
    } else {
        "GetInventorySlotInfo"
    };
    format!("local GetInventorySlotInfo = {producer}\n{code}")
}
