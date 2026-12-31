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
