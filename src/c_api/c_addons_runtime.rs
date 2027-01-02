use crate::loader::LoadError;
use crate::lua_api::LoaderEnv;
use crate::lua_api::methods::{borrow_lua, borrow_state, create_string, state_handle};
use crate::screen::ScreenKind;
use crate::toc::TocFile;
use rilua::vm::state::LuaState;
use sim_loading::c_api::c_addons::c_addons_runtime::disabled_dep_error;
use sim_loading::c_api::c_addons::c_addons_runtime::index_load_with_declarations;
use sim_loading::c_api::c_addons::c_addons_runtime::is_addon_loaded_by_name;
use sim_loading::c_api::c_addons::c_addons_runtime::is_addon_loading_by_name;
use sim_loading::c_api::c_addons::c_addons_runtime::missing_runtime_addon_error;
use std::collections::HashSet;
use std::rc::Rc;

pub(super) fn load_runtime_addon(state: &mut LuaState, addon_name: &str) -> Result<(), LoadError> {
    let loader_env = LoaderEnv::from_parts_active(
        borrow_lua(state).map_err(|err| LoadError::Lua(err.to_string()))?,
        state_handle(state).map_err(|err| LoadError::Lua(err.to_string()))?,
        state,
    );
    let previous_errors = loader_env.state().borrow().lua_error_records.len();

    let result = load_runtime_addon_under_long_limit(state, &loader_env, addon_name);
    let mut sim = loader_env.state().borrow_mut();
    if let Err(error) = &result {
        sim.mark_addon_initialization_failed(
            addon_name,
            format!("runtime addon {addon_name} failed: {error}"),
        );
    }
    let errors = sim.lua_error_records[previous_errors..].to_vec();
    for error in errors {
        sim.mark_addon_initialization_failed(
            error.addon_name.as_deref().unwrap_or(addon_name),
            format!(
                "runtime addon {addon_name} initialization failed: {}",
                error.message
            ),
        );
    }
    result
}

fn load_runtime_addon_under_long_limit(
    state: &mut LuaState,
    loader_env: &LoaderEnv<'_>,
    addon_name: &str,
) -> Result<(), LoadError> {
    crate::lua_api::execution_budget::with_load_watchdog(state, |state| {
        load_runtime_addon_recursive(state, loader_env, addon_name)
    })
    .map_err(|error| LoadError::Lua(error.to_string()))?
}

fn load_runtime_addon_recursive(
    state: &mut LuaState,
    loader_env: &LoaderEnv<'_>,
    addon_name: &str,
) -> Result<(), LoadError> {
    if is_addon_loaded_by_name(state, addon_name) || is_addon_loading_by_name(state, addon_name) {
        return Ok(());
    }

    load_runtime_addon_with_dependencies(state, loader_env, addon_name)
}

fn load_runtime_addon_with_dependencies(
    state: &mut LuaState,
    loader_env: &LoaderEnv<'_>,
    addon_name: &str,
) -> Result<(), LoadError> {
    let origin = crate::loader::runtime_load_addon_origin(
        borrow_state(state)
            .map(|sim| sim.xml_load_addon_depth)
            .unwrap_or(0),
    );
    crate::loader::trace_load_addon(origin, format!("begin {addon_name}"));
    let (toc, screen) = read_runtime_addon_toc(&loader_env.toc_cache(), state, addon_name, origin)?;
    let mut checked = HashSet::from([addon_name.to_string()]);
    check_required_dependencies(state, loader_env, &toc, screen, origin, &mut checked)?;
    let mut loading_guard = crate::loader::begin_addon_load(loader_env, addon_name, &toc)?;
    load_runtime_addon_dependencies(state, loader_env, addon_name, &toc, screen, origin)?;
    let mut result =
        load_runtime_addon_files_and_mark(state, loader_env, addon_name, &toc, origin)?;
    loading_guard.commit_loaded();
    fire_addon_loaded(state, loader_env, addon_name);
    finalize_runtime_addon_load(
        loader_env,
        addon_name,
        origin,
        loading_guard.addon_index(),
        &mut result,
    );
    load_with_followers(state, loader_env, addon_name);
    Ok(())
}

pub(super) fn load_with_followers(state: &mut LuaState, loader_env: &LoaderEnv<'_>, target: &str) {
    let followers = {
        let mut sim = loader_env.state().borrow_mut();
        if sim.load_with_followers.is_none() {
            let declarations = sim
                .registered_load_with
                .iter()
                .map(|registration| {
                    (
                        registration.addon_name.clone(),
                        registration.targets.clone(),
                    )
                })
                .collect();
            sim.load_with_followers = Some(index_load_with_declarations(declarations));
        }
        sim.load_with_followers
            .as_ref()
            .and_then(|map| map.get(target))
            .cloned()
            .unwrap_or_default()
    };

    for follower in followers {
        if !crate::loader::resolves_load_with_children()
            && !super::addon_is_enabled(state, &follower)
        {
            continue;
        }
        submit_load_with_follower(state, &follower);
    }
}

