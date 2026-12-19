//! Addon loader - loads addons from TOC files.

mod addon;
pub(crate) mod addon_modules;
mod addon_order;
mod addon_saved_variables;
#[cfg(test)]
mod addon_saved_variables_tests;
pub(crate) mod button;
pub(crate) mod bytecode;
pub(crate) mod bytecode_cache;
pub(crate) mod chunk_cache;
pub(crate) mod editbox_font;
mod error;
mod file_diagnostics;
pub(crate) mod helpers;
pub(crate) mod helpers_anim;
mod load_addon_trace;
pub(crate) mod lua_file;
pub(crate) mod module_import;
pub(crate) mod precompiled;
pub(crate) mod stack_taint;
mod startup_addons;
mod xml_file;
mod xml_fontstring;
mod xml_frame;
mod xml_frame_codegen;
pub(crate) mod xml_frame_extras;
pub(crate) mod xml_layer_batch;
mod xml_lifecycle;
mod xml_lua_args;
mod xml_texture;

use crate::blizzard_ui_sync::is_builtin_addon_folder;
use crate::lua_api::LoaderEnv;
pub use crate::lua_api::state::{
    LoadDiagnosticAttribution, LoadDiagnostics, MissingRequirement, MissingRequirementKind,
    NilSymbolEnvironment, NilSymbolObservation, NilSymbolObservationKind,
};
use crate::saved_variables::SavedVariablesManager;
use crate::screen::ScreenKind;
use crate::toc::{TocCache, TocFile};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::{Mutex, OnceLock};
use std::time::Duration;

pub(crate) use addon::{append_pending_nested_addon_diagnostics, begin_addon_load};
pub use addon_order::{sort_addons_by_dependencies, sort_addons_by_dependencies_with_tocs};
use addon_order::{
    topological_sort_addons, topological_sort_addons_with_extra_dependencies_for_screen,
};
pub use error::LoadError;
pub(crate) use load_addon_trace::{
    LoadAddonTraceOrigin, enter_xml_load_addon_context, runtime_load_addon_origin, trace_load_addon,
};
/// A TOC path and its parsed TOC, shared with the session cache.
pub(crate) type TocEntry = (PathBuf, Rc<TocFile>);

pub use startup_addons::{
    StartupAddon, StartupAddonLoadKind, discover_blizzard_startup_addons_for_screen,
    discover_blizzard_startup_addons_with_tocs, load_blizzard_startup_addons_for_screen,
    load_startup_addon, register_load_with_addons, register_load_with_declarations,
    resolves_load_with_children, startup_bootstrap_eligible, uses_verified_load_with_semantics,
};
mod simple_html;
pub use xml_frame::create_frame_from_xml;
pub use xml_frame::{fast_create_frame_profile_body_report, fast_create_frame_profile_report};
pub(crate) use xml_frame_codegen::append_xml_attributes_code;

#[doc(hidden)]
pub fn enter_bytecode_cache_parent_bypass_mode() {
    bytecode_cache::enter_parent_bypass_mode();
}

#[doc(hidden)]
pub fn enter_bytecode_cache_read_only_mode() {
    bytecode_cache::enter_read_only_mode();
}

#[doc(hidden)]
pub fn release_prefork_parent_bytecode_cache_memory() -> Result<usize, String> {
    bytecode_cache::release_prefork_parent_memory()
}

/// Real-addon notification payload only; synthetic startup notifications are separate policy.
pub fn addon_loaded_arguments(
    state: &crate::lua_api::SimState,
    addon_name: &str,
    name_value: rilua::Val,
) -> Vec<rilua::Val> {
    let mut arguments = vec![name_value];
    if crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::Retail {
        // Boolean type is authenticated; deriving its value from parsed bindings is INFERRED.
        let contains_bindings = state
            .addons
            .iter()
            .any(|addon| addon.folder_name == addon_name && addon.contains_bindings);
        arguments.push(rilua::Val::Bool(contains_bindings));
    }
    arguments
}

const ENV_PROFILE_LUA_FILES: &str = "WOW_SIM_PROFILE_LUA_FILES";

#[derive(Debug, Clone)]
pub struct LuaFileTiming {
    pub chunk_name: String,
    pub compile_time: Duration,
    pub call_time: Duration,
    pub cache_hits: u32,
    pub cache_misses: u32,
    pub cache_lookup_misses: u32,
    pub cache_replay_failures: u32,
}

impl LuaFileTiming {
    pub fn total_time(&self) -> Duration {
        self.compile_time + self.call_time
    }
}

fn lua_file_timing_enabled() -> bool {
    static ENABLED: OnceLock<bool> = OnceLock::new();
    *ENABLED.get_or_init(|| {
        std::env::var_os(ENV_PROFILE_LUA_FILES).is_some_and(|value| {
            let value = value.to_string_lossy();
            value != "0" && !value.eq_ignore_ascii_case("false")
        })
    })
}

fn lua_file_timings() -> &'static Mutex<Vec<LuaFileTiming>> {
    static TIMINGS: OnceLock<Mutex<Vec<LuaFileTiming>>> = OnceLock::new();
    TIMINGS.get_or_init(|| Mutex::new(Vec::new()))
}

