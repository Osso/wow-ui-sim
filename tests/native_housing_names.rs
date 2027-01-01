#![cfg(not(feature = "client-wrath"))]
//! `docs/specs/native-name-gate.md`: no native function of the housing and shop namespaces is missing.

use wow_ui_sim::lua_api::WowLuaEnv;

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
