//! Lua file loading functionality.

use crate::lua_api::LoaderEnv;
use crate::lua_api::addon_modules;
#[cfg(test)]
use rilua::LuaApiMut;
use sim_addon_source::{ModuleEnvironment, ModuleToken};
use sim_loading::loader::lua_file::LuaFileTimingSnapshot;
#[cfg(test)]
use sim_loading::loader::lua_file::compile_from_source;
pub(super) use sim_loading::loader::lua_file::exec_addon_func;
use sim_loading::loader::lua_file::execute_compiled_lua_file;
use sim_loading::loader::lua_file::load_cached_or_compile_for_chunk;
use sim_loading::loader::lua_file::module_environment;
pub(crate) use sim_loading::loader::lua_file::prepare_addon_function;
use std::path::Path;
use std::time::Instant;

use super::LoadTiming;
use super::addon::AddonContext;
use super::error::LoadError;

pub(crate) fn load_lua_file_named(
    env: &LoaderEnv<'_>,
    path: &Path,
    chunk_name: &str,
    ctx: &AddonContext,
    timing: &mut LoadTiming,
) -> Result<(), LoadError> {
    let io_start = Instant::now();
    let bytes = std::fs::read(path).map_err(|e| LoadError::io_with_path(path, e))?;
    timing.io_time += io_start.elapsed();

    let timing_before = LuaFileTimingSnapshot::from_load_timing(timing);
    let func = compile_lua_file(env, &bytes, chunk_name, timing)?;
    let module = if addon_modules::enabled() {
        let environment = module_environment(ctx);
        begin_addon_module(env, environment, &func, path, ctx)?
    } else {
        None
    };
    let execution = execute_lua_file(env, func, ctx, chunk_name, timing);
    if let Some(module) = module {
        complete_addon_module(env, module, &execution)?;
    }
    execution?;
    super::record_lua_file_timing(timing_before.diff(chunk_name, timing));

    Ok(())
}

fn begin_addon_module(
    env: &LoaderEnv<'_>,
    environment: ModuleEnvironment,
    function: &rilua::Function,
    path: &Path,
    ctx: &AddonContext<'_>,
) -> Result<Option<ModuleToken>, LoadError> {
    let relative_path = path.strip_prefix(ctx.addon_root).map_err(|_| {
        LoadError::Lua(format!(
            "addon module path {} is outside {}",
            path.display(),
            ctx.addon_root.display()
        ))
    })?;
    let dependencies = read_addon_module_dependencies(env, ctx.name);
    env.with_state(|state| {
        addon_modules::begin_file(
            state,
            environment,
            function,
            ctx.name,
            relative_path,
            &dependencies,
        )
        .map_err(|error| LoadError::Lua(error.to_string()))
    })
}

fn read_addon_module_dependencies(env: &LoaderEnv<'_>, name: &str) -> Vec<String> {
    let state = env.state().borrow();
    let addon = state
        .addons
        .iter()
        .find(|addon| addon.folder_name.eq_ignore_ascii_case(name));
    let Some(addon) = addon else {
        return Vec::new();
    };
    crate::toc::collect_metadata_lists(
        &addon.metadata,
        &[
            "Dep",
            "RequiredDep",
            "Dependencies",
            "RequiredDeps",
            "OptionalDep",
            "OptionalDeps",
        ],
    )
}

fn complete_addon_module(
    env: &LoaderEnv<'_>,
    token: ModuleToken,
    execution: &Result<rilua::Val, LoadError>,
) -> Result<(), LoadError> {
    env.with_state(|state| {
        let result = match execution {
            Ok(value) => addon_modules::finish_file(state, token, *value),
            Err(_) => addon_modules::abort_file(state, token),
        };
        result.map_err(|error| LoadError::Lua(error.to_string()))
    })
}

fn compile_lua_file(
    env: &LoaderEnv<'_>,
    patched_source: &[u8],
    chunk_name: &str,
    timing: &mut LoadTiming,
) -> Result<rilua::Function, LoadError> {
    let compile_start = Instant::now();
    let func_result = env.with_state(|state| {
        load_cached_or_compile_for_chunk(state, patched_source, chunk_name, timing)
    });
    let compile_elapsed = compile_start.elapsed();
    timing.lua_compile_time += compile_elapsed;
    timing.lua_exec_time += compile_elapsed;

    func_result
}

fn execute_lua_file(
    env: &LoaderEnv<'_>,
    func: rilua::Function,
    ctx: &AddonContext,
    chunk_name: &str,
    timing: &mut LoadTiming,
) -> Result<rilua::Val, LoadError> {
    let call_start = Instant::now();
    let exec_result =
        env.with_state(|state| execute_compiled_lua_file(state, func, ctx, chunk_name));
    let call_elapsed = call_start.elapsed();
    timing.lua_call_time += call_elapsed;
    timing.lua_exec_time += call_elapsed;

    exec_result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn startup_file_watchdog_allows_a_short_owner_invocation() {
        let env = crate::lua_api::WowLuaEnv::new().unwrap();
        env.set_script_watchdog_timeout_for_tests(std::time::Duration::from_secs(60));
        let ctx = AddonContext {
            name: "FileWatchdogProbe",
            table: env.create_addon_table().unwrap(),
            addon_root: Path::new("Interface/AddOns/FileWatchdogProbe"),
            use_secure_env: false,
            taint: true,
        };
        let mut lua = env.rilua_mut();
        let state = lua.state_mut();
        let chunk = "@Interface/AddOns/FileWatchdogProbe/Main.lua";
        let function = compile_from_source(
            state,
            b"local _, addon = ...; addon.value = 42; return addon.value",
            chunk,
        )
        .unwrap();
        assert_eq!(
            execute_compiled_lua_file(state, function, &ctx, chunk).unwrap(),
            rilua::Val::Num(42.0)
        );
    }
}