pub(crate) fn record_lua_file_timing(timing: LuaFileTiming) {
    if !lua_file_timing_enabled() {
        return;
    }
    if let Ok(mut timings) = lua_file_timings().lock() {
        timings.push(timing);
    }
}

pub fn lua_file_timings_snapshot() -> Vec<LuaFileTiming> {
    if !lua_file_timing_enabled() {
        return Vec::new();
    }
    lua_file_timings()
        .lock()
        .map(|timings| timings.clone())
        .unwrap_or_default()
}

fn implicit_blizzard_startup_dependencies() -> HashMap<String, Vec<String>> {
    let mut dependencies = HashMap::from([
        (
            "Blizzard_UIPanels_Game".to_string(),
            vec!["Blizzard_MoneyFrame".to_string()],
        ),
        (
            "Blizzard_DeprecatedCombatLog".to_string(),
            vec!["Blizzard_CombatLogBase".to_string()],
        ),
        (
            "Blizzard_ObjectiveTracker".to_string(),
            vec!["Blizzard_POIButton".to_string()],
        ),
        (
            "Blizzard_Game".to_string(),
            vec![
                "Blizzard_TimeManager".to_string(),
                "Blizzard_CooldownBroadcaster".to_string(),
                "Blizzard_BoostTutorial".to_string(),
                "Blizzard_CombatLog".to_string(),
            ],
        ),
        (
            "Blizzard_RaidUI".to_string(),
            vec!["Blizzard_RaidFrame".to_string()],
        ),
        ("Blizzard_MacroUI".to_string(), vec![]),
        ("Blizzard_TrainerUI".to_string(), vec![]),
        ("Blizzard_AchievementUI".to_string(), vec![]),
        ("Blizzard_Transmog".to_string(), vec![]),
        ("Blizzard_ArdenwealdGardening".to_string(), vec![]),
    ]);
    if matches!(
        crate::client_profile::ACTIVE,
        crate::client_profile::ClientProfile::Era
            | crate::client_profile::ClientProfile::Anniversary
    ) {
        dependencies.remove("Blizzard_Transmog");
    }
    if crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::WowForever {
        // The selected glue feedback scripts hook CharCustomizeFrame during load.
        // Its CharacterCreate owner attaches it before visibility callbacks run,
        // including on Login where character creation is not an eager root.
        dependencies.insert(
            "Blizzard_PTRFeedbackGlue".to_string(),
            vec!["Blizzard_CharacterCreate".to_string()],
        );
    }
    dependencies
}

/// Ordered TOC variants for the active client profile.
///
/// Order matches the client: game, alias, family, then bare; dash before
/// underscore inside each tier.
fn active_profile_toc_suffixes() -> &'static [&'static str] {
    match crate::client_profile::ACTIVE {
        crate::client_profile::ClientProfile::Retail
        | crate::client_profile::ClientProfile::Ptr => {
            &["-Standard", "_Standard", "-Mainline", "_Mainline", ""]
        }
        crate::client_profile::ClientProfile::Wrath => {
            &["-Wrath", "_Wrath", "-Classic", "_Classic", ""]
        }
        crate::client_profile::ClientProfile::Mists => {
            &["-Mists", "_Mists", "-Classic", "_Classic", ""]
        }
        crate::client_profile::ClientProfile::Era => {
            &["-Vanilla", "_Vanilla", "-Classic", "_Classic", ""]
        }
        crate::client_profile::ClientProfile::Anniversary => {
            &["-TBC", "_TBC", "-bcc", "_bcc", "-Classic", "_Classic", ""]
        }
        crate::client_profile::ClientProfile::WowForever => &[
            "-Camelot",
            "_Camelot",
            "-forever",
            "_forever",
            "-Mainline",
            "_Mainline",
            "",
        ],
    }
}

/// Read only TOC files, sorting case collisions independently of directory order.
fn read_toc_candidates(addon_dir: &Path) -> Option<Vec<PathBuf>> {
    let entries = std::fs::read_dir(addon_dir).ok()?;
    let mut paths: Vec<_> = entries
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| {
            let extension = path.extension().and_then(|value| value.to_str());
            extension.is_some_and(|value| value.eq_ignore_ascii_case("toc")) && path.is_file()
        })
        .collect();
    paths.sort();
    Some(paths)
}

fn find_named_toc(candidates: &[PathBuf], filename: &str) -> Option<PathBuf> {
    candidates
        .iter()
        .filter(|path| {
            path.file_name()
                .and_then(|name| name.to_str())
                .is_some_and(|name| name.eq_ignore_ascii_case(filename))
        })
        .min_by_key(|path| path.file_name().and_then(|name| name.to_str()) != Some(filename))
        .cloned()
}

fn select_profile_specific_toc_suffix(addon_name: &str) -> Option<&'static str> {
    match crate::client_profile::ACTIVE {
        crate::client_profile::ClientProfile::Mists if addon_name == "Blizzard_GameMenu" => {
            Some("_Mainline")
        }
        crate::client_profile::ClientProfile::Mists
            if addon_name == "Blizzard_UIParentPanelManager" =>
        {
            Some("_Classic")
        }
        _ => None,
    }
}

