use crate::lua_api::execution_budget::ScriptLimits;
use crate::lua_api::globals::security::mark_secure_state;
use crate::lua_api::methods::create_string;
use crate::lua_api::script_helpers::{call_chunk_reporting, call_error_handler_state};
use crate::lua_api::taint::stamp_addon_taint_state;
#[cfg(test)]
use rilua::LuaApiMut;
use rilua::vm::state::LuaState;
use sim_addon_source::ModuleEnvironment;
pub use sim_base::loader::lua_file::compile_with_rilua;

use super::addon::AddonContext;
use super::bytecode_cache;
use super::bytecode_cache::PutResult;
use super::error::LoadError;
use super::{LoadTiming, LuaFileTiming};

pub fn module_environment(ctx: &AddonContext<'_>) -> ModuleEnvironment {
    if ctx.use_secure_env {
        ModuleEnvironment::Secure
    } else {
        ModuleEnvironment::Global
    }
}

pub struct LuaFileTimingSnapshot {
    compile_time: std::time::Duration,
    call_time: std::time::Duration,
    cache_hits: u32,
    cache_misses: u32,
    cache_lookup_misses: u32,
    cache_replay_failures: u32,
}

impl LuaFileTimingSnapshot {
    pub fn from_load_timing(timing: &LoadTiming) -> Self {
        Self {
            compile_time: timing.lua_compile_time,
            call_time: timing.lua_call_time,
            cache_hits: timing.cache_hits,
            cache_misses: timing.cache_misses,
            cache_lookup_misses: timing.cache_lookup_misses,
            cache_replay_failures: timing.cache_replay_failures,
        }
    }

    pub fn diff(self, chunk_name: &str, timing: &LoadTiming) -> LuaFileTiming {
        LuaFileTiming {
            chunk_name: chunk_name.to_string(),
            compile_time: timing.lua_compile_time - self.compile_time,
            call_time: timing.lua_call_time - self.call_time,
            cache_hits: timing.cache_hits - self.cache_hits,
            cache_misses: timing.cache_misses - self.cache_misses,
            cache_lookup_misses: timing.cache_lookup_misses - self.cache_lookup_misses,
            cache_replay_failures: timing.cache_replay_failures - self.cache_replay_failures,
        }
    }
}

pub fn load_cached_or_compile_for_chunk(
    state: &mut LuaState,
    patched_source: &[u8],
    chunk_name: &str,
    timing: &mut LoadTiming,
) -> Result<rilua::Function, LoadError> {
    if chunk_name.starts_with("@Interface/") {
        return load_cached_or_compile(state, patched_source, chunk_name, timing);
    }

    let saved_slots = state.global_slots.take();
    let result = load_cached_or_compile(state, patched_source, chunk_name, timing);
    state.global_slots = saved_slots;
    result
}

pub fn execute_compiled_lua_file(
    state: &mut LuaState,
    func: rilua::Function,
    ctx: &AddonContext,
    chunk_name: &str,
) -> Result<rilua::Val, LoadError> {
    prepare_addon_function(state, &func, ctx)?;
    if ctx.taint {
        ScriptLimits::of_file(state, ctx.name, chunk_name)
            .map_err(|error| report_lua_load_error(state, error))
            .and_then(|limits| exec_addon_func(state, &func, ctx, Some(&limits)))
    } else {
        crate::loader::stack_taint::with_secure_stack(state, |state| {
            exec_addon_func(state, &func, ctx, None)
        })
    }
}

pub fn prepare_addon_function(
    state: &mut LuaState,
    func: &rilua::Function,
    ctx: &AddonContext,
) -> Result<(), LoadError> {
    if ctx.taint {
        stamp_addon_taint_state(state, func, ctx.name)
            .map_err(|e| report_lua_load_error(state, e))?;
    }
    if ctx.use_secure_env {
        mark_secure_state(state, func).map_err(|e| report_lua_load_error(state, e))?;
    }
    crate::lua_api::loader_env::apply_loading_scoped_fenv_state(state, func)
        .map_err(|e| report_lua_load_error(state, e))
}

/// Run a file with the addon arguments. Its error is reported here.
pub fn exec_addon_func(
    state: &mut LuaState,
    func: &rilua::Function,
    ctx: &AddonContext,
    limits: Option<&ScriptLimits<'_>>,
) -> Result<rilua::Val, LoadError> {
    let name = create_string(state, ctx.name);
    call_chunk_reporting(state, func, &[name, ctx.table], limits)
        .map(|results| results.into_iter().next().unwrap_or(rilua::Val::Nil))
        .map_err(LoadError::Lua)
}

