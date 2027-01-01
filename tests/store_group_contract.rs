#[cfg(classic_client_api)]
use wow_ui_sim::c_api::store_catalog_model::{
    StoreCatalogInput, StoreEntryInput, StoreProductGroupInput, StoreProductInput,
    StoreProductSharedData,
};
#[cfg(classic_client_api)]
use wow_ui_sim::c_api::store_vas_model::{
    StoreVasCharacterInput, StoreVasRealmInput, StoreVasRequest,
};
#[cfg(any(feature = "client-retail", classic_client_api))]
use wow_ui_sim::lua_api::WowLuaEnv;

#[cfg(classic_client_api)]
const CHARACTER: &str = "Player-101-1-11";

/// One group with one name change product, and one character on the realm "Azeroth".
#[cfg(classic_client_api)]
fn supply_classic_shop(env: &WowLuaEnv) {
    let mut sim = env.state().borrow_mut();
    let store = &mut sim.store_glue.store_secure;
    store.catalog = StoreCatalogInput {
        groups: vec![StoreProductGroupInput {
            group_id: 501,
            parent_group_id: 0,
            order: 1,
            displayable: true,
            name: "Featured".into(),
            texture: None,
            display_type: 1,
            flags: 0,
            disabled_tooltip: None,
        }],
        products: vec![StoreProductInput {
            product_id: 2003,
            supported: true,
            session_eligible: true,
            display_eligible: true,
            dynamic_bundle: false,
            product_type: None,
            shared_data: StoreProductSharedData {
                vas_service_type: Some(4),
                ..Default::default()
            },
        }],
        entries: vec![StoreEntryInput {
            entry_id: 1003,
            product_id: 2003,
            group_id: 501,
            order: 1,
            banner_type: 0,
            hidden: false,
            nydus_link: None,
        }],
    };
    store.vas.purchase_eligible_product_ids.insert(2003);
    store.vas.realms.push(StoreVasRealmInput {
        virtual_realm_address: 101,
        realm_name: "Azeroth".into(),
        character_count: 1,
        ..Default::default()
    });
    store.vas.characters.push(StoreVasCharacterInput {
        realm_address: 101,
        realm_name: Some("Azeroth".into()),
        guid: Some(CHARACTER.into()),
        name: Some("Simhero".into()),
        ..Default::default()
    });
    sim.store_glue.connection_present = true;
}

#[cfg(classic_client_api)]
#[test]
fn the_classic_shop_starts_empty() {
    let env = WowLuaEnv::new().expect("Lua environment should initialize");
    env.exec_rilua_secure(
        r#"
        assert(not C_StoreSecure.IsAvailable() and not C_StoreSecure.HasProductList())
        assert(#C_StoreSecure.GetProductGroups() == 0 and #C_StoreSecure.GetRealmList() == 0)
        assert(#C_StoreSecure.GetCharactersForRealm("Azeroth") == 0)
        assert(C_StoreSecure.GetCurrencyInfo() == nil)
        assert(C_StoreSecure.GetCurrentRealmCategory() == 0)
        assert(C_StoreSecure.GetCurrentRealmContentSet() == 0)
        assert(C_StoreSecure.OpenNydusLink == nil and C_StoreSecure.IsDynamicBundle == nil)
        "#,
    )
    .expect("no product, realm or character is invented");
}

/// `Blizzard_StoreUISecure.lua` of these clients gives each entry to `SetID` and
/// removes entries with `table.remove`.
#[cfg(classic_client_api)]
#[test]
fn classic_store_product_groups_are_group_ids_in_a_new_table() {
    let env = WowLuaEnv::new().expect("Lua environment should initialize");
    supply_classic_shop(&env);
    env.exec_rilua_secure(
        r#"
        local groups = C_StoreSecure.GetProductGroups()
        assert(#groups == 1 and groups[1] == 501)
        table.remove(groups, 1)
        assert(#C_StoreSecure.GetProductGroups() == 1)
        "#,
    )
    .expect("the classic store gets a list of group IDs");
}

/// The order of the arguments is the one of the stock call in `Blizzard_StoreUISecure.lua`.
#[cfg(classic_client_api)]
#[test]
fn the_classic_shop_names_realms_by_text_and_has_no_guild_arguments() {
    let env = WowLuaEnv::new().expect("Lua environment should initialize");
    supply_classic_shop(&env);
    env.exec_rilua_secure(
        r#"
        local realms = C_StoreSecure.GetRealmList()
        assert(#realms == 1 and realms[1] == "Azeroth")
        local characters = C_StoreSecure.GetCharactersForRealm(realms[1])
        assert(#characters == 1 and characters[1].name == "Simhero")
        assert(#C_StoreSecure.GetCharactersForRealm("Kalimdor") == 0)
        assert(C_StoreSecure.PurchaseVASProduct(2003, characters[1].guid, nil, 202, nil, nil, false))
        "#,
    )
    .expect("the stock calls of the classic shop");
    let sim = env.state().borrow();
    let requests = &sim.store_glue.store_secure.vas.submitted_requests;
    assert!(
        matches!(
            requests.as_slice(),
            [StoreVasRequest::VasPurchase {
                product_id: 2003,
                destination_realm: Some(202),
                ..
            }]
        ),
        "{requests:?}"
    );
}

#[cfg(feature = "client-retail")]
#[test]
fn store_catalog_methods_remain_in_secureenv_after_environment_cleanup() {
    test_timeout! {
        crate::common::blizzard_addon_harness::with_blizzard_addon_closure(
            &["Blizzard_EnvironmentCleanup"],
            &[],
            |env, loaded| {
                assert!(loaded.iter().any(|name| name == "Blizzard_EnvironmentCleanup"));
                assert_empty_secure_store_catalog(env);
                assert_empty_secure_store_catalog(env);
            },
        );
    }
}

#[cfg(feature = "client-retail")]
fn assert_empty_secure_store_catalog(env: &WowLuaEnv) {
    env.exec_rilua_secure(
        r#"
        local store = C_StoreSecure
        assert(type(store.GetProductGroups) == "function")
        assert(type(store.GetProductGroupInfo) == "function")
        assert(type(store.GetProducts) == "function")
        assert(type(store.GetEntryInfo) == "function")
        assert(type(store.GetProductInfo) == "function")
        assert(type(store.IsAvailable) == "function")
        assert(type(store.GetCurrencyInfo) == "function")
        assert(type(store.GetProductList) == "function")
        assert(#store.GetProductGroups() == 0)
        assert(store.GetProductGroupInfo(1) == nil)
        assert(#store.GetProducts(1) == 0)
        assert(store.GetEntryInfo(1) == nil)
        assert(store.GetProductInfo(1) == nil)
        assert(store.IsAvailable() == false)
        assert(store.HasProductList() == false)
        assert(store.HasPurchaseList() == false)
        "#,
    )
    .expect("Retail catalog methods should remain available in secureenv");
}