fn profile_specific_toc_filenames(addon_name: &str, suffix: &str) -> Vec<String> {
    let primary = format!("{addon_name}{suffix}.toc");
    match suffix.strip_prefix('_') {
        Some(flavor) => vec![primary, format!("{addon_name}-{flavor}.toc")],
        None => vec![primary],
    }
}

/// Find the TOC file for an addon directory.
///
/// Uses ordered supported profile variants, with `_` then `-` spellings before
/// moving to the next tier (including generic). Names are matched case-insensitively,
/// preferring exact case within each spelling. Foreign and unknown flavors are not
/// guessed from directory entries; renaming an addon folder still disables its TOC.
pub fn find_toc_file(addon_dir: &Path) -> Option<PathBuf> {
    let addon_name = addon_dir.file_name()?.to_str()?;
    let candidates = read_toc_candidates(addon_dir)?;
    let mut filenames = Vec::new();
    if let Some(suffix) = select_profile_specific_toc_suffix(addon_name) {
        filenames.extend(profile_specific_toc_filenames(addon_name, suffix));
    }
    filenames.extend(
        active_profile_toc_suffixes()
            .iter()
            .map(|suffix| format!("{addon_name}{suffix}.toc")),
    );
    filenames
        .iter()
        .find_map(|filename| find_named_toc(&candidates, filename))
}

/// Resolve an XML script/include path with the same addon-root fallback and
/// case-insensitive semantics used by runtime XML loading.
pub fn resolve_xml_include_path(xml_path: &Path, addon_root: &Path, file: &str) -> PathBuf {
    let xml_dir = xml_path.parent().unwrap_or(addon_root);
    helpers::resolve_path_with_fallback(xml_dir, addon_root, file)
}

/// Result of loading an addon.
#[derive(Debug)]
pub struct LoadResult {
    /// Addon name
    pub name: String,
    /// Number of Lua files loaded
    pub lua_files: usize,
    /// Number of XML files loaded
    pub xml_files: usize,
    /// Time breakdown
    pub timing: LoadTiming,
    /// Actual loader, XML, Lua, or runtime failures encountered during loading.
    pub warnings: Vec<String>,
    /// Regular-global nil accesses retained as non-fatal diagnostics.
    pub nil_symbol_observations: Vec<NilSymbolObservation>,
    /// Missing `C_*` namespaces and members retained as strict API requirements.
    pub missing_requirements: Vec<MissingRequirement>,
}

impl LoadResult {
    pub fn diagnostics(&self) -> LoadDiagnostics {
        LoadDiagnostics {
            warnings: self.warnings.clone(),
            nil_symbol_observations: self.nil_symbol_observations.clone(),
            missing_requirements: self.missing_requirements.clone(),
        }
    }

    pub(crate) fn extend_diagnostics(&mut self, diagnostics: LoadDiagnostics) {
        self.warnings.extend(diagnostics.warnings);
        self.nil_symbol_observations
            .extend(diagnostics.nil_symbol_observations);
        self.missing_requirements
            .extend(diagnostics.missing_requirements);
    }
}

/// Timing breakdown for addon loading.
#[derive(Debug, Default, Clone)]
pub struct LoadTiming {
    /// Time reading files from disk
    pub io_time: Duration,
    /// Time parsing XML
    pub xml_parse_time: Duration,
    /// Time processing parsed XML elements (excludes raw parse time)
    pub xml_process_time: Duration,
    /// Time creating/configuring frames from XML
    pub xml_frame_create_time: Duration,
    /// Time in the initial frame creation/setup phase (subset of xml_frame_create_time)
    pub xml_frame_setup_time: Duration,
    /// Time in child creation/finalization (subset of xml_frame_create_time)
    pub xml_frame_finalize_time: Duration,
    /// Time executing CreateFrame Lua code (subset of setup)
    pub frame_exec_lua_time: Duration,
    /// Time applying XML properties in Rust (subset of setup)
    pub frame_apply_props_time: Duration,
    /// Time creating layer children (textures/fontstrings, subset of finalize)
    pub frame_layer_children_time: Duration,
    /// Time firing OnLoad/OnShow lifecycle scripts (subset of finalize)
    pub frame_lifecycle_time: Duration,
    /// Number of frames created
    pub frame_count: u32,
    /// Number of OnLoad/OnShow fires
    pub lifecycle_fire_count: u32,
    /// Number of textures created
    pub texture_count: u32,
    /// Number of fontstrings created
    pub fontstring_count: u32,
    /// Time building Lua code strings (template chain, mixins, etc., subset of setup)
    pub frame_code_build_time: Duration,
    /// Time in animation groups (subset of finalize)
    pub frame_anim_time: Duration,
    /// Time in button textures+text (subset of finalize)
    pub frame_button_time: Duration,
    /// Time compiling Lua chunks into functions (source compile or bytecode load)
    pub lua_compile_time: Duration,
    /// Time preparing and calling compiled Lua functions
    pub lua_call_time: Duration,
    /// Time executing Lua (compile + call)
    pub lua_exec_time: Duration,
    /// Time loading SavedVariables
    pub saved_vars_time: Duration,
    /// Number of Lua files loaded from bytecode cache
    pub cache_hits: u32,
    /// Number of Lua files compiled from source (cache miss)
    pub cache_misses: u32,
    /// Number of Lua bytecode cache misses with no matching entry.
    pub cache_lookup_misses: u32,
    /// Number of Lua bytecode cache entries that failed to reload.
    pub cache_replay_failures: u32,
    /// Number of Lua bytecode cache entries written to disk.
    pub cache_store_successes: u32,
    /// Number of Lua bytecode cache entries that failed to write.
    pub cache_store_failures: u32,
}