fn submit_load_with_follower(state: &mut LuaState, addon_name: &str) {
    let (top, base, ci) = (state.top, state.base, state.ci);
    let result = if crate::loader::resolves_load_with_children() {
        super::request_addon_load(state, addon_name, true)
    } else {
        load_runtime_addon(state, addon_name).map_err(|error| error.to_string())
    };
    state.top = top;
    state.base = base;
    state.ci = ci;
    if let Err(error) = result {
        tracing::warn!("LoadWith follower {addon_name} failed: {error}");
    }
}

fn read_runtime_addon_toc(
    tocs: &crate::toc::TocCache,
    state: &LuaState,
    addon_name: &str,
    origin: crate::loader::LoadAddonTraceOrigin,
) -> Result<(Rc<TocFile>, ScreenKind), LoadError> {
    let toc_path = super::find_runtime_addon_toc_ignoring_screen(state, addon_name)
        .ok_or_else(|| missing_runtime_addon_error(addon_name))?;
    crate::loader::trace_load_addon(origin, format!("toc {}", toc_path.display()));
    let toc = tocs.get(&toc_path).map_err(LoadError::Toc)?;
    let screen = borrow_state(state)
        .map(|sim| sim.screen_kind)
        .unwrap_or(ScreenKind::Game);
    if !toc.allows_screen(screen) {
        return Err(LoadError::WrongActiveInterface);
    }
    Ok((toc, screen))
}

/// A load tests its required dependencies before it loads anything, also its optional
/// dependencies. An addon that is loaded or in progress is satisfied. VERIFIED (475) on
/// Retail, Forever and Mists. INFERRED: the test includes their own required dependencies.
fn check_required_dependencies(
    state: &LuaState,
    loader_env: &LoaderEnv<'_>,
    toc: &TocFile,
    screen: ScreenKind,
    origin: crate::loader::LoadAddonTraceOrigin,
    checked: &mut HashSet<String>,
) -> Result<(), LoadError> {
    for dependency in toc.dependencies_for_screen(screen) {
        if super::addon_is_disabled(state, &dependency) {
            return Err(disabled_dep_error(&dependency));
        }
        if is_addon_loaded_by_name(state, &dependency)
            || is_addon_loading_by_name(state, &dependency)
            || !checked.insert(dependency.clone())
        {
            continue;
        }
        let tocs = loader_env.toc_cache();
        let dependency_toc = match read_runtime_addon_toc(&tocs, state, &dependency, origin) {
            Ok((dependency_toc, _)) => dependency_toc,
            Err(LoadError::WrongActiveInterface) => {
                return Err(LoadError::DepWrongActiveInterface(dependency));
            }
            Err(LoadError::Missing) => return Err(LoadError::DepMissing(dependency)),
            Err(error) => return Err(error),
        };
        check_required_dependencies(state, loader_env, &dependency_toc, screen, origin, checked)?;
    }
    Ok(())
}

fn load_runtime_addon_dependencies(
    state: &mut LuaState,
    loader_env: &LoaderEnv<'_>,
    addon_name: &str,
    toc: &TocFile,
    screen: ScreenKind,
    origin: crate::loader::LoadAddonTraceOrigin,
) -> Result<(), LoadError> {
    for dependency in runtime_foundation_dependencies(state, addon_name) {
        crate::loader::trace_load_addon(origin, format!("{addon_name} -> foundation {dependency}"));
        load_runtime_addon_recursive(state, loader_env, dependency)?;
    }
    for dependency in toc.optional_deps_for_screen(screen) {
        crate::loader::trace_load_addon(origin, format!("{addon_name} -> optional {dependency}"));
        if !super::addon_is_disabled(state, &dependency) {
            // Native R13 ignores failures from optional dependency loads.
            let _ = load_runtime_addon_recursive(state, loader_env, &dependency);
        }
    }
    for dependency in toc.dependencies_for_screen(screen) {
        crate::loader::trace_load_addon(origin, format!("{addon_name} -> dep {dependency}"));
        load_runtime_addon_recursive(state, loader_env, &dependency)?;
    }
    Ok(())
}

