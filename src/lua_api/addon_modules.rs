//! Already-loaded addon modules shared by PTR and Forever: Lua values, GC roots
//! and the native `import` function. `sim_addon_source` holds the metadata.

use std::path::Path;

use crate::lua_api::WowLuaAppData;
use crate::lua_api::globals::security::secure_env_table;
use crate::lua_api::methods::{create_table, registry_get, registry_set, table_get, table_set};
use crate::lua_bridge::{stack_val, table_set_rust_fn};
use rilua::vm::state::LuaState;
use rilua::{Function, LuaApiMut, LuaResult, Val, runtime_error};
use sim_addon_source::{
    ImportError, ModuleEnvironment, ModuleIdentity, ModuleRegistry, ModuleToken, import_error,
};

const VALUES: &str = "__wow_addon_module_values";
const PROTOTYPE_ROOTS: &str = "__wow_addon_module_functions";

/// One profile decision for publication and TOC/XML completion tracking.
pub(crate) const fn enabled() -> bool {
    use crate::client_profile::{ACTIVE, ClientProfile};
    matches!(ACTIVE, ClientProfile::Ptr | ClientProfile::WowForever)
}

/// Create the module state and the `import` of `_G`.
pub(crate) fn initialize(state: &mut LuaState) -> LuaResult<()> {
    let app = state
        .app_data_mut::<WowLuaAppData>()
        .ok_or_else(|| runtime_error("missing WowLuaAppData"))?;
    if app.addon_modules.is_none() {
        app.addon_modules = Some(ModuleRegistry::default());
        for key in [VALUES, PROTOTYPE_ROOTS] {
            let table = create_table(state);
            registry_set(state, key, table);
        }
    }
    // A Lua forwarder could replace the caller frame at a tail call.
    state.register_function("import", import_global_module)
}

/// Give the secure environment its own `import`, after the copy of `_G`.
pub(crate) fn install_secure_import(state: &mut LuaState) -> LuaResult<()> {
    let secure = secure_env_table(state)?;
    table_set_rust_fn(state, secure, "import", import_secure_module)
}

/// Register file provenance before execution and hide its previous completed value.
/// `None`: the file runs, but it is no module.
pub(crate) fn begin_file(
    state: &mut LuaState,
    environment: ModuleEnvironment,
    function: &Function,
    addon: &str,
    relative_path: &Path,
    direct_deps: &[String],
) -> LuaResult<Option<ModuleToken>> {
    let Some(identity) = ModuleIdentity::from_file(addon, relative_path) else {
        return Ok(None);
    };
    let proto = state
        .gc
        .closures
        .get(function.gc_ref())
        .and_then(|closure| closure.as_lua())
        .map(|closure| closure.proto.clone())
        .ok_or_else(|| runtime_error("addon module must be a Lua function"))?;
    let token = module_registry_mut(state)?.begin(environment, identity, &proto, direct_deps);

    // Root the top closure, not merely its Rust prototype pointer: GC must trace
    // constants in it and its nested prototypes, including after failed loads.
    let roots = registry_get(state, PROTOTYPE_ROOTS);
    let root_key = token.generation().to_string();
    table_set(state, roots, &root_key, Val::Function(function.gc_ref()));
    let values = registry_get(state, VALUES);
    table_set(state, values, token.key(), Val::Nil);
    Ok(Some(token))
}

/// Publish one original return value; nil membership is held separately.
pub(crate) fn finish_file(
    state: &mut LuaState,
    token: ModuleToken,
    first_return: Val,
) -> LuaResult<()> {
    if !module_registry_mut(state)?.finish(&token) {
        return Ok(());
    }
    // The loader has already popped the return tuple. Root its original value
    // before registry-key interning or any other Lua allocation.
    let saved_top = state.top;
    state.push(first_return);
    let values = registry_get(state, VALUES);
    table_set(state, values, token.key(), first_return);
    state.top = saved_top;
    Ok(())
}

/// Failed files stay unavailable. Escaped closures keep their file provenance.
pub(crate) fn abort_file(state: &mut LuaState, token: ModuleToken) -> LuaResult<()> {
    module_registry_mut(state)?.abort(&token);
    Ok(())
}

fn module_registry(state: &LuaState) -> LuaResult<&ModuleRegistry> {
    state
        .app_data::<WowLuaAppData>()
        .and_then(|app| app.addon_modules.as_ref())
        .ok_or_else(|| runtime_error("addon module registry not initialized"))
}

fn module_registry_mut(state: &mut LuaState) -> LuaResult<&mut ModuleRegistry> {
    state
        .app_data_mut::<WowLuaAppData>()
        .and_then(|app| app.addon_modules.as_mut())
        .ok_or_else(|| runtime_error("addon module registry not initialized"))
}

