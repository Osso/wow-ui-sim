//! Addon loading internals.

pub use sim_loading::loader::addon::AddonContext;
use sim_loading::loader::addon::EnvironmentPass;
pub(crate) use sim_loading::loader::addon::LoadingAddonGuard;
use sim_loading::loader::addon::LoadingEnvironmentGuard;
use sim_loading::loader::addon::addon_file_context;
use sim_loading::loader::addon::addon_folder_name;
use sim_loading::loader::addon::copy_owned_secure_types;
use sim_loading::loader::addon::empty_load_result;
use sim_loading::loader::addon::enter_secure_load_path;
use sim_loading::loader::addon::file_uses_secure_env;
use sim_loading::loader::addon::finish_secure_dependency_requests;
use sim_loading::loader::addon::is_blizzard_addon;
use sim_loading::loader::addon::is_secure_raid_warning_frame_xml;
use sim_loading::loader::addon::leave_secure_load_path;
use sim_loading::loader::addon::normalize_toc_relative_path;
use sim_loading::loader::addon::profile_binding_file;
use sim_loading::loader::addon::read_secure_dependency_toc;
use sim_loading::loader::addon::record_dependency_result;
use sim_loading::loader::addon::secure_dependency_names;
use sim_loading::loader::addon::secure_dependency_pass;
use sim_loading::loader::addon::update_addon_metadata;
use sim_loading::loader::addon::warn_missing_addon_file;
mod nil_symbol_reports;

use crate::lua_api::LoaderEnv;
use crate::lua_api::state::SimState;
use crate::saved_variables::SavedVariablesManager;
use crate::toc::TocFile;
use rilua::Val;
use std::collections::HashSet;
use std::path::Path;
use std::rc::Rc;

use super::LoadResult;
use super::addon_saved_variables::{
    maybe_init_saved_variables, maybe_restore_clobbered_saved_variables,
};
use super::error::LoadError;
use super::file_diagnostics::is_recorded_xml_failure;
#[cfg(test)]
use super::file_diagnostics::uses_wrath_file_diagnostics;
use super::xml_file::load_xml_file;
use nil_symbol_reports::{append_nil_symbol_diagnostics, enter_nil_symbol_environment};

fn enter_loading_environment(env: &LoaderEnv<'_>, secure_env: bool) -> LoadingEnvironmentGuard {
    let previous_secure_env = env
        .state()
        .borrow_mut()
        .loading_addon_secure_env
        .replace(secure_env);
    LoadingEnvironmentGuard {
        state: Rc::clone(env.state()),
        previous_secure_env,
    }
}

pub(super) fn load_addon_bootstrap_internal(
    env: &LoaderEnv<'_>,
    toc: &TocFile,
) -> Result<LoadResult, LoadError> {
    let folder_name = toc
        .addon_dir
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or(&toc.name);
    let mut result = empty_load_result(toc);
    let loaded = addon_loaded_in_environment(env, folder_name, false)
        || addon_loaded_in_environment(env, folder_name, true);
    if !toc.has_bootstrap_files() || loaded {
        return Ok(result);
    }
    let guard = begin_addon_load(env, folder_name, toc)?;
    let ctx = build_addon_context(env, toc, folder_name)?;
    let start = env.state().borrow().nil_symbol_accesses.len();
    load_addon_files(
        env,
        toc,
        folder_name,
        &ctx,
        EnvironmentPass::Bootstrap,
        &mut result,
    );
    append_nil_symbol_diagnostics(env, guard.addon_index(), &toc.name, start, &mut result);
    append_pending_nested_addon_diagnostics(env, guard.addon_index(), &mut result);
    Ok(result)
}

/// Internal addon loading with optional saved variables.
pub fn load_addon_internal(
    env: &LoaderEnv<'_>,
    toc: &TocFile,
    saved_vars_mgr: Option<&mut SavedVariablesManager>,
) -> Result<LoadResult, LoadError> {
    let folder_name = addon_folder_name(toc);
    let pass = if toc.is_secure_env() {
        if addon_loaded_in_environment(env, folder_name, false) {
            EnvironmentPass::SecureDependency
        } else {
            EnvironmentPass::Secure
        }
    } else {
        EnvironmentPass::Normal
    };
    if let Some(manager) = saved_vars_mgr.as_deref() {
        env.state()
            .borrow_mut()
            .on_demand_saved_variables
            .get_or_insert_with(|| Box::new(manager.for_on_demand_addons()));
    }
    let mut secure_load_path = HashSet::new();
    load_addon_internal_with_pass(env, toc, saved_vars_mgr, pass, &mut secure_load_path)
}

