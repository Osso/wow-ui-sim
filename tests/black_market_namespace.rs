//! wowless lists `C_BlackMarket` for Retail, PTR and Forever only. The Classic caches hold the
//! stock panel, but it loads on demand and only `BLACK_MARKET_OPEN` opens it.
#![cfg(any(modern_retail_api, classic_client_api))]

use wow_ui_sim::lua_api::WowLuaEnv;

#[test]
fn only_retail_ptr_and_forever_have_the_black_market_namespace() {
    let env = WowLuaEnv::new().expect("Lua environment should initialize");
    let (namespace, admin): (String, String) = env
        .eval("return type(C_BlackMarket), type(A_Admin.SetBlackMarketState)")
        .expect("namespace types");
    let expected = if cfg!(modern_retail_api) {
        ("table", "function")
    } else {
        ("nil", "nil")
    };
    assert_eq!((namespace.as_str(), admin.as_str()), expected);
}
