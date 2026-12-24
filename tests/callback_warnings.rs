//! Edges of `secureexecuterange` warnings and of secure calls.

use wow_ui_sim::lua_api::WowLuaEnv;

const COLLECT_WARNINGS: &str = r#"
    WARNINGS = 0
    local listener = CreateFrame("Frame")
    listener:RegisterEvent("LUA_WARNING")
    listener:SetScript("OnEvent", function()
        WARNINGS = WARNINGS + 1
        if FAIL_LISTENER then error("listener failed") end
    end)
"#;

fn env_with_listener() -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("Lua environment");
    env.exec(COLLECT_WARNINGS).expect("listener");
    env
}

#[test]
fn one_frame_delivers_at_most_100_warnings_and_drops_the_rest() {
    let env = env_with_listener();
    env.exec(
        r#"
        local entries = {}
        for i = 1, 150 do entries[i] = i end
        secureexecuterange(entries, function(key) error("entry " .. key, 0) end)
    "#,
    )
    .unwrap();
    env.fire_on_update(0.01).unwrap();
    env.fire_on_update(0.01).unwrap();
    env.exec("assert(WARNINGS == 100, WARNINGS)").unwrap();
    assert_eq!(env.state().borrow().lua_warnings.len(), 150);
}

#[test]
fn a_failing_warning_listener_gets_each_warning_once() {
    let env = env_with_listener();
    env.exec(
        r#"
        FAIL_LISTENER = true
        secureexecuterange({ 1, 2, 3 }, function(key) error("entry " .. key, 0) end)
    "#,
    )
    .unwrap();
    env.fire_on_update(0.01).unwrap();
    env.fire_on_update(0.01).unwrap();
    env.exec("assert(WARNINGS == 3, WARNINGS)").unwrap();
}

#[test]
fn a_yield_inside_securecall_is_handled_and_the_coroutine_continues() {
    WowLuaEnv::new()
        .expect("Lua environment")
        .exec(
            r##"
            local handled = {}
            seterrorhandler(function(message) handled[#handled + 1] = message end)
            local run = coroutine.wrap(function()
                return select("#", securecall(coroutine.yield, "inside"))
            end)
            assert(run() == 0, "the yield does not leave securecall")
            assert(#handled == 1 and handled[1]:find("yield"), handled[1])
        "##,
        )
        .expect("yield inside securecall");
}

#[cfg(feature = "retail-12-0-0")]
#[test]
fn a_watchdog_stop_ends_one_range_entry_only() {
    let directory = tempfile::tempdir().unwrap();
    let addon = directory.path().join("RangeWatchdog");
    std::fs::create_dir_all(&addon).unwrap();
    let toc = addon.join("RangeWatchdog.toc");
    std::fs::write(&toc, "## Interface: 120000\nmain.lua\n").unwrap();
    std::fs::write(
        addon.join("main.lua"),
        "local frame = CreateFrame('Frame'); frame:RegisterEvent('PLAYER_LOGIN'); \
         frame:SetScript('OnEvent', function() \
             secureexecuterange({ true, false }, function(_, loop) \
                 while loop do end \
                 LaterEntryRan = true \
             end) \
         end)",
    )
    .unwrap();
    let env = WowLuaEnv::new().unwrap();
    env.set_script_watchdog_timeout_for_tests(std::time::Duration::from_secs(60));
    env.exec("SetCVar('luaScriptBucketThrottleEnabled', '0')")
        .unwrap();
    wow_ui_sim::loader::load_addon(&env.loader_env(), &toc).unwrap();
    env.set_script_watchdog_timeout_for_tests(std::time::Duration::ZERO);
    env.fire_event("PLAYER_LOGIN").unwrap();

    env.exec("assert(LaterEntryRan)").unwrap();
    let state = env.state().borrow();
    assert!(state.lua_warnings[0].0.contains("script ran too long"));
}
