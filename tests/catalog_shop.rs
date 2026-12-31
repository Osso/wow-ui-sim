use crate::common::blizzard_ui_dir;

use wow_ui_sim::c_api::c_catalog_shop_products::{
    CatalogShopProductDisplayInfo, CatalogShopProductInfo, CatalogShopSectionInfo,
};
use wow_ui_sim::loader::discover_blizzard_addons_for_screen;
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::screen::ScreenKind;
use wow_ui_sim::startup::fire_startup_events_for_screen;

fn load_full_game_ui() -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("Failed to create Lua environment");
    env.set_screen_size(1024.0, 768.0);
    env.set_screen_mode(ScreenKind::Game);

    {
        let mut state = env.state().borrow_mut();
        state.addon_base_paths = vec![blizzard_ui_dir()];
    }

    wow_ui_sim::xml::register_intrinsic_templates();

    let ui = blizzard_ui_dir();
    let addons = discover_blizzard_addons_for_screen(&ui, ScreenKind::Game);
    for (name, toc_path) in &addons {
        wow_ui_sim::loader::load_addon(&env.loader_env(), toc_path).unwrap_or_else(|err| {
            panic!("[load {name}] FAILED: {err}");
        });
    }

    crate::common::load_startup_bootstraps(&env);
    env.apply_post_load_workarounds();
    fire_startup_events_for_screen(&env, ScreenKind::Game);
    env
}

fn catalog_product_record() -> CatalogShopProductInfo {
    CatalogShopProductInfo {
        catalog_shop_product_id: 2003.0,
        name: "Apprentice Rider Bundle".into(),
        r#type: Some("Bundle".into()),
        description: "Explicit full UI storefront fixture".into(),
        icon_texture: "Interface\\Icons\\Ability_Mount_RidingHorse".into(),
        price: "10".into(),
        original_price: "10".into(),
        background_texture: "shop-bg-map-blue".into(),
        is_bundle: true,
        sub_items_loaded: true,
        ..Default::default()
    }
}

fn catalog_display_record() -> CatalogShopProductDisplayInfo {
    CatalogShopProductDisplayInfo {
        default_preview_model_scene_id: 1.0,
        default_card_model_scene_id: 1.0,
        default_wide_card_model_scene_id: 1.0,
        product_type: Some("Bundle".into()),
        ..Default::default()
    }
}

fn insert_catalog_product_fixture(env: &WowLuaEnv) {
    #[cfg(feature = "client-retail")]
    crate::common::store_catalog_fixture::publish_featured_catalog(env);
    let category_ids: Vec<i32> = env
        .eval("return C_CatalogShop.GetAvailableCategoryIDs()")
        .unwrap();
    assert!(
        !category_ids.is_empty(),
        "fixture requires catalog navigation categories"
    );
    let mut state = env.state().borrow_mut();
    let catalog = &mut state.catalog_shop_products;
    catalog.products.insert(2003, catalog_product_record());
    catalog.displays.insert(2003, catalog_display_record());
    for category_id in category_ids {
        catalog.sections.insert(
            (category_id, 1),
            CatalogShopSectionInfo {
                id: 1.0,
                display_name: "Full UI fixture products".into(),
                product_ids: vec![2003],
                parent_catalog_shop_category_info_id: Some(f64::from(category_id)),
                ..Default::default()
            },
        );
    }
}