/// Try loading from bytecode cache; compile and cache on miss.
///
/// NOTE on secureenv: this function returns a fresh `rilua::Function` handle
/// whether the compiled body came from the cache or from source. The caller
/// (`load_lua_file_named`) applies `mark_secure_state` to that handle *after* this
/// function returns, so cache-replayed chunks and fresh compilations are
/// indistinguishable from secureenv's point of view — both get their fenv
/// swapped before the chunk ever runs. That ordering must be preserved if
/// anyone wires actual cache `get`/`put` calls here.
fn load_cached_or_compile(
    lua: &mut LuaState,
    bytes: &[u8],
    chunk_name: &str,
    timing: &mut LoadTiming,
) -> Result<rilua::Function, LoadError> {
    let hash = bytecode_cache::content_hash(bytes, chunk_name);

    if !bytecode_cache::is_disabled() {
        match bytecode_cache::with_cached_bytecode(hash, |bytecode| {
            compile_with_rilua(lua, bytecode, chunk_name)
        }) {
            Some(result) => match result {
                Ok(func) => {
                    timing.cache_hits += 1;
                    return Ok(func);
                }
                Err(_) => {
                    timing.cache_replay_failures += 1;
                }
            },
            None => {
                timing.cache_lookup_misses += 1;
            }
        }
    }

    timing.cache_misses += 1;
    let func = compile_from_source(lua, bytes, chunk_name)?;
    if !bytecode_cache::is_disabled() {
        let bytecode = crate::loader::bytecode::dump_function(lua, &func)?;
        match bytecode_cache::put(hash, &bytecode) {
            PutResult::Stored => timing.cache_store_successes += 1,
            PutResult::Unchanged | PutResult::Skipped => {}
            PutResult::Failed => timing.cache_store_failures += 1,
        }
    }
    Ok(func)
}

fn report_lua_load_error(state: &mut LuaState, err: impl ToString) -> LoadError {
    let msg = err.to_string();
    call_error_handler_state(state, &msg);
    LoadError::Lua(msg)
}

