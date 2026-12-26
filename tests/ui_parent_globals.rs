use wow_ui_sim::lua_api::WowLuaEnv;

#[cfg(not(modern_retail_api))]
#[test]
fn ui_parent_manage_frame_positions_is_callable_noop() {
    let env = WowLuaEnv::new().unwrap();
    let result: String = env
        .eval(
            r#"
            UIParent_ManageFramePositions()
            return type(UIParent_ManageFramePositions)
            "#,
        )
        .unwrap();

    assert_eq!(result, "function");
}

#[cfg(modern_retail_api)]
#[test]
fn ui_parent_manage_frame_positions_is_absent_on_modern_clients() {
    let env = WowLuaEnv::new().unwrap();
    let result: String = env
        .eval("return type(UIParent_ManageFramePositions)")
        .unwrap();
    assert_eq!(result, "nil");
}
