#![cfg(feature = "client-retail")]

use wow_ui_sim::lua_api::WowLuaEnv;

#[test]
fn retail_publishes_declared_catalog_queries() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local ids = C_SpecializationInfo.GetAllClassIDs()
        assert(#ids == 13 and ids[1] == 1 and ids[13] == 13)
        ids[1] = 999
        assert(C_SpecializationInfo.GetAllClassIDs()[1] == 1)
        assert(type(C_TransmogSets.HasAnyValidSets) == "function")
        assert(C_TransmogSets.HasAnyValidSets() == false)
        "#,
    )
    .unwrap();
}
