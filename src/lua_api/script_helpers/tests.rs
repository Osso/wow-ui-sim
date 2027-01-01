use super::*;
use crate::lua_api::WowLuaEnv;
use rilua::{LuaApi, LuaApiMut};

#[test]
fn call_error_handler_state_mirrors_first_seen_errors_to_console_output() {
    let env = WowLuaEnv::new().expect("env should initialize");
    {
        let mut lua = env.rilua_mut();
        call_error_handler_state(lua.state_mut(), "boom");
        call_error_handler_state(lua.state_mut(), "boom");
    }

    let state = env.state().borrow();
    let mirrored: Vec<_> = state
        .console_output
        .iter()
        .filter(|line| line.starts_with("Lua error: boom"))
        .collect();
    assert_eq!(
        mirrored.len(),
        1,
        "duplicate Lua errors should be deduped in GUI console output"
    );
}

#[test]
fn collect_lua_error_tracks_records_and_counts_without_console_mirroring() {
    let env = WowLuaEnv::new().expect("env should initialize");
    {
        let lua = env.rilua();
        let _ = collect_lua_error(lua.state(), "boom");
        let _ = collect_lua_error(lua.state(), "boom");
    }

    let state = env.state().borrow();
    assert_eq!(state.lua_errors.len(), 2, "raw errors should be recorded");
    assert_eq!(
        state.lua_error_records.len(),
        2,
        "addon-attributed records should be recorded"
    );
    assert_eq!(
        state.lua_error_counts.get("boom"),
        Some(&2),
        "normalized counts should increment"
    );
    assert!(
        state
            .console_output
            .iter()
            .all(|line| !line.starts_with("Lua error: boom")),
        "collector-only path should not mirror to GUI console"
    );
}

#[test]
fn error_handler_failures_are_counted_once_as_warnings() {
    let env = WowLuaEnv::new().expect("env should initialize");
    {
        let mut lua = env.rilua_mut();
        lua.exec("seterrorhandler(function(msg) error('handler boom: ' .. msg) end)")
            .expect("seterrorhandler should install callback");
        call_error_handler_state(lua.state_mut(), "root boom");
        call_error_handler_state(lua.state_mut(), "root boom");
    }

    let state = env.state().borrow();
    assert_eq!(
        state.lua_error_counts.get("root boom"),
        Some(&2),
        "original errors should be counted through canonical sink"
    );
    assert_eq!(state.lua_error_counts.len(), 1, "a warning is no error");
    assert_eq!(state.lua_warnings.len(), 1);
    let (message, count) = &state.lua_warnings[0];
    assert!(message.contains("handler boom: root boom"), "{message}");
    assert_eq!(*count, 2);
}
