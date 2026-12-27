//! Retail, PTR, Forever and Mists have `C_BlackMarket`. Clean-room answer 341: the Mists client
//! registers it in each world Lua state, although the captured list of wowless does not have it.
//! The other Classic caches hold the stock panel, but no list or answer gives them the namespace.

use wow_ui_sim::lua_api::WowLuaEnv;

fn namespace_and_admin_types(env: &WowLuaEnv) -> (String, String) {
    env.eval("return type(C_BlackMarket), type(A_Admin.SetBlackMarketState)")
        .expect("namespace types")
}

#[test]
fn only_retail_ptr_forever_and_mists_have_the_black_market_namespace() {
    let env = WowLuaEnv::new().expect("Lua environment should initialize");
    let (namespace, admin) = namespace_and_admin_types(&env);
    let expected = if cfg!(any(modern_retail_api, feature = "client-mists")) {
        ("table", "function")
    } else {
        ("nil", "nil")
    };
    assert_eq!((namespace.as_str(), admin.as_str()), expected);
}

#[cfg(feature = "client-mists")]
#[test]
fn the_mists_glue_screens_have_no_black_market_namespace() {
    use wow_ui_sim::screen::ScreenKind;

    let env = WowLuaEnv::new().expect("Lua environment should initialize");
    env.set_screen_mode(ScreenKind::CharacterSelect);
    assert_eq!(namespace_and_admin_types(&env).0, "nil");
    env.set_screen_mode(ScreenKind::Game);
    let functions: String = env
        .eval(
            "local names = {} for name in pairs(C_BlackMarket) do names[#names + 1] = name end
             table.sort(names) return table.concat(names, ' ')",
        )
        .expect("namespace functions");
    assert_eq!(
        functions,
        "Close GetHotItem GetItemInfoByID GetItemInfoByIndex GetNumItems IsViewOnly ItemPlaceBid RequestItems"
    );
}
