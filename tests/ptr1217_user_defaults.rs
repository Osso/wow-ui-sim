//! User-approved PTR 12.1.7 and Forever defaults (not native evidence).
#![cfg(ptr_forever_api)]

use wow_ui_sim::lua_api::WowLuaEnv;

#[test]
fn transfer_destinations_default_to_empty_lists() {
    let env = WowLuaEnv::new().expect("lua env");
    for transfer in ["PaidCharacter", "Hardcore"] {
        let (kind, count): (String, i32) = env
            .eval(&format!(
                "local d = C_CharacterServices.Get{transfer}TransferSuperDistrictDestinations() \
                 return type(d), #d",
            ))
            .expect("transfer destinations");
        assert_eq!((kind.as_str(), count), ("table", 0), "{transfer}");
    }
}

#[cfg(feature = "client-ptr")]
#[test]
fn actor_unit_creature_display_load_reports_no_model() {
    let env = WowLuaEnv::new().expect("lua env");
    let success: bool = env
        .eval(
            "return CreateFrame('ModelScene'):CreateActor():SetModelByUnitCreatureDisplayID('pet')",
        )
        .expect("actor method");
    assert!(!success);
}
