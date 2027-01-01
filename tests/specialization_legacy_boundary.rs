use wow_ui_sim::lua_api::WowLuaEnv;

#[test]
fn legacy_specialization_globals_are_not_c_api_surface() {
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
        !c_spec.contains("GetNumSpecGroups")
            && !c_spec.contains("GetSpecializationInfoByID")
            && !c_spec.contains("GetSpecializationRole"),
        "legacy specialization globals should not live in c_api::c_spec"
    );
    assert!(
        utility_registration
            .contains("real::specialization_legacy::register_legacy_specialization_globals"),
        "legacy specialization globals should be registered from the Lua globals layer"
    );
}

#[test]
fn legacy_specialization_globals_remain_registered() {
    let env = WowLuaEnv::new().expect("failed to create Lua environment");
    let (num_groups, num_specs_type): (i32, String) = env
        .eval(
            r#"
            return GetNumSpecGroups(),
                   type(GetNumSpecializations)
            "#,
        )
        .expect("legacy specialization globals should run");

    assert_eq!(num_groups, 1);
    assert_eq!(num_specs_type, "function");
}

/// Forever does not have this function.
#[test]
#[cfg(not(feature = "client-wowforever"))]
fn get_lfg_string_from_enum_gives_the_role_name() {
    let env = WowLuaEnv::new().expect("failed to create Lua environment");
    let role: String = env.eval("return GetLFGStringFromEnum(2)").unwrap();
    assert_eq!(role, "DAMAGER");
}
