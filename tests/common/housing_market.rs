//! Shop products that a test supplies to the housing market.

use wow_ui_sim::lua_api::WowLuaEnv;

/// A featured chair and lamp, and the featured bundle 5001 that contains both.
pub fn supply_chair_and_lamp(env: &WowLuaEnv) {
    let market = serde_json::json!({
        "products": [
            { "productID": 91001, "decorID": 1001, "variantIdentifier": 1, "price": 100 },
            { "productID": 91003, "decorID": 1002, "variantIdentifier": 1, "price": 125,
              "originalPrice": 150, "canPreview": false },
        ],
        "featuredProductIDs": [91001, 91003],
        "bundles": [{
            "productID": 5001,
            "price": 500,
            "decorEntries": [
                { "decorID": 1001, "quantity": 1 }, { "decorID": 1002, "quantity": 1 },
            ],
        }],
        "featuredBundleIDs": [5001],
    });
    env.exec(&format!(
        "A_Admin.SetHousingMarketProducts([==[{market}]==])"
    ))
    .expect("supply the products");
}

/// The products above, and the catalog entry of the lamp with item 6948.
pub fn supply_catalog_lamp(env: &WowLuaEnv) {
    supply_chair_and_lamp(env);
    env.exec(
        r#"A_Admin.SetHousingCatalogBaseEntry([[{"recordID":1002,"entryType":1,"itemID":6948,
            "name":"Sunspire Lamp","isUniqueTrophy":false,"totalNumStored":0,"totalNumPlaced":0,
            "remainingRedeemable":0,"numStored":0,"destroyableInstanceCount":0,
            "iconTexture":134414,"placementCost":3,"firstAcquisitionBonus":0,"sourceText":"",
            "canCustomize":false}]])"#,
    )
    .unwrap();
}
