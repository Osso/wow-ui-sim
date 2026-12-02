//! Original documentation addon fixtures: empty registry versus shipped corpus.

use super::blizzard_addon_harness::{load_blizzard_addon_closure_into_env, new_blizzard_addon_env};
use super::panel_fixtures::{
    blizzard_ui_dir, clear_recorded_lua_errors, load_panel_addons, recorded_lua_errors,
};
use wow_ui_sim::lua_api::WowLuaEnv;

pub fn load_api_documentation(env: &WowLuaEnv) {
    load_documentation_root(env, "Blizzard_APIDocumentation");
}

pub fn load_generated_api_documentation() -> WowLuaEnv {
    let env = new_blizzard_addon_env(&blizzard_ui_dir());
    load_panel_addons(&env);
    load_documentation_root(&env, "Blizzard_APIDocumentationGenerated");
    env
}

fn load_documentation_root(env: &WowLuaEnv, root: &str) {
    clear_recorded_lua_errors(env);
    let loaded = load_blizzard_addon_closure_into_env(env, &blizzard_ui_dir(), &[root], &[]);
    assert!(
        loaded.iter().any(|addon| addon == root),
        "{root} missing from loaded closure: {loaded:?}"
    );
    let errors = recorded_lua_errors(env);
    assert!(
        errors.is_empty(),
        "{root} recorded Lua errors:\n  {}",
        errors.join("\n  ")
    );
}