/// The client reads the name up to the first NUL and at most this many bytes (answer 37).
const MAX_REQUEST_BYTES: usize = 0x30b;

fn native_request(name: &[u8]) -> &[u8] {
    let end = name.iter().position(|byte| *byte == 0);
    &name[..end.unwrap_or(name.len()).min(MAX_REQUEST_BYTES)]
}

fn import_global_module(state: &mut LuaState) -> LuaResult<u32> {
    import_module(state, ModuleEnvironment::Global)
}

fn import_secure_module(state: &mut LuaState) -> LuaResult<u32> {
    import_module(state, ModuleEnvironment::Secure)
}

fn import_module(state: &mut LuaState, environment: ModuleEnvironment) -> LuaResult<u32> {
    let Val::Str(name) = stack_val(state, 1) else {
        return Err(import_error(state, ImportError::Usage));
    };
    let name = state.gc.string_arena.get(name);
    let request = name
        .and_then(|name| std::str::from_utf8(native_request(name.data())).ok())
        .ok_or_else(|| import_error(state, ImportError::NoModule))?;
    let key = module_registry(state)?.completed_key(state, environment, request)?;
    let values = registry_get(state, VALUES);
    let value = table_get(state, values, &key);
    state.push(value);
    Ok(1)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lua_api::WowLuaAppData;
    use crate::lua_api::state::SimState;
    use std::cell::RefCell;
    use std::rc::Rc;

    fn environment() -> rilua::Lua {
        let mut lua = rilua::Lua::new().unwrap();
        lua.state_mut()
            .set_app_data(WowLuaAppData::new(Rc::new(RefCell::new(
                SimState::default(),
            ))));
        initialize(lua.state_mut()).unwrap();
        lua
    }

    fn load_file(
        lua: &mut rilua::Lua,
        addon: &str,
        path: &str,
        dependencies: &[&str],
        code: &str,
    ) -> LuaResult<()> {
        let chunk = format!("@Interface/AddOns/{addon}/{path}");
        let function = lua.load_bytes(code.as_bytes(), &chunk)?;
        let deps = dependencies
            .iter()
            .map(|name| (*name).to_owned())
            .collect::<Vec<_>>();
        let global = ModuleEnvironment::Global;
        let path = Path::new(path);
        let token = begin_file(lua.state_mut(), global, &function, addon, path, &deps)?;
        let token = token.expect("the file is in its addon");
        match lua.call_function(&function, &[]) {
            Ok(values) => finish_file(
                lua.state_mut(),
                token,
                values.first().copied().unwrap_or(Val::Nil),
            ),
            Err(error) => {
                abort_file(lua.state_mut(), token)?;
                Err(error)
            }
        }
    }

    fn run(lua: &mut rilua::Lua, code: &str) {
        let function = lua.load_bytes(code.as_bytes(), "=dynamic-test").unwrap();
        lua.call_function(&function, &[]).unwrap();
    }

    #[test]
    fn dynamic_import_errors_use_lua_chunk_ids() {
        let mut lua = environment();
        run(
            &mut lua,
            r#"
            local code = "return import('.missing')"
            local message = "Invalid import: Can't perform a relative import from a non-module"
            local function check(chunk, location)
                local ok, err = pcall(chunk)
                assert(not ok and err == location .. ':1: ' .. message, tostring(err))
            end
            check(assert(loadstring(code)), '[string "' .. code .. '"]')
            check(assert(loadstring(code, 'Interface/AddOns/A/main.lua')),
                  '[string "Interface/AddOns/A/main.lua"]')
            check(assert(loadstring(code, '=named chunk')), 'named chunk')
            local tail = string.rep('x', 52) .. '.lua'
            check(assert(loadstring(code, '@Interface/AddOns/A/' .. tail)), '...' .. tail)
        "#,
        );
    }

    #[test]
    fn completed_values_preserve_table_function_false_nil_and_identity_after_gc() {
        let mut lua = environment();
        for (name, code) in [
            ("Table", "return { answer = 42 }"),
            (
                "Function",
                "local value = { answer = 71 }; return function() return value end",
            ),
            ("False", "return false"),
            ("Nil", "return"),
            ("Number", "return 17"),
            ("String", "return 'module text'"),
        ] {
            load_file(&mut lua, "Library", &format!("{name}.lua"), &[], code).unwrap();
        }
        lua.gc_collect().unwrap();
        lua.gc_collect().unwrap();
        run(
            &mut lua,
            r#"
            assert(import('Library.Table').answer == 42)
            assert(rawequal(import('Library.Table'), import('Library.Table')))
            assert(import('Library.Function')().answer == 71)
            assert(rawequal(import('Library.Function'), import('Library.Function')))
            assert(import('Library.False') == false)
            assert(select('#', import('Library.Nil')) == 1)
            assert(import('Library.Nil') == nil)
            assert(import('Library.Number') == 17)
            assert(import('Library.String') == 'module text')
        "#,
        );
    }

    #[test]
    fn unfinished_self_and_forward_modules_are_missing_until_completion() {
        let mut lua = environment();
        load_file(
            &mut lua,
            "Addon",
            "Core/First.lua",
            &[],
            r#"
            for _, name in ipairs({'Addon.Core.First', 'Addon.Core.Later'}) do
                local ok, err = pcall(import, name)
                assert(not ok)
                assert(string.find(err, 'Invalid import: No module with that name exists', 1, true))
            end
            return 41
        "#,
        )
        .unwrap();
        load_file(
            &mut lua,
            "Addon",
            "Core/Later.lua",
            &[],
            "return import('.First') + 1",
        )
        .unwrap();
        run(&mut lua, "assert(import('Addon.Core.Later') == 42)");
    }

    #[test]
    fn delayed_nested_closures_keep_their_origin_after_gc() {
        let mut lua = environment();
        load_file(
            &mut lua,
            "Addon",
            "Data/Value.lua",
            &[],
            "return { value = 23 }",
        )
        .unwrap();
        load_file(
            &mut lua,
            "Addon",
            "Core/Entry.lua",
            &[],
            r#"
            return function()
                return function() return import('..Data.Value') end
            end
        "#,
        )
        .unwrap();
        lua.gc_collect().unwrap();
        run(
            &mut lua,
            "assert(import('Addon.Core.Entry')()().value == 23)",
        );
    }

    #[test]
    fn required_and_optional_direct_dependencies_are_case_insensitive() {
        let mut lua = environment();
        load_file(
            &mut lua,
            "ExampleLibrary",
            "Formatting/Text.lua",
            &[],
            "return 123",
        )
        .unwrap();
        for (addon, dependency) in [
            ("Required", "examplelibrary"),
            ("Optional", "EXAMPLELIBRARY"),
        ] {
            load_file(
                &mut lua,
                addon,
                "Main.lua",
                &[dependency],
                "return import('ExampleLibrary.Formatting.Text')",
            )
            .unwrap();
        }
        run(
            &mut lua,
            "assert(import('Required.Main') == 123); assert(import('Optional.Main') == 123)",
        );
    }

    #[test]
    fn transitive_dependencies_do_not_authorize_delayed_file_callers() {
        let mut lua = environment();
        load_file(&mut lua, "Library", "Value.lua", &[], "return 7").unwrap();
        load_file(
            &mut lua,
            "Middle",
            "Main.lua",
            &["Library"],
            "return import('Library.Value')",
        )
        .unwrap();
        load_file(
            &mut lua,
            "Consumer",
            "Main.lua",
            &["Middle"],
            "return function() return import('Library.Value') end",
        )
        .unwrap();
        run(
            &mut lua,
            r#"
            local ok, err = pcall(import('Consumer.Main'))
            assert(not ok)
            assert(string.find(err, 'Invalid import: Modules from other addons may only be imported if the calling addon has a direct dependency on the addon being imported', 1, true))
        "#,
        );
    }

    #[test]
    fn dynamic_chunks_with_spoofed_file_source_are_dependency_exempt() {
        let mut lua = environment();
        load_file(&mut lua, "Library", "Value.lua", &[], "return 91").unwrap();
        load_file(&mut lua, "Consumer", "Main.lua", &[], r#"
            return function()
                local f = assert(loadstring("return import('Library.Value')", '@Interface/AddOns/Consumer/Main.lua'))
                return f()
            end
        "#).unwrap();
        run(&mut lua, "assert(import('Consumer.Main')() == 91)");
    }

    #[test]
    fn relative_imports_cannot_escape_addon_even_with_direct_dependency() {
        let mut lua = environment();
        load_file(&mut lua, "Library", "Value.lua", &[], "return 8").unwrap();
        load_file(&mut lua, "Consumer", "Core/Main.lua", &["Library"], r#"
            local ok, err = pcall(function() return import('...Library.Value') end)
            assert(not ok)
            assert(string.find(err, 'Invalid import: Relative imports may only be used within the same addon', 1, true))
            return true
        "#).unwrap();
    }

    #[test]
    fn aborted_files_are_missing_and_later_completion_can_replace_them() {
        let mut lua = environment();
        assert!(load_file(&mut lua, "Addon", "Main.lua", &[], "error('broken module')").is_err());
        run(&mut lua, "assert(not pcall(import, 'Addon.Main'))");
        load_file(&mut lua, "Addon", "Main.lua", &[], "return 52").unwrap();
        run(&mut lua, "assert(import('Addon.Main') == 52)");
        assert!(load_file(&mut lua, "Addon", "Main.lua", &[], "error('broken reload')").is_err());
        run(&mut lua, "assert(not pcall(import, 'Addon.Main'))");
    }

    #[test]
    fn module_and_addon_lookup_are_case_insensitive() {
        let mut lua = environment();
        load_file(&mut lua, "Addon", "Core/Value.lua", &[], "return 73").unwrap();
        run(
            &mut lua,
            "assert(import('aDdOn.Core.Value') == 73); assert(import('Addon.core.Value') == 73)",
        );
    }

    #[test]
    fn ephemeral_completion_values_survive_collection_and_restore_stack_top() {
        let mut lua = environment();
        lua.gc_set_pause(0);
        lua.gc_set_step_multiplier(1000);
        for index in 0..8 {
            let name = format!("Ephemeral{index}.lua");
            let function = lua
                .load_bytes(
                    b"local value = { text = 'rooted return' }; return function() return value end",
                    &format!("@Interface/AddOns/Addon/{name}"),
                )
                .unwrap();
            let global = ModuleEnvironment::Global;
            let path = Path::new(&name);
            let token = begin_file(lua.state_mut(), global, &function, "Addon", path, &[]);
            let token = token.unwrap().expect("the file is in its addon");
            let returned = lua.call_function(&function, &[]).unwrap();
            let first = returned[0];
            drop(returned);
            let top = lua.state_mut().top;
            finish_file(lua.state_mut(), token, first).unwrap();
            assert_eq!(lua.state_mut().top, top);
            lua.gc_step(1000).unwrap();
            lua.gc_collect().unwrap();
            run(
                &mut lua,
                &format!("assert(import('Addon.Ephemeral{index}')().text == 'rooted return')"),
            );
        }
    }

    #[test]
    fn failed_file_escaped_closure_retains_direct_dependency_restriction() {
        let mut lua = environment();
        load_file(&mut lua, "Library", "Value.lua", &[], "return 4").unwrap();
        assert!(
            load_file(
                &mut lua,
                "Consumer",
                "Failed.lua",
                &[],
                r#"
            escaped = function() return import('Library.Value') end
            error('load failed after assigning closure')
        "#
            )
            .is_err()
        );
        lua.gc_collect().unwrap();
        run(
            &mut lua,
            r#"
            local ok, err = pcall(escaped)
            assert(not ok)
            assert(string.find(err, 'direct dependency', 1, true))
        "#,
        );
    }

    #[test]
    fn nearest_dynamic_frame_does_not_inherit_outer_relative_origin() {
        let mut lua = environment();
        load_file(&mut lua, "Addon", "Core/Value.lua", &[], "return 4").unwrap();
        load_file(&mut lua, "Addon", "Core/Entry.lua", &[], r#"
            return function()
                local dynamic = assert(loadstring("return import('.Value')"))
                local ok, err = pcall(dynamic)
                assert(not ok)
                assert(string.find(err, "Can't perform a relative import from a non-module", 1, true))
            end
        "#).unwrap();
        run(&mut lua, "import('Addon.Core.Entry')()");
    }

    #[test]
    fn imports_and_reinitialization_do_not_reexecute_completed_files() {
        let mut lua = environment();
        load_file(
            &mut lua,
            "Addon",
            "Once.lua",
            &[],
            "executions = (executions or 0) + 1; return executions",
        )
        .unwrap();
        initialize(lua.state_mut()).unwrap();
        run(
            &mut lua,
            "assert(import('Addon.Once') == 1); assert(import('Addon.Once') == 1); assert(executions == 1)",
        );
    }

    #[test]
    fn a_wrong_type_gives_the_usage_and_an_empty_name_its_own_error() {
        let mut lua = environment();
        run(
            &mut lua,
            r#"
            local function check(expected, ...)
                local ok, err = pcall(function(...) return import(...) end, ...)
                assert(not ok and err:find(expected, 1, true), tostring(err))
            end
            check('Usage: import(moduleName)')
            check('Usage: import(moduleName)', nil)
            check('Usage: import(moduleName)', {})
            check('Usage: import(moduleName)', false)
            check('Invalid import: Module name is empty', '')
        "#,
        );
    }

    #[test]
    fn separate_lua_states_do_not_share_completed_modules() {
        let mut first = environment();
        let mut second = environment();
        load_file(&mut first, "Addon", "Main.lua", &[], "return 17").unwrap();
        run(&mut second, "assert(not pcall(import, 'Addon.Main'))");
        run(&mut first, "assert(import('Addon.Main') == 17)");
    }
}
