use wow_ui_sim::lua_api::WowLuaEnv;

fn env() -> WowLuaEnv {
    WowLuaEnv::new().expect("Failed to create Lua environment")
}

// Wrath has only the global `GetAutoCompleteResults`: `tests/wrath_autocomplete_results.rs`.
#[cfg(not(feature = "client-wrath"))]
#[test]
fn autocomplete_namespace_remains_live_without_retired_native_globals() {
    let env = env();
    env.exec(
        r#"
        assert(rawget(_G, "GetAutoCompleteRealms") == nil)
        assert(rawget(_G, "GetAutoCompleteResults") == nil)
        assert(type(C_AutoComplete.GetAutoCompleteRealms) == "function")
        A_Admin.SetAutoCompleteRealms({ "RealmA", "RealmB" })
        local realms = C_AutoComplete.GetAutoCompleteRealms()
        assert(#realms == 2 and realms[1] == "RealmA" and realms[2] == "RealmB")
    "#,
    )
    .unwrap();
}
