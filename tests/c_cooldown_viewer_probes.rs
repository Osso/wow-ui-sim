use wow_ui_sim::lua_api::WowLuaEnv;

fn env() -> WowLuaEnv {
    WowLuaEnv::new().expect("Failed to create Lua environment")
}

#[test]
fn cooldown_viewer_empty_state_has_no_cooldowns() {
    let (category_count, cooldown_is_nil): (i32, bool) = env()
        .eval(
            r#"
            return
                #C_CooldownViewer.GetCooldownViewerCategorySet(Enum.CooldownViewerCategory.Essential, true),
                C_CooldownViewer.GetCooldownViewerCooldownInfo(1) == nil
            "#,
        )
        .unwrap();
    assert_eq!(category_count, 0);
    assert!(cooldown_is_nil);
}

#[test]
#[cfg(not(modern_retail_api))]
fn cooldown_id_is_nil_on_classic() {
    let is_nil: bool = env()
        .eval("return C_CooldownViewer.GetCooldownID() == nil")
        .unwrap();
    assert!(is_nil);
}

/// CooldownViewerSettings.lua:903 and GroupBuffFilter.lua:12 iterate the result.
#[cfg(modern_retail_api)]
#[test]
fn no_supplied_group_buff_gives_an_empty_list() {
    let count: i32 = env()
        .eval("return #C_CooldownViewer.GetGroupBuffItems()")
        .unwrap();
    assert_eq!(count, 0);
}