impl LoadTiming {
    pub fn total(&self) -> Duration {
        self.independently_counted_time()
    }

    pub(crate) fn independently_counted_time(&self) -> Duration {
        self.io_time
            + self.xml_parse_time
            + self.xml_process_time
            + self.lua_exec_time
            + self.saved_vars_time
    }

    /// Add another timing's fields into this one.
    pub fn accumulate(&mut self, other: &LoadTiming) {
        self.io_time += other.io_time;
        self.xml_parse_time += other.xml_parse_time;
        self.xml_process_time += other.xml_process_time;
        self.xml_frame_create_time += other.xml_frame_create_time;
        self.xml_frame_setup_time += other.xml_frame_setup_time;
        self.xml_frame_finalize_time += other.xml_frame_finalize_time;
        self.frame_exec_lua_time += other.frame_exec_lua_time;
        self.frame_apply_props_time += other.frame_apply_props_time;
        self.frame_layer_children_time += other.frame_layer_children_time;
        self.frame_lifecycle_time += other.frame_lifecycle_time;
        self.frame_count += other.frame_count;
        self.lifecycle_fire_count += other.lifecycle_fire_count;
        self.texture_count += other.texture_count;
        self.fontstring_count += other.fontstring_count;
        self.frame_code_build_time += other.frame_code_build_time;
        self.frame_anim_time += other.frame_anim_time;
        self.frame_button_time += other.frame_button_time;
        self.lua_compile_time += other.lua_compile_time;
        self.lua_call_time += other.lua_call_time;
        self.lua_exec_time += other.lua_exec_time;
        self.saved_vars_time += other.saved_vars_time;
        self.cache_hits += other.cache_hits;
        self.cache_misses += other.cache_misses;
        self.cache_lookup_misses += other.cache_lookup_misses;
        self.cache_replay_failures += other.cache_replay_failures;
        self.cache_store_successes += other.cache_store_successes;
        self.cache_store_failures += other.cache_store_failures;
    }
}

/// Load an addon from its TOC file.
pub fn load_addon(env: &LoaderEnv<'_>, toc_path: &Path) -> Result<LoadResult, LoadError> {
    load_addon_path(env, toc_path, None)
}

/// Load an addon from its TOC file with saved variables support.
pub fn load_addon_with_saved_vars(
    env: &LoaderEnv<'_>,
    toc_path: &Path,
    saved_vars_mgr: &mut SavedVariablesManager,
) -> Result<LoadResult, LoadError> {
    load_addon_path(env, toc_path, Some(saved_vars_mgr))
}

fn load_addon_path(
    env: &LoaderEnv<'_>,
    toc_path: &Path,
    saved_vars_mgr: Option<&mut SavedVariablesManager>,
) -> Result<LoadResult, LoadError> {
    let addon_name = toc_path
        .parent()
        .and_then(|dir| dir.file_name())
        .and_then(|name| name.to_str())
        .unwrap_or("Unknown");
    trace_load_addon(LoadAddonTraceOrigin::Toc, format!("begin {addon_name}"));
    trace_load_addon(
        LoadAddonTraceOrigin::Toc,
        format!("toc {}", toc_path.display()),
    );
    let toc = env.toc_cache().get(toc_path)?;
    #[cfg(feature = "client-mists")]
    trace_mists_preload(env, &toc, toc_path);
    load_addon_path_from_toc(env, addon_name, &toc, saved_vars_mgr)
}

pub(super) fn load_addon_path_with_toc(
    env: &LoaderEnv<'_>,
    toc_path: &Path,
    toc: &TocFile,
    saved_vars_mgr: Option<&mut SavedVariablesManager>,
) -> Result<LoadResult, LoadError> {
    let addon_name = toc_path
        .parent()
        .and_then(|dir| dir.file_name())
        .and_then(|name| name.to_str())
        .unwrap_or("Unknown");
    trace_load_addon(LoadAddonTraceOrigin::Toc, format!("begin {addon_name}"));
    trace_load_addon(
        LoadAddonTraceOrigin::Toc,
        format!("toc {}", toc_path.display()),
    );
    #[cfg(feature = "client-mists")]
    trace_mists_preload(env, toc, toc_path);
    load_addon_path_from_toc(env, addon_name, toc, saved_vars_mgr)
}