fn addon_loaded_in_environment(env: &LoaderEnv<'_>, folder_name: &str, secure: bool) -> bool {
    env.state()
        .borrow()
        .addons
        .iter()
        .find(|addon| addon.folder_name == folder_name)
        .is_some_and(|addon| addon.is_loaded_in_environment(secure))
}

fn load_addon_internal_with_pass(
    env: &LoaderEnv<'_>,
    toc: &TocFile,
    saved_vars_mgr: Option<&mut SavedVariablesManager>,
    pass: EnvironmentPass,
    secure_load_path: &mut HashSet<String>,
) -> Result<LoadResult, LoadError> {
    let folder_name = addon_folder_name(toc);
    let secure = pass.is_secure_load();
    let mut result = empty_load_result(toc);
    if addon_loaded_in_environment(env, folder_name, secure) {
        return Ok(result);
    }
    if !enter_secure_load_path(secure, secure_load_path, folder_name) {
        return Ok(result);
    }

    let load_result = load_addon_internal_body(
        env,
        toc,
        folder_name,
        saved_vars_mgr,
        pass,
        secure_load_path,
        &mut result,
    );
    leave_secure_load_path(secure, secure_load_path, folder_name);
    load_result.map(|()| result)
}

fn load_addon_internal_body(
    env: &LoaderEnv<'_>,
    toc: &TocFile,
    folder_name: &str,
    saved_vars_mgr: Option<&mut SavedVariablesManager>,
    pass: EnvironmentPass,
    secure_load_path: &mut HashSet<String>,
    result: &mut LoadResult,
) -> Result<(), LoadError> {
    let saved_vars_mgr =
        prepare_saved_variables(env, toc, folder_name, saved_vars_mgr, pass, result);
    let ctx = build_addon_context(env, toc, folder_name)?;
    let loading_guard =
        begin_addon_load_in_environment(env, folder_name, toc, pass.use_secure_env(&ctx))?;
    load_secure_dependencies_for_pass(env, toc, pass, result, secure_load_path)?;
    load_addon_files_and_finish(env, toc, &ctx, pass, saved_vars_mgr, loading_guard, result);
    Ok(())
}

/// A secure addon loads its dependencies in the secure environment too: VERIFIED for Retail, PTR,
/// Forever and Mists (answer 375 c4), INFERRED for Era and Anniversary. Wrath has no secure addon.
fn load_secure_dependencies_for_pass(
    env: &LoaderEnv<'_>,
    toc: &TocFile,
    pass: EnvironmentPass,
    result: &mut LoadResult,
    secure_load_path: &mut HashSet<String>,
) -> Result<(), LoadError> {
    if pass.is_secure_load() {
        load_secure_dependencies(env, toc, result, secure_load_path)?;
    }
    Ok(())
}

fn load_addon_files_and_finish(
    env: &LoaderEnv<'_>,
    toc: &TocFile,
    ctx: &AddonContext<'_>,
    pass: EnvironmentPass,
    saved_vars_mgr: Option<&mut SavedVariablesManager>,
    loading_guard: LoadingAddonGuard,
    result: &mut LoadResult,
) {
    let nil_symbol_access_start = env.state().borrow().nil_symbol_accesses.len();
    let addon_name = result.name.clone();
    if pass == EnvironmentPass::SecureDependency {
        publish_loaded_xml_names(env, loading_guard.addon_index(), result);
    }
    load_addon_files(env, toc, ctx.name, ctx, pass, result);
    apply_addon_post_load(env, toc, ctx.name, ctx, pass, saved_vars_mgr, result);
    finish_addon_load(
        env,
        loading_guard,
        &addon_name,
        nil_symbol_access_start,
        result,
    );
}

fn prepare_saved_variables<'a>(
    env: &LoaderEnv<'_>,
    toc: &TocFile,
    folder_name: &str,
    saved_vars_mgr: Option<&'a mut SavedVariablesManager>,
    pass: EnvironmentPass,
    result: &mut LoadResult,
) -> Option<&'a mut SavedVariablesManager> {
    if pass == EnvironmentPass::SecureDependency {
        return None;
    }
    if crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::Wrath {
        saved_vars_mgr
    } else {
        maybe_init_saved_variables(env, toc, folder_name, saved_vars_mgr, result)
    }
}

