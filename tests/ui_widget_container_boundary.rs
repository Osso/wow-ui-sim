#[test]
fn ui_widget_container_mixin_is_not_c_api_surface() {
    let c_spec = concat!(
        include_str!("../crates/sim-base/src/c_api/c_spec.rs"),
        include_str!("../crates/sim-combat/src/c_api/c_spec.rs"),
        include_str!("../crates/sim-social/src/c_api/c_spec.rs"),
        include_str!("../src/c_api/c_spec.rs")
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
        !c_spec.contains("UIWidgetContainerMixin"),
        "UIWidgetContainerMixin is a Lua mixin and should not live in c_api::c_spec"
    );
    assert!(
        utility_registration.contains("real::ui_widget_container::register_widget_container_mixin"),
        "UIWidgetContainerMixin should be registered from the Lua globals layer"
    );
}