fn load_addon_path_from_toc(
    env: &LoaderEnv<'_>,
    addon_name: &str,
    toc: &TocFile,
    saved_vars_mgr: Option<&mut SavedVariablesManager>,
) -> Result<LoadResult, LoadError> {
    trace_load_addon(LoadAddonTraceOrigin::Toc, format!("files {addon_name}"));
    let result = addon::load_addon_internal(env, toc, saved_vars_mgr)?;
    trace_load_result_diagnostics(LoadAddonTraceOrigin::Toc, addon_name, &result);
    trace_load_addon(LoadAddonTraceOrigin::Toc, format!("loaded {addon_name}"));
    Ok(result)
}

#[cfg(feature = "client-mists")]
fn trace_mists_preload(env: &LoaderEnv<'_>, toc: &TocFile, toc_path: &Path) {
    if let Ok(Some(result)) =
        crate::mists::character_frame_preload::ensure_before_addon(env, toc, toc_path)
    {
        trace_load_result_diagnostics(LoadAddonTraceOrigin::Toc, &result.name, &result);
    }
}

pub(crate) fn trace_load_result_diagnostics(
    origin: LoadAddonTraceOrigin,
    addon_name: &str,
    result: &LoadResult,
) {
    for warning in &result.warnings {
        trace_load_addon(origin, format!("warning {addon_name}: {warning}"));
    }
    for observation in &result.nil_symbol_observations {
        trace_load_addon(
            origin,
            format!("nil observation {addon_name}: {observation}"),
        );
    }
    for requirement in &result.missing_requirements {
        trace_load_addon(
            origin,
            format!("missing requirement {addon_name}: {requirement}"),
        );
    }
}

/// Load an addon from a parsed TOC.
pub fn load_addon_from_toc(env: &LoaderEnv<'_>, toc: &TocFile) -> Result<LoadResult, LoadError> {
    addon::load_addon_internal(env, toc, None)
}

/// Execute only startup bootstrap files without marking the addon fully loaded.
pub fn load_addon_bootstrap_from_toc(
    env: &LoaderEnv<'_>,
    toc: &TocFile,
) -> Result<LoadResult, LoadError> {
    addon::load_addon_bootstrap_internal(env, toc)
}

/// Load an addon from a parsed TOC with saved variables support.
pub fn load_addon_from_toc_with_saved_vars(
    env: &LoaderEnv<'_>,
    toc: &TocFile,
    saved_vars_mgr: &mut SavedVariablesManager,
) -> Result<LoadResult, LoadError> {
    addon::load_addon_internal(env, toc, Some(saved_vars_mgr))
}

/// Discover all Blizzard addons in a BlizzardUI directory, topologically sorted by dependencies.
///
/// Scans for built-in addon subdirectories, parses their TOC files, filters out `LoadOnDemand`
/// addons, and returns the remaining addons in dependency order.
pub fn discover_blizzard_addons(blizzard_ui_dir: &Path) -> Vec<(String, PathBuf)> {
    discover_blizzard_addons_with_tocs(&TocCache::default(), blizzard_ui_dir)
}

/// Discover game-screen addons through the UI session's parsed TOCs.
pub fn discover_blizzard_addons_with_tocs(
    tocs: &TocCache,
    blizzard_ui_dir: &Path,
) -> Vec<(String, PathBuf)> {
    discover_blizzard_addons_for_screen_with_tocs(tocs, blizzard_ui_dir, ScreenKind::Game)
}

/// Discover every Blizzard addon directory in a BlizzardUI tree, including LoadOnDemand addons.
///
/// This includes every parseable built-in addon directory (see
/// `blizzard_ui_sync::is_builtin_addon_folder`) regardless of screen restrictions or
/// `LoadOnDemand`, plus the transitive required-dependency and `LoadManagers` closure of those
/// roots, without eagerly loading unrelated non-built-in directories.
pub fn discover_all_blizzard_addons(blizzard_ui_dir: &Path) -> Vec<(String, PathBuf)> {
    discover_all_blizzard_addons_with_tocs(&TocCache::default(), blizzard_ui_dir)
}

/// [`discover_all_blizzard_addons`], reading each TOC through the session cache `tocs`.
pub fn discover_all_blizzard_addons_with_tocs(
    tocs: &TocCache,
    blizzard_ui_dir: &Path,
) -> Vec<(String, PathBuf)> {
    let Ok(entries) = std::fs::read_dir(blizzard_ui_dir) else {
        return Vec::new();
    };
    let mut toc_map: HashMap<String, TocEntry> = HashMap::new();
    let mut unparsed: Vec<(String, PathBuf)> = Vec::new();
    for (name, toc_path) in entries
        .flatten()
        .filter_map(|entry| addon_dir_toc(entry.path()))
    {
        match tocs.get(&toc_path) {
            Ok(toc) => {
                toc_map.insert(name, (toc_path, toc));
            }
            Err(_) if is_builtin_addon_folder(&name) => unparsed.push((name, toc_path)),
            Err(_) => {}
        }
    }

    retain_builtin_roots_and_startup_prerequisites(&mut toc_map);
    let mut sorted = topological_sort_addons(toc_map);
    sorted.extend(unparsed);
    sorted
}

/// The folder name and selected TOC path of an addon directory.
fn addon_dir_toc(path: PathBuf) -> Option<(String, PathBuf)> {
    if !path.is_dir() {
        return None;
    }
    let name = path.file_name()?.to_str()?.to_string();
    let toc_path = find_toc_file(&path)?;
    Some((name, toc_path))
}

