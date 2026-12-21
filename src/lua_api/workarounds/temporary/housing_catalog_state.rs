//! Temporary housing compatibility surface.
//!
//! Catalog variants/search are state-backed and start empty. Remaining legacy
//! decor/neighborhood fixtures stay isolated here until their backing models exist.

const HOUSING_CATALOG_STATE_LUA: &str = include_str!("housing_catalog_state.lua");

pub(crate) fn apply_bootstrap(lua: &mut rilua::Lua) -> crate::Result<()> {
    // Only inverse profiles publish the original seeded exterior members.
    // Modern profiles install real state-backed APIs; no missing-method fallback.
    let install_legacy = if crate::c_api::c_housing::exterior::MODELED {
        ""
    } else {
        "install()"
    };
    let legacy = !matches!(
        crate::client_profile::ACTIVE,
        crate::client_profile::ClientProfile::Retail
            | crate::client_profile::ClientProfile::WowForever
    );
    let retail = cfg!(feature = "client-retail");
    let forever = crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::WowForever;
    let source = format!(
        "local install = (function(legacy, retail, forever)\n{HOUSING_CATALOG_STATE_LUA}\nend)({legacy}, {retail}, {forever})\n{install_legacy}"
    );
    lua.exec(&source)?;
    #[cfg(not(any(feature = "client-retail", feature = "client-wowforever")))]
    lua.exec(
        r#"
        function C_HousingNeighborhood.IsNeighborhoodManager() return false end
        function C_HousingCatalog.HasFeaturedEntries() return true end
        local decorHidden = false
        function C_HouseExterior.IsExteriorDecorHidden() return decorHidden end
        function C_HouseExterior.SetExteriorDecorHidden(value) decorHidden = not not value end
    "#,
    )?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use crate::c_api::c_catalog_shop_products::{CatalogShopProductInfo, CatalogShopSectionInfo};
    use crate::client_profile::{ACTIVE, ClientProfile};
    use crate::lua_api::WowLuaEnv;

    fn supply_category_products(env: &WowLuaEnv) {
        let category: i32 = env
            .eval("return Constants.HousingCatalogConsts.HOUSING_CATALOG_ALL_CATEGORY_ID")
            .unwrap();
        let mut state = env.state().borrow_mut();
        let catalog = &mut state.catalog_shop_products;
        for (id, name) in [(91001, "Sunspire Chair"), (91003, "Azure Reading Lamp")] {
            catalog.products.insert(
                id,
                CatalogShopProductInfo {
                    catalog_shop_product_id: f64::from(id),
                    name: name.into(),
                    ..Default::default()
                },
            );
        }
        catalog.sections.insert(
            (category, 1),
            CatalogShopSectionInfo {
                id: 1.0,
                product_ids: vec![91001, 91003],
                ..Default::default()
            },
        );
    }

    const CATALOG_PROBE: &str = r#"
                if type(C_CatalogShop.IsShop2Enabled()) ~= "boolean" then
                    return "bad_shop_flag_type"
                end
                local productIDs = C_CatalogShop.GetProductIDsForCategory(
                    Constants.HousingCatalogConsts.HOUSING_CATALOG_ALL_CATEGORY_ID)
                if type(productIDs) ~= "table" or #productIDs == 0 then
                    return "bad_catalog_products"
                end
                local decorInfo = C_HousingDecor.GetSelectedDecorInfo()
                if type(decorInfo) ~= "table" or decorInfo.decorID == nil then
                    return "bad_decor"
                end
                local featured = C_HousingCatalog.GetFeaturedSmallProducts()
                if type(featured) ~= "table" or #featured == 0 then
                    return "bad_featured"
                end
                local searcher = C_HousingCatalog.CreateCatalogSearcher()
                if type(searcher) ~= "table" then
                    return "bad_searcher_type"
                end
                if searcher:GetSearchCount() ~= 0 then
                    return "searcher_count_not_empty"
                end
                return "ok"
                "#;

    #[test]
    fn installs_housing_catalog_surface() {
        let env = WowLuaEnv::new().expect("lua env should initialize");
        let expected_shop2_enabled = matches!(ACTIVE, ClientProfile::Retail | ClientProfile::Ptr);
        if expected_shop2_enabled {
            env.set_server_mirrored_cvar("shop2Enabled", "1")
                .expect("Shop2 default input should be accepted");
        }
        if matches!(ACTIVE, ClientProfile::Retail | ClientProfile::WowForever) {
            supply_category_products(&env);
            env.exec("local ids = C_CatalogShop.GetProductIDsForCategory(Constants.HousingCatalogConsts.HOUSING_CATALOG_ALL_CATEGORY_ID); assert(#ids == 2 and ids[1] == 91001 and ids[2] == 91003)").unwrap();
        }
        let shop2_enabled: bool = env
            .eval("return C_CatalogShop.IsShop2Enabled()")
            .expect("shop2 setting should be queryable");
        assert_eq!(shop2_enabled, expected_shop2_enabled);
        let result: String = env
            .eval(CATALOG_PROBE)
            .expect("housing catalog probe should run");
        assert_eq!(result, "ok");
        if expected_shop2_enabled {
            let shop2_enabled: bool = env
                .eval("return C_CatalogShop.IsShop2Enabled()")
                .expect("R38 Shop 2 default should be queryable");
            assert!(shop2_enabled, "R38 verifies the default is enabled");
        }
    }
}