fn apply_addon_post_load(
    env: &LoaderEnv<'_>,
    toc: &TocFile,
    folder_name: &str,
    ctx: &AddonContext<'_>,
    pass: EnvironmentPass,
    saved_vars_mgr: Option<&mut SavedVariablesManager>,
    result: &mut LoadResult,
) {
    if pass == EnvironmentPass::SecureDependency {
        return;
    }
    if folder_name == "Blizzard_SharedXML" {
        apply_help_tip_choice(env, result);
    }
    if folder_name == "Blizzard_FrameXML" {
        load_modified_click_defaults(env, toc, result);
        load_profile_game_bindings(env, toc, ctx, result);
    }
    finish_bindings_and_saved_variables(env, toc, folder_name, ctx, saved_vars_mgr, result);
}

/// Hide the help tips with the switch of the stock `HelpTip`. No stock file uses this flag name.
fn apply_help_tip_choice(env: &LoaderEnv<'_>, result: &mut LoadResult) {
    if env.state().borrow().show_help_tips {
        return;
    }
    let hide = "if HelpTip then HelpTip:SetHelpTipsEnabled('SimulatorHost', false) end";
    if let Err(error) = env.exec(hide) {
        result.warnings.push(format!("help tips: {error}"));
    }
}

fn finish_bindings_and_saved_variables(
    env: &LoaderEnv<'_>,
    toc: &TocFile,
    folder_name: &str,
    ctx: &AddonContext<'_>,
    saved_vars_mgr: Option<&mut SavedVariablesManager>,
    result: &mut LoadResult,
) {
    load_conventional_bindings(env, toc, ctx, result);
    if crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::Wrath {
        maybe_init_saved_variables(env, toc, folder_name, saved_vars_mgr, result);
    } else {
        maybe_restore_clobbered_saved_variables(env, folder_name);
    }
}

fn finish_addon_load(
    env: &LoaderEnv<'_>,
    mut loading_guard: LoadingAddonGuard,
    addon_name: &str,
    nil_symbol_access_start: usize,
    result: &mut LoadResult,
) {
    let addon_index = loading_guard.addon_index();
    append_nil_symbol_diagnostics(
        env,
        addon_index,
        addon_name,
        nil_symbol_access_start,
        result,
    );
    append_pending_nested_addon_diagnostics(env, addon_index, result);
    loading_guard.commit_loaded();
}

fn load_secure_dependencies(
    env: &LoaderEnv<'_>,
    toc: &TocFile,
    result: &mut LoadResult,
    secure_load_path: &mut HashSet<String>,
) -> Result<(), LoadError> {
    let screen = env.state().borrow().screen_kind;
    let Some(addon_root) = toc.addon_dir.parent() else {
        return Ok(());
    };
    for (name, required) in secure_dependency_names(toc, screen) {
        load_secure_dependency(
            env,
            addon_root,
            screen,
            &name,
            required,
            result,
            secure_load_path,
        )?;
    }
    Ok(())
}

fn load_secure_dependency(
    env: &LoaderEnv<'_>,
    addon_root: &Path,
    screen: crate::screen::ScreenKind,
    dependency: &str,
    required: bool,
    result: &mut LoadResult,
    secure_load_path: &mut HashSet<String>,
) -> Result<(), LoadError> {
    let Some(dependency_toc) =
        read_secure_dependency_toc(&env.toc_cache(), addon_root, dependency, required, screen)?
    else {
        return Ok(());
    };
    load_secure_dependency_toc(
        env,
        &dependency_toc,
        dependency,
        required,
        result,
        secure_load_path,
    )
}

fn load_secure_dependency_toc(
    env: &LoaderEnv<'_>,
    dependency_toc: &TocFile,
    dependency: &str,
    required: bool,
    result: &mut LoadResult,
    secure_load_path: &mut HashSet<String>,
) -> Result<(), LoadError> {
    let folder_name = addon_folder_name(dependency_toc);
    let ordinary_loaded = addon_loaded_in_environment(env, folder_name, false);
    // R88t requires this secure request regardless of the ordinary request result. Evidence: pr46-49-decomp-answers.md, sections R88t.
    let ordinary_result = load_ordinary_dependency_if_needed(
        env,
        dependency_toc,
        dependency,
        required,
        ordinary_loaded,
        result,
        secure_load_path,
    );
    let secure_result = load_dependency_in_secure_environment(
        env,
        dependency_toc,
        ordinary_loaded,
        secure_load_path,
    );
    finish_secure_dependency_requests(result, dependency, required, ordinary_result, secure_result)
}

fn load_dependency_in_secure_environment(
    env: &LoaderEnv<'_>,
    toc: &TocFile,
    ordinary_loaded: bool,
    secure_load_path: &mut HashSet<String>,
) -> Result<LoadResult, LoadError> {
    let secure_pass = secure_dependency_pass(ordinary_loaded, toc.is_secure_env());
    load_addon_internal_with_pass(env, toc, None, secure_pass, secure_load_path)
}

