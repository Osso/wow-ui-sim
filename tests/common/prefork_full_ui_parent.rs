use wow_ui_sim::lua_api::WowLuaEnv;

/// Prefork parent preload: bypass the bytecode cache, load, then seal it.
/// Call once per process; in-process tests use [`super::prefork_full_ui_preload::load_full_game_ui`].
pub(crate) fn preload_full_game_ui() -> Result<WowLuaEnv, String> {
    wow_ui_sim::loader::enter_bytecode_cache_parent_bypass_mode();
    let env = super::prefork_full_ui_preload::load_full_game_ui()?;
    wow_ui_sim::loader::release_prefork_parent_bytecode_cache_memory()
        .map_err(|error| format!("release prefork parent bytecode cache memory: {error}"))?;
    Ok(env)
}
