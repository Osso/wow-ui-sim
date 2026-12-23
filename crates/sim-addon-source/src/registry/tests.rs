use std::path::Path;
use std::rc::Rc;

use rilua::{Function, Lua, LuaApiMut, Val};

use super::*;

const NO_MODULE: &str = "Invalid import: No module with that name exists";

fn compile(lua: &mut Lua, code: &str, chunk: &str) -> (Function, Rc<Proto>) {
    let function = lua.load_bytes(code.as_bytes(), chunk).unwrap();
    let closures = &lua.state_mut().gc.closures;
    let closure = closures.get(function.gc_ref()).unwrap().as_lua().unwrap();
    let proto = closure.proto.clone();
    (function, proto)
}

fn identity(addon: &str, path: &str) -> ModuleIdentity {
    ModuleIdentity::from_file(addon, Path::new(path)).unwrap()
}

fn lookup(registry: &ModuleRegistry, lua: &mut Lua, request: &str) -> Result<String, String> {
    registry
        .completed_key(lua.state_mut(), request)
        .map_err(|error| error.to_string())
}

#[test]
fn only_the_latest_load_attempt_completes_a_module() {
    let mut lua = Lua::new().unwrap();
    let (_function, proto) = compile(&mut lua, "return 1", "=file");
    let mut registry = ModuleRegistry::default();
    let first = registry.begin(identity("Addon", "Main.lua"), &proto, &[]);
    let second = registry.begin(identity("addon", "main.LUA"), &proto, &[]);
    assert_eq!(first.key(), second.key());
    assert_ne!(first.generation(), second.generation());

    assert!(!registry.finish(&first));
    registry.abort(&first);
    assert_eq!(
        lookup(&registry, &mut lua, "Addon.Main"),
        Err(NO_MODULE.into())
    );
    assert!(registry.finish(&second));
    assert_eq!(
        lookup(&registry, &mut lua, "ADDON.Main").as_deref(),
        Ok(second.key())
    );
    assert!(!registry.finish(&second));
}

#[test]
fn a_new_attempt_hides_the_completed_module_and_abort_keeps_it_hidden() {
    let mut lua = Lua::new().unwrap();
    let (_function, proto) = compile(&mut lua, "return 1", "=file");
    let mut registry = ModuleRegistry::default();
    let loaded = registry.begin(identity("Addon", "Main.lua"), &proto, &[]);
    assert!(registry.finish(&loaded));
    let reload = registry.begin(identity("Addon", "Main.lua"), &proto, &[]);
    assert!(lookup(&registry, &mut lua, "Addon.Main").is_err());
    registry.abort(&reload);
    assert!(lookup(&registry, &mut lua, "Addon.Main").is_err());
    assert!(!registry.finish(&reload));
}

fn import_library(state: &mut LuaState) -> LuaResult<u32> {
    let registry = state.app_data::<ModuleRegistry>().unwrap();
    let found = registry.completed_key(state, "Library.Value").is_ok();
    let error = registry.completed_key(state, "Library.Missing").err();
    let error = error.map(|error| error.to_string()).unwrap_or_default();
    let located = error.starts_with("Interface/AddOns/Consumer/Main.lua:2: ");
    state.push(Val::Bool(found));
    state.push(Val::Bool(located));
    Ok(2)
}

/// Runs `code` as `Consumer/Main.lua` with a completed `Library.Value`.
fn run_consumer(code: &str, dependencies: &[String], registered: bool) -> Vec<Val> {
    let mut lua = Lua::new().unwrap();
    let (_library, library_proto) = compile(&mut lua, "return 1", "=library");
    let chunk = "@Interface/AddOns/Consumer/Main.lua";
    let (consumer, consumer_proto) = compile(&mut lua, code, chunk);
    let mut registry = ModuleRegistry::default();
    let library = registry.begin(identity("Library", "Value.lua"), &library_proto, &[]);
    assert!(registry.finish(&library));
    if registered {
        registry.begin(
            identity("Consumer", "Main.lua"),
            &consumer_proto,
            dependencies,
        );
    }
    lua.state_mut().set_app_data(registry);
    LuaApiMut::register_function(&mut lua, "import_library", import_library).unwrap();
    lua.call_function(&consumer, &[]).unwrap()
}

#[test]
fn a_nested_function_keeps_the_dependencies_of_its_file() {
    let code = "local function nested()\n local found, located = import_library()\n return found, located end\nreturn nested()";
    let library = ["library".to_owned()];
    let allowed = run_consumer(code, &library, true);
    assert!(matches!(allowed[..], [Val::Bool(true), Val::Bool(true)]));
    let denied = run_consumer(code, &[], true);
    assert!(matches!(denied[..], [Val::Bool(false), Val::Bool(true)]));
}

#[test]
fn an_unregistered_chunk_with_a_file_name_needs_no_dependency() {
    let code = "\nlocal found, located = import_library()\nreturn found, located";
    let dynamic = run_consumer(code, &[], false);
    assert!(matches!(dynamic[..], [Val::Bool(true), Val::Bool(true)]));
}

#[test]
fn a_native_caller_has_no_file_origin_and_no_location() {
    let code = "\nlocal _, found, located = pcall(import_library)\nreturn found, located";
    let native = run_consumer(code, &[], true);
    assert!(matches!(native[..], [Val::Bool(true), Val::Bool(false)]));
}