/// Discover Blizzard addons for a specific screen mode, topologically sorted by dependencies.
pub fn discover_blizzard_addons_for_screen(
    blizzard_ui_dir: &Path,
    screen: ScreenKind,
) -> Vec<(String, PathBuf)> {
    discover_blizzard_addons_for_screen_with_tocs(&TocCache::default(), blizzard_ui_dir, screen)
}

/// Discover screen-eligible addons through the UI session's parsed TOCs.
pub fn discover_blizzard_addons_for_screen_with_tocs(
    tocs: &TocCache,
    blizzard_ui_dir: &Path,
    screen: ScreenKind,
) -> Vec<(String, PathBuf)> {
    let Some((mut addons, mut lod_pool)) =
        discover_blizzard_addon_toc_pools_for_screen(tocs, blizzard_ui_dir, screen)
    else {
        return Vec::new();
    };

    let extra_dependencies = implicit_blizzard_startup_dependencies();
    pull_startup_prerequisites(&mut addons, &mut lod_pool, &extra_dependencies, screen);

    topological_sort_addons_with_extra_dependencies_for_screen(addons, &extra_dependencies, screen)
}

/// Discover the explicit dependency closure for one or more Blizzard addons.
///
/// The returned list is ordered the same way as `discover_blizzard_addons_for_screen`,
/// but filtered to the requested roots and everything they require via
/// `## Dependencies:` and `## OptionalDeps:`.
/// Roots or dependencies not present in the screen-allowed Blizzard TOC set are ignored.
pub fn discover_blizzard_addon_closure_for_screen(
    blizzard_ui_dir: &Path,
    screen: ScreenKind,
    roots: &[&str],
) -> Vec<(String, PathBuf)> {
    discover_blizzard_addon_closure_with_tocs(&TocCache::default(), blizzard_ui_dir, screen, roots)
}

/// [`discover_blizzard_addon_closure_for_screen`], reading each TOC through the session cache.
pub fn discover_blizzard_addon_closure_with_tocs(
    tocs: &TocCache,
    blizzard_ui_dir: &Path,
    screen: ScreenKind,
    roots: &[&str],
) -> Vec<(String, PathBuf)> {
    let Some((addons, lod_pool)) =
        discover_blizzard_addon_toc_pools_for_screen(tocs, blizzard_ui_dir, screen)
    else {
        return Vec::new();
    };
    let toc_map: HashMap<String, TocEntry> = addons.into_iter().chain(lod_pool).collect();
    let wanted = collect_declared_dependency_closure_for_screen(&toc_map, roots, screen);
    let filtered: HashMap<String, TocEntry> = toc_map
        .into_iter()
        .filter(|(name, _)| wanted.contains(name))
        .collect();
    topological_sort_addons_with_extra_dependencies_for_screen(filtered, &HashMap::new(), screen)
}

/// Per-addon override entry for Blizzard addon closure discovery.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct BlizzardAddonOverride<'a> {
    pub addon: &'a str,
    pub extra_roots: &'a [&'a str],
}