fn load_ordinary_dependency_if_needed(
    env: &LoaderEnv<'_>,
    dependency_toc: &TocFile,
    dependency: &str,
    required: bool,
    ordinary_loaded: bool,
    result: &mut LoadResult,
    secure_load_path: &mut HashSet<String>,
) -> Result<(), LoadError> {
    if dependency_toc.is_secure_env() || ordinary_loaded {
        return Ok(());
    }
    load_dependency_ordinary_pass(
        env,
        dependency_toc,
        dependency,
        required,
        result,
        secure_load_path,
    )
}

fn load_dependency_ordinary_pass(
    env: &LoaderEnv<'_>,
    toc: &TocFile,
    dependency: &str,
    required: bool,
    result: &mut LoadResult,
    secure_load_path: &mut HashSet<String>,
) -> Result<(), LoadError> {
    let normal_result =
        load_addon_internal_with_pass(env, toc, None, EnvironmentPass::Normal, secure_load_path);
    record_dependency_result(result, dependency, required, normal_result, "ordinary")
}

pub(crate) fn append_pending_nested_addon_diagnostics(
    env: &LoaderEnv<'_>,
    addon_index: u16,
    result: &mut LoadResult,
) {
    let pending = env
        .state()
        .borrow_mut()
        .pending_nested_addon_diagnostics
        .remove(&addon_index);
    if let Some(pending) = pending {
        result.extend_diagnostics(pending);
    }
}

fn build_addon_context<'a>(
    env: &LoaderEnv<'a>,
    toc: &'a TocFile,
    folder_name: &'a str,
) -> Result<AddonContext<'a>, LoadError> {
    let addon_table = env
        .create_addon_table()
        .map_err(|e| LoadError::Lua(e.to_string()))?;
    env.with_state(|state| {
        crate::c_api::c_addons_local_table::retain_namespace(state, folder_name, addon_table, toc);
        Ok::<(), LoadError>(())
    })?;

    Ok(AddonContext {
        name: folder_name,
        table: addon_table,
        addon_root: &toc.addon_dir,
        use_secure_env: toc.is_secure_env(),
        taint: !is_blizzard_addon(toc),
    })
}

pub(crate) fn begin_addon_load(
    env: &LoaderEnv<'_>,
    folder_name: &str,
    toc: &TocFile,
) -> Result<LoadingAddonGuard, LoadError> {
    begin_addon_load_in_environment(env, folder_name, toc, toc.is_secure_env())
}

fn begin_addon_load_in_environment(
    env: &LoaderEnv<'_>,
    folder_name: &str,
    toc: &TocFile,
    secure_env: bool,
) -> Result<LoadingAddonGuard, LoadError> {
    let addon_idx = resolve_addon_index(env, folder_name);
    let mut state = env.state().borrow_mut();
    let previous_secure_env = state.loading_addon_secure_env.replace(secure_env);
    let entered = !state.loading_addon_stack.contains(&addon_idx);
    if entered && let Err(error) = prepare_addon_load_state(&mut state, addon_idx, folder_name, toc)
    {
        state.loading_addon_secure_env = previous_secure_env;
        return Err(error);
    }

    Ok(LoadingAddonGuard {
        state: Rc::clone(env.state()),
        addon_idx,
        entered,
        finished: false,
        secure_env,
        previous_secure_env,
    })
}

fn prepare_addon_load_state(
    state: &mut SimState,
    addon_idx: u16,
    folder_name: &str,
    toc: &TocFile,
) -> Result<(), LoadError> {
    update_addon_metadata(state, addon_idx, folder_name, toc);
    #[cfg(feature = "retail-12-0-7")]
    crate::c_api::c_ui_file_asset::register_loaded_addon_files(state, folder_name, &toc.addon_dir)
        .map_err(|error| LoadError::io_with_path(&toc.addon_dir, error))?;
    state.loading_addon_stack.push(addon_idx);
    state.loading_addon_index = Some(addon_idx);
    Ok(())
}

/// Find or auto-register addon in the addon list, returning its index.
fn resolve_addon_index(env: &LoaderEnv<'_>, folder_name: &str) -> u16 {
    let mut s = env.state().borrow_mut();
    let idx = s
        .addons
        .iter()
        .position(|a| a.folder_name == folder_name)
        .unwrap_or_else(|| {
            let idx = s.addons.len();
            s.addons.push(crate::lua_api::AddonInfo {
                folder_name: folder_name.to_string(),
                title: folder_name.to_string(),
                enabled: true,
                ..Default::default()
            });
            idx
        });
    idx as u16
}