/// Compile Lua source code into a function.
pub fn compile_from_source(
    lua: &mut LuaState,
    bytes: &[u8],
    chunk_name: &str,
) -> Result<rilua::Function, LoadError> {
    compile_with_rilua(lua, bytes, chunk_name).map_err(|e| {
        let message = match e {
            LoadError::Lua(message) => message,
            other => other.to_string(),
        };
        let error = report_lua_load_error(lua, &message);
        if let LoadError::Lua(message) = &error {
            crate::lua_api::warnings::queue_operation_warning_state(lua, message.clone());
        }
        error
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn unique_cache_chunk_name(prefix: &str) -> String {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("system time before unix epoch")
            .as_nanos();
        format!("@{prefix}_{}_{}", std::process::id(), nanos)
    }

    #[test]
    fn rilua_compilation_matches_source_semantics() {
        let mut lua = rilua::Lua::new().unwrap();
        let func = compile_with_rilua(&mut lua, b"return 40 + 2", "@test")
            .expect("rilua should compile simple expression");
        let results = lua.call_function(&func, &[]).unwrap();
        assert_eq!(results, vec![rilua::Val::Num(42.0)]);
    }

    #[test]
    fn rilua_compilation_strips_bom() {
        let mut lua = rilua::Lua::new().unwrap();
        let source = b"\xEF\xBB\xBFreturn 1";
        let func = compile_with_rilua(&mut lua, source, "@bom_test")
            .expect("rilua should handle BOM-prefixed source");
        let results = lua.call_function(&func, &[]).unwrap();
        assert_eq!(results, vec![rilua::Val::Num(1.0)]);
    }

    #[test]
    fn bytecode_replayed_function_accepts_setfenv() {
        use rilua::LuaApiMut;

        let mut lua = rilua::Lua::new().unwrap();
        let func_from_source =
            compile_with_rilua(&mut lua, b"return MARK_SECURE_PROBE", "@cache_test")
                .expect("source compile should succeed");

        let proto = {
            let state = lua.state_mut();
            let closure = state
                .gc
                .closures
                .get(func_from_source.gc_ref())
                .expect("closure exists");
            match closure {
                rilua::vm::closure::Closure::Lua(cl) => cl.proto.clone(),
                rilua::vm::closure::Closure::Rust(_) => panic!("expected Lua closure"),
            }
        };

        let bytecode = {
            let state = lua.state_mut();
            rilua::vm::dump::dump(&proto, Some(&state.gc.string_arena), false)
        };

        let func_from_bytecode = compile_with_rilua(&mut lua, &bytecode, "@cache_test")
            .expect("bytecode replay should succeed");

        let env_table = LuaApiMut::create_table(&mut lua);
        {
            let state = lua.state_mut();
            let sentinel = rilua::Val::Str(state.gc.intern_string_static(b"from-secureenv"));
            let key = rilua::Val::Str(state.gc.intern_string_static(b"MARK_SECURE_PROBE"));
            env_table.raw_set(state, key, sentinel).unwrap();
        }

        rilua::api::state_set_fenv(lua.state_mut(), &func_from_bytecode, &env_table)
            .expect("state_set_fenv should accept bytecode-replayed closure");

        let results = lua.call_function(&func_from_bytecode, &[]).unwrap();
        let resolved = results.into_iter().next().expect("chunk returns a value");
        let rilua::Val::Str(s) = resolved else {
            panic!("expected string, got {resolved:?}");
        };
        assert_eq!(
            lua.val_as_bytes(rilua::Val::Str(s)).unwrap(),
            b"from-secureenv"
        );
    }

    #[test]
    fn load_cached_or_compile_hits_bytecode_cache_on_second_load() {
        let chunk_name = unique_cache_chunk_name("lua_file_cache");
        let source = format!("return {:?}", chunk_name);

        let mut first_lua = rilua::Lua::new().unwrap();
        let mut first_timing = LoadTiming::default();
        let first_func = {
            let state = first_lua.state_mut();
            load_cached_or_compile(state, source.as_bytes(), &chunk_name, &mut first_timing)
        }
        .expect("first compile should succeed");
        let first_results = first_lua.call_function(&first_func, &[]).unwrap();
        let first_value = first_results
            .into_iter()
            .next()
            .expect("first call returns value");
        assert_eq!(first_timing.cache_hits, 0);
        assert_eq!(first_timing.cache_misses, 1);
        assert_eq!(
            first_lua.val_as_bytes(first_value).unwrap(),
            chunk_name.as_bytes()
        );

        let mut second_lua = rilua::Lua::new().unwrap();
        let mut second_timing = LoadTiming::default();
        let second_func = {
            let state = second_lua.state_mut();
            load_cached_or_compile(state, source.as_bytes(), &chunk_name, &mut second_timing)
        }
        .expect("second compile should succeed");
        let second_results = second_lua.call_function(&second_func, &[]).unwrap();
        let second_value = second_results
            .into_iter()
            .next()
            .expect("second call returns value");
        assert_eq!(
            second_timing.cache_hits, 1,
            "second load should reuse cached bytecode"
        );
        assert_eq!(second_timing.cache_misses, 0);
        assert_eq!(
            second_lua.val_as_bytes(second_value).unwrap(),
            chunk_name.as_bytes()
        );
    }

    #[test]
    fn load_cached_or_compile_counts_bytecode_cache_lookup_misses() {
        let chunk_name = unique_cache_chunk_name("lua_file_cache_lookup_miss");
        let source = format!("return {:?}", chunk_name);

        let mut lua = rilua::Lua::new().unwrap();
        let mut timing = LoadTiming::default();
        {
            let state = lua.state_mut();
            load_cached_or_compile(state, source.as_bytes(), &chunk_name, &mut timing)
        }
        .expect("source compile should succeed");

        assert_eq!(timing.cache_hits, 0);
        assert_eq!(timing.cache_misses, 1);
        assert_eq!(timing.cache_lookup_misses, 1);
        assert_eq!(timing.cache_replay_failures, 0);
        assert_eq!(timing.cache_store_successes, 1);
        assert_eq!(timing.cache_store_failures, 0);
    }

    #[test]
    fn load_cached_or_compile_counts_bytecode_replay_failures() {
        let chunk_name = unique_cache_chunk_name("lua_file_cache_replay_failure");
        let source = format!("return {:?}", chunk_name);
        let hash = bytecode_cache::content_hash(source.as_bytes(), &chunk_name);
        bytecode_cache::put(hash, b"not valid lua bytecode");

        let mut lua = rilua::Lua::new().unwrap();
        let mut timing = LoadTiming::default();
        {
            let state = lua.state_mut();
            load_cached_or_compile(state, source.as_bytes(), &chunk_name, &mut timing)
        }
        .expect("source compile should recover after cache replay failure");

        assert_eq!(timing.cache_hits, 0);
        assert_eq!(timing.cache_misses, 1);
        assert_eq!(timing.cache_lookup_misses, 0);
        assert_eq!(timing.cache_replay_failures, 1);
        assert_eq!(timing.cache_store_successes, 1);
        assert_eq!(timing.cache_store_failures, 0);
    }
}
