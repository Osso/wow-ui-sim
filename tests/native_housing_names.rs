#![cfg(not(feature = "client-wrath"))]
//! `docs/specs/native-name-gate.md`: no native function of the housing and shop namespaces is missing.

use wow_ui_sim::lua_api::WowLuaEnv;

/// INFERRED: no native function. Stock `Deprecated_12_0_5.lua` makes this wrapper, so the live
/// list has it; no generated documentation of the three clients names it.
#[cfg(modern_retail_api)]
const STOCK_WRAPPER: &str = "C_HousingCatalog.CanDestroyEntry";

/// The Retail list is of 12.1.7, the stock files of 12.1.5: the documentation of 12.1.5 does not
/// have these names and no stock file reads them. Delete this list with the 12.1.7 stock files.
#[cfg(modern_retail_api)]
const LATER_THAN_RETAIL_STOCK: [&str; 8] = [
    "C_CatalogShop.BypassAchievementRequirement",
    "C_CatalogShop.ConfirmVCProductPurchase",
    "C_CatalogShop.GetSelectionGroupInfo",
    "C_CatalogShop.IsFinishedLoadingVirtualCurrencies",
    "C_CatalogShop.OpenCatalogShopInteractionFromRewards",
    "C_CatalogShop.PurchaseProductWithSelectedProducts",
    "C_CatalogShop.ShouldDisplayUsesTemporaryCharactersWarningText",
    "C_CatalogShop.ValidateOverrideShopInteraction",
];

#[cfg(modern_retail_api)]
fn native_names() -> Vec<&'static str> {
    sim_data_profile::api_profile::API_NAMES
        .iter()
        .filter(|name| {
            ["C_Hous", "C_NeighborhoodInitiative.", "C_CatalogShop."]
                .iter()
                .any(|prefix| name.starts_with(prefix))
        })
        .copied()
        .filter(|name| *name != STOCK_WRAPPER)
        .filter(|name| !cfg!(feature = "client-retail") || !LATER_THAN_RETAIL_STOCK.contains(name))
        .collect()
}

/// VERIFIED (wowless lists of 2026-12-14): Mists, Era and Anniversary share these names. Each has
/// one more, which `classic_client_services.rs` tests.
#[cfg(classic_client_api)]
fn native_names() -> Vec<&'static str> {
    include_str!("data/api_surface/classic-housing-shop.txt")
        .lines()
        .collect()
}

/// The opposite direction of `native_name_gate.rs`. The same name can be in several namespaces, so a lost registration is
/// easy to miss in the source.
#[test]
fn housing_and_shop_namespaces_have_each_native_function() {
    let names = native_names();
    assert!(names.len() > 300, "found {}", names.len());
    let env = WowLuaEnv::new().expect("create Lua environment");
    let missing: String = env
        .eval(&format!(
            r#"
            local missing = {{}}
            for space, member in ([[{}]]):gmatch("([%w_]+)%.([%w_]+)") do
                local owner = rawget(_G, space)
                if not owner or type(owner[member]) ~= "function" then
                    missing[#missing + 1] = space .. "." .. member
                end
            end
            return table.concat(missing, " ")
            "#,
            names.join(" ")
        ))
        .expect("read the native names");
    assert_eq!(missing, "");
}
