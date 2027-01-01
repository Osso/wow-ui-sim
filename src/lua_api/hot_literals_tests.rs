use super::*;

fn handle_count(handles: &HotLiteralHandles) -> usize {
    handles.globals.len()
        + handles.namespaces.len()
        + handles.frame_methods.len()
        + handles.metatable_keys.len()
        + handles.loader_sentinels.len()
}

/// Confirms [`HOT_LITERAL_COUNT`] stays in sync with the sum of the
/// per-category slices. Compile-time-ish; catches drift if a new
/// category is added without updating the total.
#[test]
fn count_equals_sum_of_categories() {
    let sum = HOT_GLOBALS.len()
        + HOT_NAMESPACES.len()
        + HOT_FRAME_METHODS.len()
        + HOT_METATABLE_KEYS.len()
        + HOT_LOADER_SENTINELS.len();
    assert_eq!(HOT_LITERAL_COUNT, sum);
}

/// End-to-end bootstrap: install the registry on a fresh VM and
/// confirm each category's handles decode back to the source bytes.
/// Pins the invariant that the static intern cache survives the
/// prewarm step.
#[test]
fn registry_install_produces_handles_that_decode_to_source_bytes() {
    use rilua::{Lua, LuaApiMut};

    let mut lua = Lua::new().expect("fresh rilua VM");
    let handles = HotLiteralRegistry::install(lua.state_mut());

    assert_eq!(handle_count(&handles), HOT_LITERAL_COUNT);

    // Spot-check one entry from each category — full roundtrip for
    // every entry in `every_handle_decodes_to_its_source_bytes`.
    let checks: &[(&'static [u8], GcRef<LuaString>)] = &[
        (HOT_GLOBALS[0], handles.globals[0]),
        (HOT_NAMESPACES[0], handles.namespaces[0]),
        (HOT_FRAME_METHODS[0], handles.frame_methods[0]),
        (HOT_METATABLE_KEYS[0], handles.metatable_key(0)),
        (HOT_LOADER_SENTINELS[0], handles.loader_sentinels[0]),
    ];
    for (expected, handle) in checks {
        let s = lua
            .state_mut()
            .gc
            .string_arena
            .get(*handle)
            .expect("interned string alive");
        assert_eq!(s.data(), *expected);
    }
}

/// Regression: installing through the real wow-ui-sim bootstrap path
/// (`WowLuaEnv::new`) populates `WowLuaAppData.hot_literals` with a
/// full-length `HotLiteralHandles`. Pins the invariant that the
/// `register_bootstrap_globals` prewarm step actually ran.
#[test]
fn bootstrap_populates_app_data_hot_literals() {
    use crate::lua_api::WowLuaEnv;
    use crate::lua_api::env::WowLuaAppData;
    use rilua::LuaApi;

    let env = WowLuaEnv::new().expect("fresh wow lua env");
    let lua = env.lua.borrow();
    let app = lua
        .state()
        .app_data::<WowLuaAppData>()
        .expect("app data present");
    let handles = app
        .hot_literals
        .as_ref()
        .expect("hot_literals populated by bootstrap prewarm");
    assert_eq!(handle_count(handles), HOT_LITERAL_COUNT);
}

/// The shared metatable accessor should return the bootstrap prewarmed
/// handle when app_data already holds the registry.
#[test]
fn hot_metatable_key_prefers_bootstrap_handle() {
    use crate::lua_api::WowLuaEnv;
    use rilua::{LuaApi, LuaApiMut};

    let env = WowLuaEnv::new().expect("fresh wow lua env");
    let mut lua = env.rilua_mut();
    for index in [
        metatable_idx::RILUA_FRAME_MT,
        metatable_idx::RILUA_FRAME_REFS,
    ] {
        let expected = {
            let state = lua.state();
            state
                .app_data::<crate::lua_api::env::WowLuaAppData>()
                .and_then(|app| app.hot_literals.as_ref())
                .expect("hot_literals populated")
                .metatable_key(index)
        };
        let actual = hot_metatable_key(lua.state_mut(), index);
        assert_eq!(actual, expected);
    }
}