/// Load Lua/XML files from the directory selected by the TOC.
fn load_addon_files(
    env: &LoaderEnv<'_>,
    toc: &TocFile,
    folder_name: &str,
    ctx: &AddonContext,
    pass: EnvironmentPass,
    result: &mut LoadResult,
) {
    for (index, (file_rel, file)) in toc.files.iter().zip(toc.file_paths()).enumerate() {
        if !should_load_addon_file(env, toc, ctx, pass, index, file_rel) {
            continue;
        }
        let file_ctx = addon_file_context(toc, ctx, index, pass);
        if pass == EnvironmentPass::Normal && crate::xml::runtime().duplicate_file_load {
            let line = toc.file_lines.get(index).copied().unwrap_or(1);
            record_toc_file_load(env, folder_name, file_rel, line);
        }
        if std::env::var("WOW_SIM_VERBOSE").is_ok() {
            println!("  loading file {}", file_rel.display());
        }
        if toc.file_is_bootstrap(index) && file.is_file() {
            mark_bootstrap_file_started(env, folder_name, (index, file_ctx.use_secure_env));
        }
        load_addon_file(env, &file_ctx, result, &file, file_rel);
    }
}

fn record_toc_file_load(env: &LoaderEnv<'_>, folder_name: &str, file_rel: &Path, line: usize) {
    let normalized = normalize_toc_relative_path(file_rel);
    let key = format!("{folder_name}/{normalized}");
    let mut sim = env.state().borrow_mut();
    if let Some(first) = sim.toc_file_locations.get(&key).copied() {
        sim.queue_operation_warning(format!(
            "Duplicate File Load Detected. [Interface/AddOns/{key}] first loaded at [UnknownFile:{first}]"
        ));
    } else {
        sim.toc_file_locations.insert(key, line);
    }
}

fn should_load_addon_file(
    env: &LoaderEnv<'_>,
    toc: &TocFile,
    ctx: &AddonContext,
    pass: EnvironmentPass,
    index: usize,
    file_rel: &Path,
) -> bool {
    if !loads_file_in_bootstrap_phase(env, toc, ctx, pass, index) {
        return false;
    }
    if !toc.file_allows_screen(index, env.state().borrow().screen_kind) {
        return false;
    }
    if skips_loaded_dependency_xml(env, ctx, pass, file_rel) {
        return false;
    }
    if pass.skips_explicit_environment() && toc.file_use_secure_env(index).is_some() {
        return false;
    }
    toc.file_allows_environment(index, pass.use_secure_env(ctx))
}

/// INFERRED (R88h192; R88h207 pending): make the dependency's existing XML
/// names visible without recreating its tree or repeating OnLoad.
fn publish_loaded_xml_names(env: &LoaderEnv<'_>, index: u16, result: &mut LoadResult) {
    let names = {
        let sim = env.state().borrow();
        let addon = &sim.addons[index as usize];
        if !addon.loaded {
            return;
        }
        addon.ordinary_xml_names.clone()
    };
    let publication = env.with_state(|state| {
        use crate::lua_api::globals::security::publish_secure_env_key_if_vacant;
        use crate::lua_api::methods::{extract_frame_id, table_get};
        for (name, id) in names {
            let value = table_get(state, Val::Table(state.global), &name);
            if extract_frame_id(state, value) == Some(id) {
                publish_secure_env_key_if_vacant(state, &name, value)?;
            }
        }
        Ok::<(), rilua::LuaError>(())
    });
    if let Err(error) = publication {
        result
            .warnings
            .push(format!("Secure XML name publication: {error}"));
    }
}

/// INFERRED (R88g.1, R88t.t1/t2): a secure dependency Lua pass must not replay its loaded XML frame tree.
fn skips_loaded_dependency_xml(
    env: &LoaderEnv<'_>,
    ctx: &AddonContext<'_>,
    pass: EnvironmentPass,
    file_rel: &Path,
) -> bool {
    let retail_raid_warning_xml = is_secure_raid_warning_frame_xml(ctx, pass, file_rel);
    let loaded_dependency_xml = pass == EnvironmentPass::SecureDependency
        && file_rel
            .extension()
            .is_some_and(|extension| extension == "xml")
        && addon_loaded_in_environment(env, ctx.name, false);
    retail_raid_warning_xml || loaded_dependency_xml
}

fn load_modified_click_defaults(env: &LoaderEnv<'_>, toc: &TocFile, result: &mut LoadResult) {
    let Some(filename) = profile_binding_file() else {
        return;
    };
    let path = toc.addon_dir.join(filename);
    let ui = match crate::xml::parse_xml_file(&path) {
        Ok(ui) => ui,
        Err(error) => {
            result.warnings.push(format!("{}: {error}", path.display()));
            return;
        }
    };
    let install = install_modified_click_defaults(env, ui.elements);
    if let Err(error) = install {
        result.warnings.push(format!(
            "{}: installing modified-click defaults: {error}",
            path.display()
        ));
    }
}

