use super::*;

#[test]
fn version_is_nonzero() {
    assert!(WHITELIST_VERSION >= 1);
}

/// The shared metatable accessor must still fall back when no bootstrap
/// registry has been installed yet.
#[test]
fn hot_metatable_key_falls_back_without_bootstrap_registry() {
    use rilua::{Lua, LuaApiMut};

    let mut lua = Lua::new().expect("fresh rilua VM");
    for index in [
        metatable_idx::RILUA_FRAME_MT,
        metatable_idx::RILUA_FRAME_REFS,
    ] {
        let expected = {
            let state = lua.state_mut();
            state.gc.intern_string_static(HOT_METATABLE_KEYS[index])
        };
        let actual = hot_metatable_key(lua.state_mut(), index);
        assert_eq!(actual, expected);
    }
}
