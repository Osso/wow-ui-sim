use wow_ui_sim::lua_api::{AddonInfo, WowLuaEnv};

fn env_with_loading_addon(addon_name: &str) -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("Failed to create Lua environment");
    let mut state = env.state().borrow_mut();
    state.addons.push(AddonInfo {
        folder_name: addon_name.to_string(),
        title: addon_name.to_string(),
        enabled: true,
        loaded: true,
        ..Default::default()
    });
    let addon_index = state
        .addons
        .iter()
        .position(|addon| addon.folder_name == addon_name)
        .expect("loading addon should exist");
    state.loading_addon_index = Some(addon_index as u16);
    state.nil_symbol_accesses.clear();
    drop(state);
    env
}

#[test]
fn missing_global_lookup_is_logged_with_addon_name() {
    let env = env_with_loading_addon("TestAddon");

    env.exec("local _ = MissingGlobalSymbol")
        .expect("missing global lookup should not error");

    let records = env.state().borrow().nil_symbol_accesses.clone();
    assert_eq!(records.len(), 1, "expected exactly one nil global access");
    assert_eq!(records[0].addon_name.as_deref(), Some("TestAddon"));
    assert_eq!(records[0].container, "_G");
    assert_eq!(records[0].key, "MissingGlobalSymbol");
}

#[test]
fn repeated_missing_global_lookup_is_logged_once() {
    let env = env_with_loading_addon("TestAddon");

    env.exec(
        r#"
        local _ = MissingGlobalSymbol
        local _ = MissingGlobalSymbol
        "#,
    )
    .expect("missing global lookup should not error");

    let records = env.state().borrow().nil_symbol_accesses.clone();
    assert_eq!(records.len(), 1, "expected one nil global access record");
    assert_eq!(records[0].container, "_G");
    assert_eq!(records[0].key, "MissingGlobalSymbol");
}

// Modern Retail-family profiles expose plain C_* tables: a missing member is
// nil with no diagnostic record. Classic profiles keep attributed logging.
#[cfg(not(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
)))]
#[test]
fn missing_c_namespace_lookup_is_logged_with_addon_name() {
    let env = env_with_loading_addon("TestAddon");

    env.exec(
        r#"
        assert(C_Container.MissingMethod == nil)
        assert(C_Container.MissingMethod == nil)
        assert(rawget(C_Container, "MissingMethod") == nil)
        "#,
    )
    .expect("missing namespace lookup should not error");

    let records = env.state().borrow().nil_symbol_accesses.clone();
    assert_eq!(
        records.len(),
        1,
        "expected exactly one nil namespace access"
    );
    assert_eq!(records[0].addon_name.as_deref(), Some("TestAddon"));
    assert_eq!(records[0].container, "C_Container");
    assert_eq!(records[0].key, "MissingMethod");
}

#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
#[test]
fn missing_c_namespace_lookup_is_plain_table_without_diagnostic() {
    let env = env_with_loading_addon("TestAddon");

    env.exec(
        r#"
        assert(C_Container.MissingMethod == nil)
        assert(C_Container.MissingMethod == nil)
        assert(rawget(C_Container, "MissingMethod") == nil)
        assert(getmetatable(C_Container) == nil)
        "#,
    )
    .expect("missing namespace lookup should not error");

    let records = env.state().borrow().nil_symbol_accesses.clone();
    assert!(
        records.is_empty(),
        "plain modern C_* tables must not log missing members: {records:?}"
    );
}