fn install_modified_click_defaults(
    env: &LoaderEnv<'_>,
    elements: Vec<crate::xml::XmlElement>,
) -> crate::Result<()> {
    let bindings = elements.into_iter().filter_map(|element| {
        let crate::xml::XmlElement::ModifiedClick(click) = element else {
            return None;
        };
        let binding = click.default.unwrap_or_else(|| "NONE".to_owned());
        Some((click.action?, binding))
    });
    env.with_state(|state| {
        crate::lua_api::methods::borrow_state_mut(state)?.modified_clicks = bindings.collect();
        Ok(())
    })
}

fn load_profile_game_bindings(
    env: &LoaderEnv<'_>,
    toc: &TocFile,
    ctx: &AddonContext<'_>,
    result: &mut LoadResult,
) {
    let Some(filename) = profile_binding_file() else {
        return;
    };
    let path = toc.addon_dir.join(filename);
    if let Err(error) = load_xml_file(env, &path, ctx, &mut result.timing, &mut result.warnings) {
        result.warnings.push(format!("{}: {error}", path.display()));
    }
}

/// The client loads the `Bindings.xml` of an addon directory with the addon. A TOC that lists it
/// already loaded it.
fn load_conventional_bindings(
    env: &LoaderEnv<'_>,
    toc: &TocFile,
    ctx: &AddonContext<'_>,
    result: &mut LoadResult,
) {
    let path = toc.addon_dir.join("Bindings.xml");
    if !path.is_file() || toc.file_paths().contains(&path) {
        return;
    }
    if let Err(error) = load_xml_file(env, &path, ctx, &mut result.timing, &mut result.warnings) {
        result.warnings.push(format!("{}: {error}", path.display()));
    }
}

/// The bootstrap operation runs only annotated files. An annotated file runs once per environment.
fn loads_file_in_bootstrap_phase(
    env: &LoaderEnv<'_>,
    toc: &TocFile,
    ctx: &AddonContext<'_>,
    pass: EnvironmentPass,
    index: usize,
) -> bool {
    if !toc.file_is_bootstrap(index) {
        return pass != EnvironmentPass::Bootstrap;
    }
    let file = (index, file_uses_secure_env(toc, ctx, index, pass));
    !env.state()
        .borrow()
        .addons
        .iter()
        .any(|addon| addon.folder_name == ctx.name && addon.started_bootstrap_files.contains(&file))
}

fn mark_bootstrap_file_started(env: &LoaderEnv<'_>, folder_name: &str, file: (usize, bool)) {
    let mut state = env.state().borrow_mut();
    if let Some(addon) = state
        .addons
        .iter_mut()
        .find(|addon| addon.folder_name == folder_name)
    {
        addon.started_bootstrap_files.insert(file);
    }
}

fn load_addon_file(
    env: &LoaderEnv<'_>,
    ctx: &AddonContext<'_>,
    result: &mut LoadResult,
    file: &std::path::Path,
    declared_rel: &std::path::Path,
) {
    let _loading_environment_guard = enter_loading_environment(env, ctx.use_secure_env);
    let _nil_symbol_environment_guard = enter_nil_symbol_environment(env, ctx.use_secure_env);
    if !file.is_file() {
        warn_missing_addon_file(&mut result.warnings, ctx, file);
        return;
    }

    match file.extension().and_then(|ext| ext.to_str()).unwrap_or("") {
        "lua" => load_addon_lua_file(env, ctx, result, file, declared_rel),
        "xml" => load_addon_xml_file(env, ctx, result, file, declared_rel),
        _ => result
            .warnings
            .push(format!("{}: unknown file type", file.display())),
    }
}

fn load_addon_lua_file(
    env: &LoaderEnv<'_>,
    ctx: &AddonContext<'_>,
    result: &mut LoadResult,
    file: &std::path::Path,
    declared_rel: &std::path::Path,
) {
    let chunk_name = sim_addon_source::addon_chunk_name(ctx.name, &declared_rel.to_string_lossy());
    let load_result =
        super::lua_file::load_lua_file_named(env, file, &chunk_name, ctx, &mut result.timing);
    match load_result {
        Ok(()) => {
            result.lua_files += 1;
            if let Err(error) = publish_owned_secure_types(env, ctx, file) {
                result.warnings.push(format!("{}: {error}", file.display()));
            }
        }
        Err(error) => result
            .warnings
            .push(format!("{}: {}", file.display(), error)),
    }
}