fn load_runtime_addon_files_and_mark(
    state: &mut LuaState,
    loader_env: &LoaderEnv<'_>,
    addon_name: &str,
    toc: &TocFile,
    origin: crate::loader::LoadAddonTraceOrigin,
) -> Result<crate::loader::LoadResult, LoadError> {
    crate::loader::trace_load_addon(origin, format!("files {addon_name}"));
    let result = load_runtime_addon_files(state, loader_env, addon_name, toc)?;
    loader_env
        .state()
        .borrow_mut()
        .mark_addon_initialized(addon_name);
    Ok(result)
}

fn finalize_runtime_addon_load(
    loader_env: &LoaderEnv<'_>,
    addon_name: &str,
    origin: crate::loader::LoadAddonTraceOrigin,
    addon_index: u16,
    result: &mut crate::loader::LoadResult,
) {
    crate::loader::append_pending_nested_addon_diagnostics(loader_env, addon_index, result);
    crate::loader::trace_load_result_diagnostics(origin, addon_name, result);
    retain_runtime_load_warning(loader_env, addon_name, result);
    route_finalized_runtime_addon_diagnostics(loader_env, result.diagnostics());
    loader_env.state().borrow_mut().invalidate_strata_buckets();
    crate::loader::trace_load_addon(origin, format!("event {addon_name}"));
    crate::loader::trace_load_addon(origin, format!("loaded {addon_name}"));
}

fn retain_runtime_load_warning(
    loader_env: &LoaderEnv<'_>,
    addon_name: &str,
    result: &crate::loader::LoadResult,
) {
    if let Some(warning) = result.warnings.first() {
        loader_env
            .state()
            .borrow_mut()
            .mark_addon_initialization_failed(
                addon_name,
                format!("runtime addon {addon_name} failed: {warning}"),
            );
    }
}

fn route_finalized_runtime_addon_diagnostics(
    loader_env: &LoaderEnv<'_>,
    diagnostics: crate::loader::LoadDiagnostics,
) {
    if diagnostics.is_empty() {
        return;
    }

    let mut state = loader_env.state().borrow_mut();
    if let Some(parent_addon_index) = state.loading_addon_stack.iter().rev().nth(1).copied() {
        state
            .pending_nested_addon_diagnostics
            .entry(parent_addon_index)
            .or_default()
            .extend(diagnostics);
    } else {
        state.runtime_addon_diagnostics.extend(diagnostics);
    }
}

fn load_runtime_addon_files(
    state: &mut LuaState,
    loader_env: &LoaderEnv<'_>,
    _addon_name: &str,
    toc: &crate::toc::TocFile,
) -> Result<crate::loader::LoadResult, LoadError> {
    if !toc.loads_as_blizzard_code() {
        return crate::loader::load_addon_on_demand(loader_env, toc);
    }

    let saved_taints = crate::lua_api::taint::clear_active_stack_taint(state);
    let result = crate::loader::load_addon_on_demand(loader_env, toc);
    crate::lua_api::taint::restore_active_stack_taint(state, saved_taints);
    result
}

fn runtime_foundation_dependencies(state: &LuaState, addon_name: &str) -> Vec<&'static str> {
    if !addon_name.starts_with("Blizzard_") {
        return Vec::new();
    }

    let screen_kind = borrow_state(state)
        .ok()
        .map(|sim| sim.screen_kind)
        .unwrap_or(crate::screen::ScreenKind::Game);
    let foundations = match screen_kind {
        crate::screen::ScreenKind::Game => super::GAME_RUNTIME_FOUNDATIONS,
        crate::screen::ScreenKind::Login
        | crate::screen::ScreenKind::CharacterSelect
        | crate::screen::ScreenKind::CharacterCreate => super::GLUE_RUNTIME_FOUNDATIONS,
    };
    let end = foundations
        .iter()
        .position(|candidate| *candidate == addon_name)
        .unwrap_or(foundations.len());
    foundations[..end]
        .iter()
        .copied()
        .filter(|dependency| super::find_runtime_addon_toc(state, dependency).is_some())
        .collect()
}

fn fire_addon_loaded(state: &mut LuaState, loader_env: &LoaderEnv<'_>, addon_name: &str) {
    let saved_top = state.top;
    let addon_name_val = create_string(state, addon_name);
    let arguments = crate::loader::addon_loaded_arguments(
        &loader_env.state().borrow(),
        addon_name,
        addon_name_val,
    );
    if let Err(error) = loader_env.fire_event_with_args("ADDON_LOADED", &arguments) {
        loader_env
            .state()
            .borrow_mut()
            .mark_addon_initialization_failed(
                addon_name,
                format!(
                    "runtime addon {addon_name} initialization callback dispatch failed: {error}"
                ),
            );
    }
    state.top = saved_top;
}

#[cfg(test)]
#[path = "c_addons_runtime_tests.rs"]
mod tests;