#[cfg(feature = "client-retail")]
prefork_full_ui_case! {
fn catalog_shop_loads_and_populates_navigation_and_products(env: &WowLuaEnv) {
    insert_catalog_product_fixture(env);

    let (loaded, reason): (bool, Option<String>) = env
        .eval("return C_AddOns.LoadAddOn('Blizzard_CatalogShop')")
        .expect("LoadAddOn('Blizzard_CatalogShop') should return");
    assert!(
        loaded,
        "Blizzard_CatalogShop should load successfully: reason={reason:?}"
    );

    {
        let mut state = env.state().borrow_mut();
        state.lua_errors.clear();
        state.lua_error_records.clear();
        state.lua_error_counts.clear();
    }

    env.exec("CatalogShopFrame:Show()")
        .expect("CatalogShopFrame:Show() should run");
    env.process_timers().expect("deliver the answer of the shop");

    let targeted: Vec<String> = env
        .state()
        .borrow()
        .lua_errors
        .clone()
        .into_iter()
        .filter(|message| message.contains("expected number, got nil at argument 1"))
        .collect();

    assert!(
        targeted.is_empty(),
        "CatalogShop should not emit the numeric startup regression when shown:\n  {}",
        targeted.join("\n  ")
    );

    let result: String = env
        .eval(
            r#"
            local categoryIDs = C_CatalogShop.GetAvailableCategoryIDs()
            if not categoryIDs or #categoryIDs == 0 then
                return "no_categories"
            end

            if CatalogShopFrame.failedLoad then
                return "failed_load"
            end

            if CatalogShopFrame.CatalogShopUnavailableScreenFrame:IsShown() then
                return "unavailable_screen_shown"
            end

            local navProvider = CatalogShopFrame.HeaderFrame.CatalogShopNavBar.NavButtonScrollBox:GetDataProvider()
            if not navProvider then
                return "missing_nav_provider"
            end

            if navProvider:GetSize() == 0 then
                return "nav_provider_empty"
            end

            EventRegistry:TriggerEvent("CatalogShop.OnCategorySelected", categoryIDs[1])

            local productProvider = CatalogShopFrame.ProductContainerFrame.ProductsScrollBoxContainer.ScrollBox:GetDataProvider()
            if not productProvider then
                return "missing_product_provider"
            end

            if productProvider:GetSize() == 0 then
                return "product_provider_empty"
            end

            local firstProduct = productProvider:FindElementDataByPredicate(function(elementData)
                return elementData.elementType == CatalogShopConstants.ScrollViewElementType.Product
            end)
            if not firstProduct then
                return "missing_first_product"
            end

            return firstProduct.name or ""
            "#,
        )
        .expect("catalog shop UI should be queryable");

    assert_eq!(result, "Apprentice Rider Bundle");
}
}

#[cfg(feature = "client-retail")]
prefork_full_ui_case! {
fn catalog_shop_bundle_card_uses_default_model_scene_id(env: &WowLuaEnv) {

    let (loaded, reason): (bool, Option<String>) = env
        .eval("return C_AddOns.LoadAddOn('Blizzard_CatalogShop')")
        .expect("LoadAddOn('Blizzard_CatalogShop') should return");
    assert!(
        loaded,
        "Blizzard_CatalogShop should load successfully: reason={reason:?}"
    );

    env.exec(
        r#"
        local seen_model_scene_id = nil
        CatalogShopUtil.SetupModelSceneForBundle = function(modelScene, modelSceneID, displayData, ...)
            seen_model_scene_id = modelSceneID
        end

        local card = CreateFrame("Button", "CatalogShopCardProbe", UIParent, "DefaultCatalogShopCardTemplate")
        card.useWideCardSettings = false
        card.productInfo = {
            catalogShopProductID = 1,
            cardDisplayData = {
                selectedModelSceneID = 4242,
                defaultModelSceneID = 31337,
                overrideModelSceneID = 4242,
            },
            isBundleChild = false,
            categoryID = 1,
        }

        local displayInfo = {
            defaultCardModelSceneID = 31337,
            overrideCardModelSceneID = 4242,
            selectedModelSceneID = 4242,
            hasUnknownLicense = false,
            productType = CatalogShopConstants.ProductType.Bundle,
        }

        card:SetModelScene(card.productInfo, true, displayInfo, CatalogShopConstants.ProductType.Bundle)
        assert(seen_model_scene_id == 31337, "bundle cards should pass defaultCardModelSceneID to SetupModelSceneForBundle")
        "#,
    )
    .expect("bundle card default model scene routing should run");
}
}

#[cfg(feature = "client-retail")]
prefork_full_ui_case! {
fn catalog_shop_product_display_translation_uses_override_scene_when_default_is_missing(env: &WowLuaEnv) {

    env.exec(
        r#"
        local original_get_model_scene_info_by_id = C_ModelInfo.GetModelSceneInfoByID
        local seen_model_scene_id = nil
        C_ModelInfo.GetModelSceneInfoByID = function(modelSceneID)
            seen_model_scene_id = modelSceneID
            return "mock", {}, {}, 0
        end

        local displayInfo = CatalogShopUtil.TranslateProductInfoToProductDisplayData(
            { productType = CatalogShopConstants.ProductType.Bundle },
            nil,
            4242
        )

        C_ModelInfo.GetModelSceneInfoByID = original_get_model_scene_info_by_id

        assert(seen_model_scene_id == 4242, "translation should fall back to the override scene id")
        assert(displayInfo.selectedModelSceneID == 4242, "translation should preserve the selected scene id")
        "#,
    )
    .expect("catalog shop product display translation should run");
}
}