/// INFERRED (R88h192; R88h207 pending): expose only the Blizzard owner's
/// factories to secure-file consumers. Do not share a mutable namespace.
fn publish_owned_secure_types(
    env: &LoaderEnv<'_>,
    ctx: &AddonContext<'_>,
    file: &Path,
) -> rilua::LuaResult<()> {
    if !crate::client_profile::has_secure_publication_table()
        || ctx.taint
        || ctx.use_secure_env
        || ctx.name != "Blizzard_SharedXMLBase"
        || !file.ends_with("SecureTypes.lua")
    {
        return Ok(());
    }
    env.with_state(copy_owned_secure_types)
}

fn load_addon_xml_file(
    env: &LoaderEnv<'_>,
    ctx: &AddonContext<'_>,
    result: &mut LoadResult,
    file: &std::path::Path,
    declared_rel: &std::path::Path,
) {
    let restore_add_to_secure_env = enable_secure_xml_frame_exports(env, ctx);
    let declared = sim_addon_source::xml_file_chunk_name(ctx.name, &declared_rel.to_string_lossy());
    let load_result = super::xml_file::load_xml_file_declared(
        env,
        file,
        &declared,
        ctx,
        &mut result.timing,
        &mut result.warnings,
    );
    restore_secure_xml_frame_exports(env, restore_add_to_secure_env);

    match load_result {
        Ok(count) => {
            result.xml_files += 1;
            result.lua_files += count;
        }
        Err(error) if is_recorded_xml_failure(&error) => {}
        Err(error) => result
            .warnings
            .push(format!("{}: {}", file.display(), error)),
    }
}

fn enable_secure_xml_frame_exports(env: &LoaderEnv<'_>, ctx: &AddonContext<'_>) -> Option<bool> {
    if !ctx.use_secure_env {
        return None;
    }

    let mut state = env.state().borrow_mut();
    let previous = state.loading_add_to_secure_env;
    state.loading_add_to_secure_env = true;
    Some(previous)
}

