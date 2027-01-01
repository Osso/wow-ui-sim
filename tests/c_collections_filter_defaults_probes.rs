use wow_ui_sim::lua_api::WowLuaEnv;

fn env() -> WowLuaEnv {
    WowLuaEnv::new().expect("Failed to create Lua environment")
}

/// Era and Anniversary have no heirloom filters.
#[test]
fn toybox_and_heirloom_filter_defaults_are_registered() {
    let env = env();
    let result: String = env
        .eval(
            &r#"
            if C_ToyBoxInfo.IsUsingDefaultFilters() ~= true then return "toybox" end
            if HEIRLOOMS and C_HeirloomInfo.IsUsingDefaultFilters() ~= true then return "heirloom" end
            if C_TransmogCollection.IsUsingDefaultFilters() ~= true then return "transmog" end
            return "ok"
            "#
            .replace("HEIRLOOMS", if cfg!(vanilla_client_api) { "false" } else { "true" }),
        )
        .expect("collection filter defaults should be callable");

    assert_eq!(result, "ok");
}