#[cfg(feature = "client-retail")]
prefork_full_ui_case! {
fn catalog_shop_load_does_not_request_nil_model_scene_ids(env: &WowLuaEnv) {

    env.exec(
        r#"
        local original = C_ModelInfo.GetModelSceneInfoByID
        __catalog_shop_nil_model_scene_calls = {}
        C_ModelInfo.GetModelSceneInfoByID = function(modelSceneID)
            if modelSceneID == nil then
                __catalog_shop_nil_model_scene_calls[#__catalog_shop_nil_model_scene_calls + 1] = debug.traceback("nil model scene id")
                return nil
            end
            return original(modelSceneID)
        end
        "#,
    )
    .expect("should install model scene probe");

    let (loaded, reason): (bool, Option<String>) = env
        .eval("return C_AddOns.LoadAddOn('Blizzard_CatalogShop')")
        .expect("LoadAddOn('Blizzard_CatalogShop') should return");
    assert!(
        loaded,
        "Blizzard_CatalogShop should load successfully: reason={reason:?}"
    );

    let calls: String = env
        .eval("return table.concat(__catalog_shop_nil_model_scene_calls or {}, '\\n---\\n')")
        .expect("nil model scene call log should stringify");
    assert!(
        calls.is_empty(),
        "CatalogShop should not request nil model scene ids:\n{calls}"
    );
}
}

#[cfg(feature = "client-retail")]
fn supply_section_product(env: &WowLuaEnv, id: i32, name: &str) {
    let mut state = env.state().borrow_mut();
    let catalog = &mut state.catalog_shop_products;
    let mut product = catalog_product_record();
    product.catalog_shop_product_id = f64::from(id);
    product.name = name.into();
    catalog.products.insert(id, product);
    catalog.displays.insert(id, catalog_display_record());
    catalog.sections.insert(
        (101, 8),
        CatalogShopSectionInfo {
            id: 8.0,
            display_name: "Current selection".into(),
            product_ids: vec![id],
            parent_catalog_shop_category_info_id: Some(101.0),
            ..Default::default()
        },
    );
}

#[cfg(feature = "client-retail")]
#[test]
fn catalog_shop_section_replaces_visible_product_cards() {
    let env = load_full_game_ui();
    crate::common::store_catalog_fixture::publish_featured_catalog(&env);
    for (id, name) in [(7201, "Spring bundle"), (7202, "Autumn bundle")] {
        supply_section_product(&env, id, name);
        env.exec("C_AddOns.LoadAddOn('Blizzard_CatalogShop'); CatalogShopFrame:Show(); CatalogShopFrame:OnCategorySelected(101)").unwrap();
        env.exec(&format!(r#"
            local function contains(frame)
                if not frame:IsVisible() then return false end
                for _, region in ipairs({{frame:GetRegions()}}) do
                    if region:IsObjectType('FontString') and region:IsVisible() and region:GetText()=={name:?} then return true end
                end
                for _, child in ipairs({{frame:GetChildren()}}) do if contains(child) then return true end end
                return false
            end
            assert(contains(CatalogShopFrame.ProductContainerFrame), 'missing visible catalog card '..{name:?})
        "#)).unwrap();
    }
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn supply_catalog_navigation(env: &WowLuaEnv) {
    use wow_ui_sim::c_api::c_catalog_shop_products::CatalogShopCategoryInfo;
    let mut sim = env.state().borrow_mut();
    let catalog = &mut sim.catalog_shop_products;
    catalog.categories = vec![CatalogShopCategoryInfo {
        id: 501,
        display_name: "Supplied featured".into(),
        link_tag: "featured".into(),
        available: true,
        ..Default::default()
    }];
    catalog.sections.insert(
        (501, 1),
        CatalogShopSectionInfo {
            id: 1.0,
            display_name: "Supplied items".into(),
            product_ids: vec![2003],
            parent_catalog_shop_category_info_id: Some(501.0),
            ..Default::default()
        },
    );
    catalog.products.insert(2003, catalog_product_record());
    catalog.displays.insert(2003, catalog_display_record());
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
const CATALOG_SHOP_FILTER_CASE: &str = r#"
    CatalogShopFrame:Show()
    CatalogShopFrame:OnCategorySelected(501)
    local container = CatalogShopFrame.ProductContainerFrame
    local scroll = container.ProductsScrollBoxContainer.ScrollBox
    local function product()
        return scroll:GetDataProvider():FindElementDataByPredicate(function(data)
            return data.elementType == CatalogShopConstants.ScrollViewElementType.Product
        end)
    end
    assert(container.ProductsHeader.ProductName:GetText() == 'Supplied featured')
    assert(not container.NoSearchResults:IsShown())
    assert(product().name == 'Apprentice Rider Bundle')
    CatalogShopFrame.HeaderFrame.SearchBox:SetText('not a supplied item')
    CatalogShopFrame:OnCategorySelected(501)
    assert(container.NoSearchResults:IsShown())
    assert(product() == nil)
"#;

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn original_catalog_shop_uses_supplied_navigation_and_empty_search() {
    let env = load_full_game_ui();
    supply_catalog_navigation(&env);
    env.exec(CATALOG_SHOP_FILTER_CASE).unwrap();
}

#[cfg(feature = "client-retail")]
#[test]
fn shipped_bundle_details_display_children() {
    let env = load_full_game_ui();
    env.state().borrow_mut().populate_shipped_scenario();
    env.exec(SHIPPED_BUNDLE_DETAILS).unwrap();
    {
        let mut state = env.state().borrow_mut();
        let catalog = &mut state.catalog_shop_products;
        catalog
            .bundle_children
            .get_mut(&2003)
            .unwrap()
            .retain(|child| child.display_order == 1.0);
        let product = catalog.products.get_mut(&2003).unwrap();
        product.bundle_children_size = 1.0;
        product.num_bundle_detail_cards = 1.0;
    }
    env.exec("CheckShippedBundleDetails(1, 'Brown Horse', nil)")
        .unwrap();
}

#[cfg(feature = "client-retail")]
const SHIPPED_BUNDLE_DETAILS: &str = r#"
    C_AddOns.LoadAddOn('Blizzard_CatalogShop')
    CatalogShopFrame:Show()
    function CheckShippedBundleDetails(count, first, second)
        local product = CatalogShopUtil.GetProductInfo(2003)
        local kind = string.format(CATALOG_SHOP_TYPE_BUNDLE, count)
        assert(CatalogShopUtil.GetTypeText(product) == kind)
        local details = CatalogShopFrame.ProductDetailsContainerFrame
        details:Show()
        details:UpdateProductInfo(product)
        local provider = details.DetailsProductContainerFrame.ProductsScrollBoxContainer.ScrollBox:GetDataProvider()
        assert(provider:GetSize() == count, tostring(provider:GetSize()))
        local names = {}
        provider:ForEach(function(row) names[#names + 1] = row.name end)
        assert(names[1] == first and names[2] == second)
    end
    CheckShippedBundleDetails(2, 'Brown Horse', 'Swift Palomino')
"#;

#[cfg(feature = "client-retail")]
#[test]
fn catalog_shop_details_apply_price_and_notice_state() {
    let env = load_full_game_ui();
    env.state().borrow_mut().populate_shipped_scenario();
    env.exec("C_AddOns.LoadAddOn('Blizzard_CatalogShop'); CatalogShopFrame:Show()")
        .unwrap();
    for (price, pending, discount) in [
        ("10", false, true),
        ("25", true, true),
        ("40", false, false),
    ] {
        let mut product = env.state().borrow().catalog_shop_products.products[&2003].clone();
        product.price = price.into();
        product.has_pending_orders = pending;
        product.is_dynamically_discounted = discount;
        env.state()
            .borrow_mut()
            .catalog_shop_products
            .products
            .insert(2003, product);
        env.exec(&format!(r#"
            local details = CatalogShopFrame.CatalogShopDetailsFrame
            details:SetDetailsFrameProductInfo(CatalogShopUtil.GetProductInfo(2003))
            local buttons = details.ButtonContainer
            assert(buttons.PurchaseButton:GetText() == {price:?}, tostring(buttons.PurchaseButton:GetText()))
            assert(buttons.PendingPurchasesText:IsShown() == {pending})
            assert(buttons.DynamicBundleDiscountText:IsShown() == {discount})
        "#, discount = discount && !pending)).unwrap();
    }
}

/// The simulator has no payment service: a purchase is refused, reports have no results, and the
/// shop answers a balance request after the call.
#[cfg(not(feature = "client-wrath"))]
#[test]
fn the_shop_answers_a_balance_request_and_refuses_a_purchase() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        answers = {}
        local listener = CreateFrame("Frame")
        listener:RegisterEvent("CATALOG_SHOP_VIRTUAL_CURRENCY_BALANCE_UPDATE")
        listener:RegisterEvent("CATALOG_SHOP_VIRTUAL_CURRENCY_BALANCE_UPDATE_FAILURE")
        listener:SetScript("OnEvent", function(_, ...) answers[#answers + 1] = {...} end)
        local shop = C_CatalogShop
        shop.RefreshVirtualCurrencyBalance("XVV")
        shop.RefreshVirtualCurrencyBalance("other")
        assert(#answers == 0, "the shop answers later")
        assert(shop.PurchaseProduct(91001) == false)
        local results = select('#', shop.ProductDisplayedTelemetry(1, 2, 91001))
            + select('#', shop.ProductSelectedTelemetry(1, 2, 91001, false))
            + select('#', shop.OnLegalDisclaimerClicked(91001))
            + select('#', shop.OnLegalPersonalizedOptOutClicked())
            + select('#', shop.CloseCatalogShopInteraction())
        assert(results == 0)
        assert(not pcall(shop.ProductDisplayedTelemetry, 1, 2))
        "#,
    )
    .unwrap();
    env.process_timers().unwrap();
    env.exec(
        r#"
        assert(#answers == 2)
        assert(answers[1][1] == "CATALOG_SHOP_VIRTUAL_CURRENCY_BALANCE_UPDATE")
        assert(answers[1][2] == "XVV" and answers[1][3] == "0")
        assert(answers[2][1] == "CATALOG_SHOP_VIRTUAL_CURRENCY_BALANCE_UPDATE_FAILURE")
        assert(answers[2][2] == "other")
        "#,
    )
    .unwrap();
}

#[cfg(classic_client_api)]
#[test]
fn a_classic_shop_has_no_products() {
    WowLuaEnv::new()
        .unwrap()
        .exec(
            r#"
            local shop = C_CatalogShop
            assert(shop.IsShop2Enabled() == false)
            assert(#shop.GetNewProducts() == 0 and shop.HasNewProducts() == false)
            assert(#shop.GetProductIDsForCategory(1) == 0)
            assert(shop.GetProductInfo(20031) == nil)
            assert(shop.GetFirstCategoryByProductID(20031) == nil)
            assert(shop.IsProductIncludedInAnyBundle(20031) == false)
            assert(shop.GetProductAvailabilityTimeRemainingSecs(20031) == nil)
            "#,
        )
        .unwrap();
}

#[cfg(not(feature = "client-wrath"))]
#[test]
fn a_category_lists_the_products_of_its_sections() {
    let env = WowLuaEnv::new().unwrap();
    let category: i32 = env
        .eval("return Constants.HousingCatalogConsts.HOUSING_CATALOG_ALL_CATEGORY_ID")
        .unwrap();
    {
        let mut sim = env.state().borrow_mut();
        let catalog = &mut sim.catalog_shop_products;
        for id in [91001, 91003] {
            let product = CatalogShopProductInfo {
                catalog_shop_product_id: f64::from(id),
                ..Default::default()
            };
            catalog.products.insert(id, product);
        }
        let section = CatalogShopSectionInfo {
            id: 1.0,
            product_ids: vec![91003, 91001],
            ..Default::default()
        };
        catalog.sections.insert((category, 1), section);
    }
    env.exec(
        r#"
        local ids = C_CatalogShop.GetProductIDsForCategory(
            Constants.HousingCatalogConsts.HOUSING_CATALOG_ALL_CATEGORY_ID)
        assert(#ids == 2 and ids[1] == 91003 and ids[2] == 91001)
        "#,
    )
    .unwrap();
}