fn restore_secure_xml_frame_exports(env: &LoaderEnv<'_>, previous: Option<bool>) {
    let Some(previous) = previous else {
        return;
    };
    env.state().borrow_mut().loading_add_to_secure_env = previous;
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use crate::lua_api::WowLuaEnv;
    use crate::toc::TocFile;

    use super::{build_addon_context, load_addon_internal};

    #[cfg(feature = "client-wowforever")]
    fn write_addon(root: &Path, name: &str, toc: &str, lua: &str) -> std::path::PathBuf {
        let addon_dir = root.join(name);
        std::fs::create_dir_all(&addon_dir).unwrap();
        std::fs::write(addon_dir.join(format!("{name}.toc")), toc).unwrap();
        std::fs::write(addon_dir.join("Main.lua"), lua).unwrap();
        addon_dir
    }

    #[test]
    fn blizzard_talent_ui_context_is_not_tainted() {
        let env = WowLuaEnv::new().unwrap();
        let addon_dir = Path::new("/repo/Interface/BlizzardUI/Blizzard_TalentUI");
        let toc = TocFile::parse(
            addon_dir,
            "## Title: Blizzard Talent UI\n## AllowLoad: Game\nMain.lua",
        );

        let ctx = build_addon_context(&env.loader_env(), &toc, "Blizzard_TalentUI").unwrap();

        assert!(
            !ctx.taint,
            "Blizzard_TalentUI loader context must not stamp addon taint"
        );
    }

    #[test]
    fn cached_blizzard_ui_context_is_not_tainted() {
        let env = WowLuaEnv::new().unwrap();
        let addon_dir = Path::new("/tmp/wow-ui-sim/blizzard-ui/Blizzard_Menu");
        let toc = TocFile::parse(
            addon_dir,
            "## Title: Blizzard Menu\n## AllowLoad: Both\nMenu.lua",
        );

        let ctx = build_addon_context(&env.loader_env(), &toc, "Blizzard_Menu").unwrap();

        assert!(
            !ctx.taint,
            "CASC-cached Blizzard UI source must not stamp addon taint"
        );
    }

    #[test]
    fn secure_environment_context_is_not_tainted() {
        let env = WowLuaEnv::new().unwrap();
        let addon_dir = Path::new("/tmp/wow-ui-sim/blizzard-ui/Blizzard_ClassTrialSecure");
        let toc = TocFile::parse(
            addon_dir,
            "## Title: Blizzard Class Trial Secure\n## UseSecureEnvironment: 1\nSecure.lua",
        );

        let ctx =
            build_addon_context(&env.loader_env(), &toc, "Blizzard_ClassTrialSecure").unwrap();

        assert!(
            !ctx.taint,
            "secure-environment Blizzard helpers must not stamp addon taint"
        );
    }

    #[test]
    fn blizzard_folder_context_is_not_tainted_without_allow_load() {
        let env = WowLuaEnv::new().unwrap();
        let addon_dir = Path::new("/tmp/wow-ui-sim/blizzard-ui/Blizzard_PersonalResourceDisplay");
        let toc = TocFile::parse(
            addon_dir,
            "## Title: Blizzard_PersonalResourceDisplay\n## AllowLoadGameType: mainline\nMain.lua",
        );

        let ctx = build_addon_context(&env.loader_env(), &toc, "Blizzard_PersonalResourceDisplay")
            .unwrap();

        assert!(
            !ctx.taint,
            "internal Blizzard_* addon folders must not stamp addon taint"
        );
    }

    #[test]
    fn path_alone_does_not_make_addon_untainted() {
        let env = WowLuaEnv::new().unwrap();
        let addon_dir = Path::new("/tmp/wow-ui-sim/blizzard-ui/TestAddon");
        let toc = TocFile::parse(addon_dir, "## Title: TestAddon\nMain.lua");

        let ctx = build_addon_context(&env.loader_env(), &toc, "TestAddon").unwrap();

        assert!(
            ctx.taint,
            "paths are not trusted as Blizzard taint semantics"
        );
    }

    #[test]
    fn third_party_addon_context_is_tainted() {
        let env = WowLuaEnv::new().unwrap();
        let addon_dir = Path::new("/repo/Interface/AddOns/TestAddon");
        let toc = TocFile::parse(addon_dir, "## Title: Test Addon\nMain.lua");

        let ctx = build_addon_context(&env.loader_env(), &toc, "TestAddon").unwrap();

        assert!(ctx.taint, "third-party addon code must be taint stamped");
    }

    #[cfg(feature = "client-wowforever")]
    #[test]
    fn secure_addon_toc_dependency_replays_into_secure_environment() {
        let env = WowLuaEnv::new().unwrap();
        let temp = tempfile::tempdir().unwrap();
        let provider_dir = write_addon(
            temp.path(),
            "ReplayProvider",
            "## AllowLoad: Game\nMain.lua\n",
            "ReplayProviderValue = function() return 'from-provider' end",
        );
        write_addon(
            temp.path(),
            "ReplayConsumer",
            "## UseSecureEnvironment: 1\n## OptionalDep: ReplayProvider\nMain.lua\n",
            "",
        );
        env.scan_and_register_addons(temp.path());
        let toc = TocFile::from_file(&provider_dir.join("ReplayProvider.toc")).unwrap();

        load_addon_internal(&env.loader_env(), &toc, None).unwrap();

        let replayed: (String, String) = env
            .eval("return type(__secureenv.ReplayProviderValue), __secureenv.ReplayProviderValue()")
            .unwrap();
        assert_eq!(replayed, ("function".into(), "from-provider".into()));
    }

    #[test]
    fn missing_toc_files_warn_without_calling_lua_error_handler() {
        let env = WowLuaEnv::new().unwrap();
        env.exec(
            r#"
            __missing_file_error_count = 0
            seterrorhandler(function(message)
                __missing_file_error_count = __missing_file_error_count + 1
                __missing_file_last_error = message
            end)
            "#,
        )
        .unwrap();

        let temp = tempfile::tempdir().unwrap();
        let addon_dir = temp.path().join("MissingFiles");
        std::fs::create_dir(&addon_dir).unwrap();
        let toc = TocFile::parse(
            &addon_dir,
            "## Title: Missing Files\nMissing.lua\nMissing.xml\n",
        );

        let result = load_addon_internal(&env.loader_env(), &toc, None).unwrap();
        let error_count: i32 = env.eval("return __missing_file_error_count").unwrap();

        assert_eq!(error_count, 0);
        assert_eq!(result.lua_files, 0);
        assert_eq!(result.xml_files, 0);
        assert_eq!(result.warnings.len(), 2);
        let lua_warning = format!(
            "{}: IO error: No such file or directory (os error 2)",
            addon_dir.join("Missing.lua").display()
        );
        let xml_warning = if super::uses_wrath_file_diagnostics() {
            "Couldn't open Interface\\AddOns\\MissingFiles\\Missing.xml".to_string()
        } else {
            format!(
                "{}: IO error: No such file or directory (os error 2)",
                addon_dir.join("Missing.xml").display()
            )
        };
        assert_eq!(result.warnings, [lua_warning, xml_warning]);
    }
}
