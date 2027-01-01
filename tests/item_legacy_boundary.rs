#[cfg(not(modern_retail_api))]
use wow_ui_sim::lua_api::WowLuaEnv;

#[test]
fn legacy_get_item_id_global_is_not_c_item_registration() {
    let c_item = concat!(
        include_str!("../crates/sim-base/src/c_api/item_spell/c_item.rs"),
        include_str!("../crates/sim-combat/src/c_api/item_spell/c_item.rs"),
        include_str!("../crates/sim-loading/src/c_api/item_spell/c_item.rs"),
        include_str!("../crates/sim-items/src/c_api/item_spell/c_item.rs"),
        include_str!("../crates/sim-social/src/c_api/item_spell/c_item.rs"),
        include_str!("../crates/sim-frames/src/c_api/item_spell/c_item.rs"),
        include_str!("../crates/sim-quests/src/c_api/item_spell/c_item.rs"),
        include_str!("../crates/sim-housing/src/c_api/item_spell/c_item.rs"),
        include_str!("../src/c_api/item_spell/c_item.rs")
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
        !c_item.contains("state.global, \"GetItemID\""),
        "legacy GetItemID global should not be registered from c_api::item_spell::c_item"
    );
    assert!(
        utility_registration.contains("real::item_legacy::register_legacy_item_globals"),
        "legacy GetItemID global should be registered from the Lua globals layer"
    );
}

#[test]
#[cfg(not(modern_retail_api))]
fn legacy_get_item_id_global_remains_registered() {
    let env = WowLuaEnv::new().expect("failed to create Lua environment");
    let (global_type, namespaced_type, global_id, namespaced_id): (String, String, i64, i64) = env
        .eval(
            r#"
            local link = "|cffffffff|Hitem:777::::::::80:::::|h[X]|h|r"
            return type(GetItemID), type(C_Item.GetItemID), GetItemID(link), C_Item.GetItemID(link)
            "#,
        )
        .expect("legacy item global should be registered");

    assert_eq!(global_type, "function");
    assert_eq!(namespaced_type, "function");
    assert_eq!(global_id, 777);
    assert_eq!(namespaced_id, 777);
}
