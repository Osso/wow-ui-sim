#![cfg(feature = "client-retail")]

use wow_ui_sim::lua_api::WowLuaEnv;

prefork_full_ui_case! {
fn blizzard_catalog_shop_shared_util_constants_table_is_populated(env: &WowLuaEnv) {

    let constants_present: bool = env
        .eval(
            "return type(CatalogShopConstants) == 'table' \
                and type(CatalogShopConstants.ScrollViewType) == 'table' \
                and CatalogShopConstants.ScrollViewType.List == 1 \
                and CatalogShopConstants.ScrollViewType.Grid == 2 \
                and type(CatalogShopConstants.CardTemplate) == 'table' \
                and CatalogShopConstants.CardTemplate.Wide == 'WideCatalogShopProductCardTemplate' \
                and CatalogShopConstants.CardTemplate.Small == 'SmallCatalogShopProductCardTemplate'",
        )
        .expect("constants query should succeed");
    assert!(
        constants_present,
        "CatalogShopConstants and its nested tables should be populated after load"
    );
}
}

prefork_full_ui_case! {
fn blizzard_catalog_shop_shared_util_secure_dependency_loads_helpers(env: &WowLuaEnv) {

    let helpers_loaded_from_secure_dependency: bool = env
        .eval(
            "local secureUtil = rawget(__secureenv, 'CatalogShopUtil'); \
             return type(_G.CatalogShopUtil) == 'table' \
                and type(secureUtil) == 'table' \
                and type(secureUtil.GetPlayerActorLabelTag) == 'function' \
                and type(secureUtil.CreateDefaultProductDisplayData) == 'function'",
        )
        .expect("CatalogShopUtil secure dependency query should succeed");
    assert!(
        helpers_loaded_from_secure_dependency,
        "Blizzard_CatalogShopSharedUtil should publish CatalogShopUtil helpers in both _G and __secureenv"
    );
}
}

prefork_full_ui_case! {
fn blizzard_catalog_shop_shared_util_exposes_helper_functions(env: &WowLuaEnv) {

    let helpers_present: bool = env
        .eval(
            "return type(CatalogShopUtil) == 'table' \
                and type(CatalogShopUtil.GetPlayerActorLabelTag) == 'function' \
                and type(CatalogShopUtil.CreateDefaultProductDisplayData) == 'function' \
                and type(CatalogShopUtil.ExtractProductInfoForDisplayData) == 'function' \
                and type(CatalogShopUtil.TranslateProductInfoToProductDisplayData) == 'function' \
                and type(CatalogShopUtil.HasSpecialActors) == 'function'",
        )
        .expect("helpers query should succeed");
    assert!(
        helpers_present,
        "CatalogShopUtil should expose its core helper functions after load"
    );

    let default_display_data_shape_ok: bool = env
        .eval(
            "local data = CatalogShopUtil.CreateDefaultProductDisplayData(); \
             return type(data) == 'table'",
        )
        .expect("default display data query should succeed");
    assert!(
        default_display_data_shape_ok,
        "CatalogShopUtil.CreateDefaultProductDisplayData should return a table"
    );
}
}
