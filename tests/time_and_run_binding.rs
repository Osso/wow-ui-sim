//! Rust `time` (OsDocumentation.lua) and `RunBinding` (retail-12-1-5-70688.csv
//! `_G,RunBinding`; Forever consumer StackSplitFrame.lua:259).
#![cfg(any(feature = "client-retail", feature = "client-wowforever"))]

use wow_ui_sim::loader::load_addon;
use wow_ui_sim::lua_api::WowLuaEnv;

#[test]
fn time_converts_date_tables_like_os_time() {
    let env = WowLuaEnv::new().expect("Lua environment");
    env.exec(
        r#"
        local first = time({ year = 2024, month = 1, day = 2, hour = 3, min = 4, sec = 5 })
        local second = time({ year = "2024", month = "1", day = "3", hour = "3", min = "4", sec = "5" })
        assert(second - first == 86400, "one day apart: " .. tostring(second - first))
        assert(date("%Y-%m-%d %H:%M:%S", first) == "2024-01-02 03:04:05")
        "#,
    )
    .expect("time follows its date table");
    let now: f64 = env.eval("return time()").expect("current time");
    let unix = std::time::UNIX_EPOCH.elapsed().expect("time after 1970");
    assert!((now - unix.as_secs_f64()).abs() <= 2.0, "time() is {now}");
}

#[test]
fn run_binding_runs_the_declared_body_with_the_requested_key_state() {
    let directory = tempfile::tempdir().expect("temporary addon directory");
    std::fs::write(
        directory.path().join("Bindings.xml"),
        r#"<Bindings>
            <Binding name="RUN_A">RunTrace = (RunTrace or '') .. 'A' .. keystate .. ','</Binding>
            <Binding name="RUN_B">RunTrace = (RunTrace or '') .. 'B' .. keystate .. ','</Binding>
        </Bindings>"#,
    )
    .expect("write binding file");
    let toc = directory.path().join("RunBindingTest.toc");
    std::fs::write(&toc, "Bindings.xml\n").expect("write addon TOC");
    let env = WowLuaEnv::new().expect("Lua environment");
    load_addon(&env.loader_env(), &toc).expect("load addon");
    env.exec("RunBinding('RUN_A'); RunBinding('RUN_B', 'up'); RunBinding('RUN_A', 'down')")
        .expect("run bindings");
    let trace: String = env.eval("return RunTrace").expect("binding trace");
    assert_eq!(trace, "Adown,Bup,Adown,");
}

/// Answer 536: `keystate` belongs to one call, and a body reads the global environment only.
#[test]
fn a_binding_body_has_its_own_key_state_and_the_global_environment() {
    let directory = tempfile::tempdir().expect("temporary addon directory");
    std::fs::write(
        directory.path().join("Private.lua"),
        "PrivateName = 'private'\n",
    )
    .expect("write addon file");
    std::fs::write(
        directory.path().join("Bindings.xml"),
        r#"<Bindings>
            <Binding name="RUN_INNER">InnerState = keystate</Binding>
            <Binding name="RUN_OUTER">RunBinding('RUN_INNER', 'up'); OuterState = keystate; SeenName = PrivateName</Binding>
        </Bindings>"#,
    )
    .expect("write binding file");
    let toc = directory.path().join("BindingStateTest.toc");
    std::fs::write(
        &toc,
        "## AllowLoad: 1\n## UseSecureEnvironment: 1\nPrivate.lua\nBindings.xml\n",
    )
    .expect("write addon TOC");
    let env = WowLuaEnv::new().expect("Lua environment");
    load_addon(&env.loader_env(), &toc).expect("load addon");
    env.exec(
        r#"
        RunBinding('RUN_OUTER')
        assert(InnerState == 'up' and OuterState == 'down', tostring(OuterState))
        assert(keystate == nil, 'a body must not write a global')
        assert(PrivateName == nil and SeenName == nil, tostring(SeenName))
        "#,
    )
    .expect("binding body state");
}