/// Discover the explicit dependency closure for one or more Blizzard addons.
///
/// `overrides` adds extra non-TOC roots before the dependency walk runs.
/// Use it for shared templates, startup-order assumptions, and implicit
/// addons that Blizzard code reaches outside TOC metadata.
pub fn discover_blizzard_addon_closure_for_screen_with_overrides(
    blizzard_ui_dir: &Path,
    screen: ScreenKind,
    roots: &[&str],
    overrides: &[BlizzardAddonOverride<'_>],
) -> Vec<(String, PathBuf)> {
    discover_blizzard_addon_closure_with_overrides_and_tocs(
        &TocCache::default(),
        blizzard_ui_dir,
        screen,
        roots,
        overrides,
    )
}

/// Discover a closure with extra roots through the UI session's parsed TOCs.
pub fn discover_blizzard_addon_closure_with_overrides_and_tocs(
    tocs: &TocCache,
    blizzard_ui_dir: &Path,
    screen: ScreenKind,
    roots: &[&str],
    overrides: &[BlizzardAddonOverride<'_>],
) -> Vec<(String, PathBuf)> {
    let Some((addons, lod_pool)) =
        discover_blizzard_addon_toc_pools_for_screen(tocs, blizzard_ui_dir, screen)
    else {
        return Vec::new();
    };
    let toc_map: HashMap<String, TocEntry> = addons.into_iter().chain(lod_pool).collect();
    let filtered = filter_addon_closure(toc_map, roots, overrides, screen);
    topological_sort_addons_with_extra_dependencies_for_screen(
        filtered,
        &build_extra_dependency_map(overrides),
        screen,
    )
}

fn filter_addon_closure(
    toc_map: HashMap<String, TocEntry>,
    roots: &[&str],
    overrides: &[BlizzardAddonOverride<'_>],
    screen: ScreenKind,
) -> HashMap<String, TocEntry> {
    let extra_roots_by_addon = build_extra_roots_map(overrides);
    let wanted = collect_declared_dependency_closure_with_overrides(
        &toc_map,
        roots,
        &extra_roots_by_addon,
        Some(screen),
    );
    toc_map
        .into_iter()
        .filter(|(name, _)| wanted.contains(name))
        .collect()
}

pub(crate) fn collect_declared_dependency_closure_for_screen(
    toc_map: &HashMap<String, TocEntry>,
    roots: &[&str],
    screen: ScreenKind,
) -> HashSet<String> {
    let extra_roots_by_addon: HashMap<&str, Vec<&str>> = HashMap::new();
    collect_declared_dependency_closure_with_overrides(
        toc_map,
        roots,
        &extra_roots_by_addon,
        Some(screen),
    )
}

fn collect_declared_dependency_closure_with_overrides(
    toc_map: &HashMap<String, TocEntry>,
    roots: &[&str],
    extra_roots_by_addon: &HashMap<&str, Vec<&str>>,
    screen: Option<ScreenKind>,
) -> HashSet<String> {
    let mut wanted = HashSet::new();
    let mut pending: Vec<String> = roots.iter().map(|name| (*name).to_string()).collect();
    let mut queued: HashSet<String> = pending.iter().cloned().collect();

    while let Some(name) = pending.pop() {
        if !wanted.insert(name.clone()) {
            continue;
        }
        queue_declared_dependency_roots(
            &name,
            toc_map,
            extra_roots_by_addon,
            screen,
            &mut pending,
            &mut queued,
        );
    }
    wanted
}

fn queue_declared_dependency_roots(
    name: &str,
    toc_map: &HashMap<String, TocEntry>,
    extra_roots_by_addon: &HashMap<&str, Vec<&str>>,
    screen: Option<ScreenKind>,
    pending: &mut Vec<String>,
    queued: &mut HashSet<String>,
) {
    if let Some(extra_roots) = extra_roots_by_addon.get(name) {
        for extra_root in extra_roots {
            queue_pending_addon((*extra_root).to_string(), pending, queued);
        }
    }

    let Some((_, toc)) = toc_map.get(name) else {
        return;
    };
    let required = screen.map_or_else(
        || toc.dependencies(),
        |screen| toc.dependencies_for_screen(screen),
    );
    let optional = screen.map_or_else(
        || toc.optional_deps(),
        |screen| toc.optional_deps_for_screen(screen),
    );
    for dependency in required.into_iter().chain(optional) {
        if toc_map.contains_key(&dependency) {
            queue_pending_addon(dependency, pending, queued);
        }
    }
}

fn queue_pending_addon(name: String, pending: &mut Vec<String>, queued: &mut HashSet<String>) {
    if queued.insert(name.clone()) {
        pending.push(name);
    }
}

fn retain_builtin_roots_and_startup_prerequisites(toc_map: &mut HashMap<String, TocEntry>) {
    let mut pending: Vec<String> = toc_map
        .keys()
        .filter(|name| is_builtin_addon_folder(name))
        .cloned()
        .collect();
    let mut retained: HashSet<String> = pending.iter().cloned().collect();

    while let Some(name) = pending.pop() {
        let Some((_, toc)) = toc_map.get(&name) else {
            continue;
        };
        for dependency in toc.dependencies().into_iter().chain(toc.load_managers()) {
            if toc_map.contains_key(&dependency) && retained.insert(dependency.clone()) {
                pending.push(dependency);
            }
        }
    }

    toc_map.retain(|name, _| retained.contains(name));
}

fn build_extra_roots_map<'a>(
    overrides: &'a [BlizzardAddonOverride<'a>],
) -> HashMap<&'a str, Vec<&'a str>> {
    let mut map: HashMap<&'a str, Vec<&'a str>> = HashMap::new();
    for override_entry in overrides {
        map.entry(override_entry.addon)
            .or_default()
            .extend(override_entry.extra_roots.iter().copied());
    }
    map
}

fn build_extra_dependency_map(
    overrides: &[BlizzardAddonOverride<'_>],
) -> HashMap<String, Vec<String>> {
    let mut map: HashMap<String, Vec<String>> = HashMap::new();
    for override_entry in overrides {
        map.entry(override_entry.addon.to_string())
            .or_default()
            .extend(
                override_entry
                    .extra_roots
                    .iter()
                    .map(|extra_root| (*extra_root).to_string()),
            );
    }
    map
}

fn discover_blizzard_addon_toc_pools_for_screen(
    tocs: &TocCache,
    blizzard_ui_dir: &Path,
    screen: ScreenKind,
) -> Option<(HashMap<String, TocEntry>, HashMap<String, TocEntry>)> {
    let entries = std::fs::read_dir(blizzard_ui_dir).ok()?;
    let mut addons: HashMap<String, TocEntry> = HashMap::new();
    let mut dependency_pool: HashMap<String, TocEntry> = HashMap::new();

    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }
        let dir_name = path.file_name().unwrap().to_str().unwrap().to_string();
        let Some((toc_path, toc)) = screen_allowed_toc(tocs, &path, screen) else {
            continue;
        };
        let is_builtin_root = is_builtin_addon_folder(&dir_name)
            && !excluded_addons_for_screen(screen).contains(&dir_name.as_str())
            && !excluded_addons_for_active_profile().contains(&dir_name.as_str());
        if is_builtin_root && !toc.is_load_on_demand() {
            addons.insert(dir_name, (toc_path, toc));
        } else {
            dependency_pool.insert(dir_name, (toc_path, toc));
        }
    }

    Some((addons, dependency_pool))
}

