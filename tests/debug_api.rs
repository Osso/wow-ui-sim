use wow_ui_sim::lua_api::WowLuaEnv;

fn env() -> WowLuaEnv {
    WowLuaEnv::new().expect("Failed to create Lua environment")
}

#[cfg(feature = "client-wrath")]
#[test]
fn debug_window_methods_append_rendered_lines_to_console_output() {
    let env = env();
    env.exec(
        r#"
        C_Debug.PrintToDebugWindow("alpha")
        C_Debug.ViewInDebugWindow("beta", 42, true, nil)
        "#,
    )
    .unwrap();

    let output = &env.state().borrow().console_output;
    assert_eq!(output.len(), 2, "debug output should append two lines");
    assert_eq!(output[0], "alpha");
    assert_eq!(output[1], "beta\t42\ttrue\tnil");
}

#[cfg(not(feature = "client-wrath"))]
#[test]
fn debug_calls_without_debug_data_do_nothing() {
    env()
        .exec(
            r##"
            local objects = C_Debug.GetMapDebugObjects(84)
            assert(type(objects) == "table" and next(objects) == nil)
            assert(select("#", C_Debug.GetAllPortLocsForMap(84)) == 0)
            assert(select("#", C_Debug.TeleportToMapDebugObject(1)) == 0)
            assert(C_Debug.TeleportToMapLocation(84, 0.5, 0.5) == false)
            assert(select("#", C_Debug.ToggleWindDebugMenu()) == 0)
            assert(C_Debug.PrintToDebugWindow == nil and C_Debug.ViewInDebugWindow == nil)
            PrintToDebugWindow("the stock wrapper tests for the member")
            "##,
        )
        .unwrap();
}

#[cfg(not(feature = "client-wrath"))]
#[test]
fn debug_calls_check_their_required_arguments() {
    env()
        .exec(
            r##"
            local function refused(usage, call, ...)
                local ok, message = pcall(call, ...)
                assert(not ok and message:find(usage, 1, true), message)
            end
            refused("Usage: local mapDebugObjects = C_Debug.GetMapDebugObjects(uiMapID)", C_Debug.GetMapDebugObjects)
            refused("Usage: local debugPortLocInfos = C_Debug.GetAllPortLocsForMap(uiMapID)", C_Debug.GetAllPortLocsForMap, {})
            refused("Usage: C_Debug.TeleportToMapDebugObject(debugObjectIndex)", C_Debug.TeleportToMapDebugObject)
            local usage = "Usage: local success = C_Debug.TeleportToMapLocation(uiMapID, mapX, mapY)"
            refused(usage, C_Debug.TeleportToMapLocation, 84, 0.5)
            refused(usage, C_Debug.TeleportToMapLocation)
            "##,
        )
        .unwrap();
}

#[cfg(not(feature = "client-wrath"))]
#[test]
fn the_atlas_command_returns_nothing_and_only_modern_clients_check_the_name() {
    env()
        .exec(
            r##"
            assert(select("#", HandleAtlasMemberCommand("communities-icon-chat")) == 0)
            assert(select("#", HandleAtlasMemberCommand("no-such-atlas")) == 0)
            "##,
        )
        .unwrap();
    let refused: bool = env()
        .eval("return not pcall(HandleAtlasMemberCommand)")
        .unwrap();
    assert_eq!(refused, cfg!(modern_retail_api));
}

#[cfg(not(feature = "client-wrath"))]
#[test]
fn an_exception_report_reaches_the_host_without_an_event() {
    let env = env();
    env.exec(
        r##"
        assert(select("#", ProcessExceptionClient("100% broken", "broken", 2)) == 0)
        for _, call in ipairs({
            function() ProcessExceptionClient("a", "b") end,
            function() ProcessExceptionClient("a", nil, 1) end,
            function() ProcessExceptionClient({}, "b", 1) end,
            function() ProcessExceptionClient("a", "b", -1) end,
        }) do
            local ok, message = pcall(call)
            local usage = "Usage: ProcessExceptionClient(description, summary, luaFramesToSkip)"
            assert(not ok and message:find(usage, 1, true), message)
        end
        "##,
    )
    .unwrap();
    let report = env.state().borrow().last_exception_report.clone().unwrap();
    assert_eq!(report.description, "100% broken");
    assert_eq!(report.summary, "broken");
    assert_eq!(report.lua_frames_to_skip, 2);
}
