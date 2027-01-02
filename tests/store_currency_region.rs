//! `C_StoreSecure.GetCurrencyRegion` (`docs/specs/store-secure-catalog.md`).
#![cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]

use wow_ui_sim::lua_api::WowLuaEnv;

#[test]
fn secure_code_reads_the_region_of_the_store_currency() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local secure = debug.getregistry().__secureenv
        local region = assert(secure.C_StoreSecure.GetCurrencyRegion, "missing in the secure environment")
        assert(region() == 0, "no currency")
        "#,
    )
    .unwrap();
}
