use wow_ui_sim::lua_api::WowLuaEnv;

#[test]
fn legacy_spell_flyout_globals_are_not_c_api_registration() {
    let c_spell_book = concat!(
        include_str!("../crates/sim-base/src/c_api/c_spell_book.rs"),
        include_str!("../crates/sim-combat/src/c_api/c_spell_book.rs"),
        include_str!("../src/c_api/c_spell_book.rs")
    );
    let utility_registration = concat!(
        include_str!("../crates/sim-base/src/lua_api/globals/utility_system_spell/mod.rs"),
        include_str!("../crates/sim-system/src/lua_api/globals/utility_system_spell/mod.rs"),
        include_str!("../crates/sim-combat/src/lua_api/globals/utility_system_spell/mod.rs"),
        include_str!("../crates/sim-frames/src/lua_api/globals/utility_system_spell/mod.rs"),
        include_str!("../crates/sim-quests/src/lua_api/globals/utility_system_spell/mod.rs"),
        include_str!("../src/lua_api/globals/utility_system_spell/mod.rs")
    );

    assert!(
        !c_spell_book.contains("state.global, \"GetFlyoutInfo\"")
            && !c_spell_book.contains("state.global, \"GetFlyoutSlotInfo\""),
        "legacy flyout globals should not be registered from c_api::c_spell_book"
    );
    assert!(
        utility_registration
            .contains("real::spell_flyout_legacy::register_legacy_spell_flyout_globals"),
        "legacy flyout globals should be registered from the Lua globals layer"
    );
}

#[cfg(not(feature = "client-wrath"))]
#[test]
fn the_flyouts_are_counted_in_the_supplied_order() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r##"
        -- Only the class tables of Retail and PTR give flyouts without the host.
        local count = GetNumFlyouts()
        assert((count > 0) == (GetFlyoutID(1) ~= nil) and GetFlyoutID(count + 1) == nil)
        A_Admin.SetSpellFlyouts({
            { flyoutID = 90, name = "First", description = "Travel", isKnown = true, slots = {} },
            { flyoutID = 17, name = "Second", description = "Support", isKnown = false, slots = {} },
        })
        assert(GetNumFlyouts() == 2 and GetFlyoutID(1) == 90 and GetFlyoutID(2) == 17)
        assert(GetFlyoutInfo(GetFlyoutID(1)) == "First")
        "##,
    )
    .unwrap();
}

#[test]
fn legacy_spell_flyout_globals_remain_registered() {
    let env = WowLuaEnv::new().expect("failed to create Lua environment");
    let global_type: String = env
        .eval("return type(GetFlyoutInfo)")
        .expect("legacy flyout globals should be registered");

    assert_eq!(global_type, "function");
}
