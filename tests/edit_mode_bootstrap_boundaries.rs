#[test]
fn edit_mode_cache_defaults_are_not_runtime_bootstrap_fallbacks() {
    let bootstrap =
        include_str!("../crates/sim-system/src/lua_api/env_init/runtime_surface_bootstrap.lua");
    let shared_bootstrap =
        include_str!("../crates/sim-system/src/lua_api/env_init/shared_bootstrap.lua");

    for needle in [
        "__wow_copy_edit_mode_value",
        "__wow_edit_mode_parse_account_cache",
        "__wow_edit_mode_active_layout_from_character_cache",
        "function C_EditMode.GetAccountSettings",
        "function C_EditMode.GetLayouts",
        "function C_EditMode.__LoadCache",
    ] {
        assert!(
            !bootstrap.contains(needle),
            "{needle} must not be a bootstrap fallback (the Rust model in src/c_api owns EditMode cache state)"
        );
        assert!(
            !shared_bootstrap.contains(needle),
            "{needle} must not be a bootstrap fallback (the Rust model in src/c_api owns EditMode cache state)"
        );
    }
}

#[test]
fn edit_mode_load_cache_is_not_published() {
    let env = wow_ui_sim::lua_api::WowLuaEnv::new().expect("create Lua environment");
    let present: bool = env
        .eval("return rawget(C_EditMode or {}, '__LoadCache') ~= nil")
        .expect("read __LoadCache");
    assert!(!present, "VERIFIED (Q1): no native Lua __LoadCache exists");
}