/// The parsed TOC of `addon_dir` when it may load on `screen` in this profile and locale.
fn screen_allowed_toc(tocs: &TocCache, addon_dir: &Path, screen: ScreenKind) -> Option<TocEntry> {
    let toc_path = find_toc_file(addon_dir)?;
    let toc = tocs.get(&toc_path).ok()?;
    let allowed = toc.allows_screen(screen)
        && toc.allows_text_locale()
        && !toc.is_ptr_only()
        && !toc.is_game_type_restricted();
    allowed.then_some((toc_path, toc))
}

fn excluded_addons_for_screen(screen: ScreenKind) -> &'static [&'static str] {
    use crate::client_profile::ClientProfile;

    match (crate::client_profile::ACTIVE, screen) {
        // INFERRED (R70): cached PTR TOCs model CharacterCreate as a phase-two Glue root.
        (ClientProfile::Ptr, ScreenKind::Login) => &[
            "Blizzard_CharacterCustomize",
            "Blizzard_TimerunningCharacterCreate",
        ],
        (_, ScreenKind::Game | ScreenKind::CharacterSelect | ScreenKind::CharacterCreate) => &[],
        (_, ScreenKind::Login) => &[
            "Blizzard_CharacterCreate",
            "Blizzard_CharacterCustomize",
            "Blizzard_TimerunningCharacterCreate",
        ],
    }
}

/// Whether runtime loading excludes this addon for the active client profile.
pub fn is_addon_excluded_for_active_profile(addon_name: &str) -> bool {
    excluded_addons_for_active_profile().contains(&addon_name)
}

/// Whether runtime loading skips this TOC entry for the active client profile.
pub fn is_addon_toc_file_excluded_for_active_profile(toc: &TocFile, file: &Path) -> bool {
    addon::should_skip_addon_file(toc, file)
}

/// Whether runtime loading visits this TOC entry in any environment pass.
pub fn is_addon_toc_file_loaded_for_active_profile(
    folder_name: &str,
    toc: &TocFile,
    index: usize,
) -> bool {
    let loads_normally = toc.file_allows_environment(index, toc.is_secure_env());
    let replays_securely = addon::is_secure_replay_library_addon(folder_name)
        && !toc.is_secure_env()
        && toc.file_use_secure_env(index).is_none()
        && toc.file_allows_environment(index, true);
    loads_normally || replays_securely
}

fn excluded_addons_for_active_profile() -> &'static [&'static str] {
    match crate::client_profile::ACTIVE {
        crate::client_profile::ClientProfile::Mists => &["Blizzard_Deprecated_ArenaUI"],
        _ => &[],
    }
}

/// Pull required dependencies and `LoadManagers` entries into startup discovery.
///
/// The candidate pool contains LoadOnDemand built-in addons and every eligible non-built-in
/// TOC, so unrelated non-built-in directories remain excluded unless a retained root requires
/// them through a dependency or manager entry.
fn pull_startup_prerequisites(
    addons: &mut HashMap<String, TocEntry>,
    lod_pool: &mut HashMap<String, TocEntry>,
    extra_dependencies: &HashMap<String, Vec<String>>,
    screen: ScreenKind,
) {
    let mut needed = collect_startup_prerequisites(addons, lod_pool, extra_dependencies, screen);
    while let Some(name) = needed.pop() {
        pull_startup_prerequisite(&name, addons, lod_pool, &mut needed, screen);
    }
}

fn collect_startup_prerequisites(
    addons: &HashMap<String, TocEntry>,
    lod_pool: &HashMap<String, TocEntry>,
    extra_dependencies: &HashMap<String, Vec<String>>,
    screen: ScreenKind,
) -> Vec<String> {
    addons
        .values()
        .flat_map(|(_, toc)| {
            toc.dependencies_for_screen(screen)
                .into_iter()
                .chain(toc.load_managers())
        })
        .chain(
            addons
                .keys()
                .flat_map(|name| extra_dependencies.get(name).into_iter().flatten().cloned()),
        )
        .chain(
            extra_dependencies
                .keys()
                .filter(|name| lod_pool.contains_key(*name))
                .cloned(),
        )
        .filter(|dependency| lod_pool.contains_key(dependency))
        .collect()
}

fn pull_startup_prerequisite(
    name: &str,
    addons: &mut HashMap<String, TocEntry>,
    lod_pool: &mut HashMap<String, TocEntry>,
    needed: &mut Vec<String>,
    screen: ScreenKind,
) {
    if addons.contains_key(name) {
        return;
    }
    let Some((toc_path, toc)) = lod_pool.remove(name) else {
        return;
    };
    for dependency in toc
        .dependencies_for_screen(screen)
        .into_iter()
        .chain(toc.load_managers())
    {
        if lod_pool.contains_key(&dependency) {
            needed.push(dependency);
        }
    }
    addons.insert(name.to_string(), (toc_path, toc));
}

#[cfg(test)]
mod tests;
