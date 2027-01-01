//! Addon loader - loads addons from TOC files.

pub use sim_loading::loader::BlizzardAddonOverride;
pub use sim_loading::loader::LoadResult;
pub use sim_loading::loader::LoadTiming;
pub use sim_loading::loader::LuaFileTiming;
pub use sim_loading::loader::addon_loaded_arguments;
pub use sim_loading::loader::discover_all_blizzard_addons;
pub use sim_loading::loader::discover_all_blizzard_addons_with_tocs;
pub use sim_loading::loader::discover_blizzard_addon_closure_for_screen;
pub use sim_loading::loader::discover_blizzard_addon_closure_for_screen_with_overrides;
pub use sim_loading::loader::discover_blizzard_addon_closure_with_overrides_and_tocs;
pub use sim_loading::loader::discover_blizzard_addon_closure_with_tocs;
pub use sim_loading::loader::discover_blizzard_addons;
pub use sim_loading::loader::discover_blizzard_addons_for_screen;
pub use sim_loading::loader::discover_blizzard_addons_for_screen_with_tocs;
pub use sim_loading::loader::discover_blizzard_addons_with_tocs;
pub use sim_loading::loader::enter_bytecode_cache_parent_bypass_mode;
pub use sim_loading::loader::enter_bytecode_cache_read_only_mode;
pub use sim_loading::loader::find_toc_file;
pub use sim_loading::loader::is_addon_excluded_for_active_profile;
pub use sim_loading::loader::lua_file_timings_snapshot;
pub(crate) use sim_loading::loader::record_lua_file_timing;
pub use sim_loading::loader::release_prefork_parent_bytecode_cache_memory;
pub use sim_loading::loader::resolve_xml_include_path;
pub use sim_loading::loader::toc_suffix_preferences;
pub(crate) use sim_loading::loader::trace_load_result_diagnostics;
mod addon;
mod addon_order;
mod addon_saved_variables;
#[cfg(test)]
mod addon_saved_variables_tests;
pub(crate) mod button;
pub(crate) mod bytecode_cache;
pub(crate) mod chunk_cache;
mod error;
mod file_diagnostics;
pub(crate) mod helpers;
pub(crate) mod helpers_anim;
mod load_addon_trace;
pub(crate) mod lua_file;
#[cfg(test)]
mod on_demand_saved_variables_tests;
pub(crate) mod own_text;
pub(crate) mod precompiled;
pub(crate) mod region_template;
pub(crate) mod stack_taint;
mod startup_addons;
pub(crate) mod xml_color;
mod xml_file;
mod xml_fontstring;
mod xml_frame;
mod xml_frame_codegen;
pub(crate) mod xml_frame_extras;
pub(crate) mod xml_layer_batch;
mod xml_lifecycle;
mod xml_lua_args;
mod xml_texture;
mod xml_vector_graphics;
use crate::lua_api::LoaderEnv;
pub use crate::lua_api::state::{
    LoadDiagnosticAttribution, LoadDiagnostics, MissingRequirement, MissingRequirementKind,
    NilSymbolEnvironment, NilSymbolObservation, NilSymbolObservationKind,
};
use crate::saved_variables::SavedVariablesManager;
use crate::screen::ScreenKind;
use crate::toc::TocFile;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

pub(crate) use addon::{append_pending_nested_addon_diagnostics, begin_addon_load};
pub use addon_order::{sort_addons_by_dependencies, sort_addons_by_dependencies_with_tocs};
pub use error::LoadError;
pub(crate) use load_addon_trace::{
    LoadAddonTraceOrigin, enter_xml_load_addon_context, runtime_load_addon_origin, trace_load_addon,
};

pub use startup_addons::{
    StartupAddon, StartupAddonLoadKind, discover_blizzard_startup_addons_for_screen,
    discover_blizzard_startup_addons_with_tocs, fires_addon_loaded_before_followers,
    load_blizzard_startup_addons_for_screen, load_startup_addon, load_startup_addon_without_event,
    register_load_with_addons, register_load_with_declarations, resolves_load_with_children,
    startup_bootstrap_eligible, uses_verified_load_with_semantics,
};
mod simple_html;
pub use xml_frame::create_frame_from_xml;
pub(crate) use xml_frame::frame_element_to_type;
pub use xml_frame::{fast_create_frame_profile_body_report, fast_create_frame_profile_report};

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

/// Load an addon from a parsed TOC.
pub fn load_addon_from_toc(env: &LoaderEnv<'_>, toc: &TocFile) -> Result<LoadResult, LoadError> {
    addon::load_addon_internal(env, toc, None)
}

/// Load an addon that the running game requests. Its saved variables take the path of the
/// startup addons; the session save finds them in `SimState::on_demand_saved_variables`.
pub(crate) fn load_addon_on_demand(
    env: &LoaderEnv<'_>,
    toc: &TocFile,
) -> Result<LoadResult, LoadError> {
    // Each load has its own manager, because the addon files can load other addons.
    let mut manager = env
        .state()
        .borrow()
        .on_demand_saved_variables
        .as_ref()
        .map(|loaded| loaded.for_on_demand_addons());
    let result = addon::load_addon_internal(env, toc, manager.as_mut());
    if let Some(manager) = manager
        && let Some(loaded) = &mut env.state().borrow_mut().on_demand_saved_variables
    {
        loaded.absorb(manager);
    }
    result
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

#[cfg(test)]
mod tests;
