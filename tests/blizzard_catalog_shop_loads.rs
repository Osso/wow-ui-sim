#![cfg(feature = "client-retail")]
use crate::common::blizzard_ui_dir;

use wow_ui_sim::loader::{discover_blizzard_addons_for_screen, load_addon};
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
        load_addon(&env.loader_env(), toc_path)
            .unwrap_or_else(|err| panic!("[load {name}] FAILED: {err}"));
    }

    crate::common::load_startup_bootstraps(&env);
    env.apply_post_load_workarounds();
    fire_startup_events_for_screen(&env, ScreenKind::Game);
    env
}

fn assert_catalog_shop_loaded(env: &WowLuaEnv) {
    let (loaded, finished): (bool, bool) = env
        .eval("return C_AddOns.IsAddOnLoaded('Blizzard_CatalogShop')")
        .expect("Catalog Shop load state query should succeed");
    assert!(loaded, "Blizzard_CatalogShop should load during startup");
    assert!(finished, "Blizzard_CatalogShop startup load should finish");
}

prefork_full_ui_case! {
fn blizzard_catalog_shop_loads_without_errors(env: &WowLuaEnv) {
    assert_catalog_shop_loaded(&env);

    let load_errors: Vec<String> = env.state().borrow().lua_errors.clone();
    assert!(
        load_errors.is_empty(),
        "Blizzard_CatalogShop emitted Lua errors during startup:\n  {}",
        load_errors.join("\n  ")
    );

    let frame_present: bool = env
        .eval(
            "local frame = _G.CatalogShopFrame \
             or (__secureenv and rawget(__secureenv, 'CatalogShopFrame')); \
             return frame ~= nil",
        )
        .expect("frame query should succeed");
    assert!(
        frame_present,
        "CatalogShopFrame should be defined after load"
    );

    let mixin_present: bool = env
        .eval(
            "local mixin = _G.CatalogShopMixin \
             or (__secureenv and rawget(__secureenv, 'CatalogShopMixin')); \
             return type(mixin) == 'table'",
        )
        .expect("mixin query should succeed");
    assert!(
        mixin_present,
        "CatalogShopMixin should be defined after load"
    );
}
}

#[test]
#[cfg(feature = "optional-tests")]
fn catalog_shop_main_inbound_drives_game_menu_after_normal_startup() {
    test_timeout! {
        let env = load_full_game_ui();
        assert_catalog_shop_loaded(&env);
        env.set_server_mirrored_cvar("shop2Enabled", "1")
            .expect("Shop2 should be enabled for this fixture");

        let (owner_is_original, was_shown): (bool, bool) = env
            .eval(
                r#"
                local info = debug.getinfo(CatalogShopInboundInterface.SetShown, "S")
                local ownerIsOriginal = info ~= nil
                    and info.source:find("Blizzard_CatalogShop_Inbound.lua", 1, true) ~= nil

                GameMenuFrame:Show()
                local shopButton
                for button in GameMenuFrame.buttonPool:EnumerateActive() do
                    if button:GetText() == BLIZZARD_STORE then
                        shopButton = button
                        break
                    end
                end
                assert(shopButton, "GameMenu must expose its store button")

                local onClick = shopButton:GetScript("OnClick")
                assert(type(onClick) == "function", "store button must have an OnClick handler")
                onClick(shopButton, "LeftButton", false)
                local wasShown = CatalogShopInboundInterface.IsShown()
                assert(wasShown, "store click must show CatalogShop")

                CatalogShopInboundInterface.SetShown(false, G_GameMenuFrameContextKey)
                assert(not CatalogShopInboundInterface.IsShown(), "store close must hide CatalogShop")
                return ownerIsOriginal, wasShown
                "#,
            )
            .expect("GameMenu should reach the selected CatalogShop inbound owner");

        assert!(owner_is_original);
        assert!(was_shown);
    }
}

prefork_full_ui_case! {
fn catalog_shop_host_sections_refresh_without_errors(env: &WowLuaEnv) {
    assert_catalog_shop_loaded(&env);
    {
        let mut state = env.state().borrow_mut();
        state.lua_errors.clear();
        state.catalog_shop_products.sections.insert(
            (101, 8),
            wow_ui_sim::c_api::c_catalog_shop_products::CatalogShopSectionInfo {
                id: 8.0,
                display_name: "Host recommendations".into(),
                parent_catalog_shop_category_info_id: Some(101.0),
                scroll_grid_size: Some(4.0),
                should_show_recommendation_opt_out_disclaimer: true,
                ..Default::default()
            },
        );
    }
    env.exec(r#"
        CatalogShopFrame:Show()
        CatalogShopFrame:OnCategorySelected(101)
        local container = CatalogShopFrame.ProductContainerFrame
        assert(#container.sectionData == 1)
        assert(container.sectionData[1].ID == 8)
        assert(container.sectionData[1].sectionDisplayName == 'Host recommendations')
        assert(type(container.ProductsScrollBoxContainer.ScrollBox:GetDataProvider()) == 'table')
    "#).expect("cached catalog should consume host sections");
    env.state().borrow_mut().catalog_shop_products.sections.remove(&(101, 8));
    env.exec(r#"
        CatalogShopFrame:OnCategorySelected(101)
        local container = CatalogShopFrame.ProductContainerFrame
        assert(#container.sectionData == 0)
        assert(type(container.ProductsScrollBoxContainer.ScrollBox:GetDataProvider()) == 'table')
        CatalogShopFrame:Hide()
    "#).expect("cached catalog should refresh after host section removal");
    assert!(env.state().borrow().lua_errors.is_empty(), "host section refresh emitted Lua errors");
}
}

prefork_full_ui_case! {
fn catalog_shop_show_and_hide_run_without_errors(env: &WowLuaEnv) {
    assert_catalog_shop_loaded(&env);

    {
        let mut state = env.state().borrow_mut();
        state.lua_errors.clear();
        state.lua_error_records.clear();
        state.lua_error_counts.clear();
    }

    env.exec(
        "local frame = _G.CatalogShopFrame \
         or (__secureenv and rawget(__secureenv, 'CatalogShopFrame')); \
         frame:Show()",
    )
    .expect("CatalogShopFrame Show should run");
    // The shop answers with its products after the call that opens it.
    env.process_timers().expect("the events of the opened shop");

    let (view_present, provider_type): (bool, String) = env
        .eval(
            "local frame = _G.CatalogShopFrame \
             or (__secureenv and rawget(__secureenv, 'CatalogShopFrame')); \
             local scrollBox = frame.ProductContainerFrame.ProductsScrollBoxContainer.ScrollBox; \
             return scrollBox:GetView() ~= nil, type(scrollBox:GetDataProvider())",
        )
        .expect("Catalog Shop product ScrollBox should be queryable");
    assert!(view_present, "product ScrollBox should have a view");
    assert_eq!(
        provider_type, "table",
        "product ScrollBox should have a provider"
    );

    env.exec(
        "local frame = _G.CatalogShopFrame \
         or (__secureenv and rawget(__secureenv, 'CatalogShopFrame')); \
         frame:Hide()",
    )
    .expect("CatalogShopFrame Hide should run");

    let known_numeric_layout_error = "expected number, got nil at argument 1";
    let unexpected_errors: Vec<String> = env
        .state()
        .borrow()
        .lua_errors
        .iter()
        .filter(|message| !message.contains(known_numeric_layout_error))
        .cloned()
        .collect();
    assert!(
        unexpected_errors.is_empty(),
        "CatalogShopFrame Show/Hide emitted unexpected Lua errors:\n  {}",
        unexpected_errors.join("\n  ")
    );
}
}

fn supply_shop_navigation(env: &WowLuaEnv) {
    use wow_ui_sim::c_api::c_catalog_shop_products::{
        CatalogShopProductDisplayInfo, CatalogShopProductInfo,
    };
    let mut sim = env.state().borrow_mut();
    let catalog = &mut sim.catalog_shop_products;
    catalog.sections.clear();
    for id in [9101, 9102] {
        catalog.products.insert(
            id,
            CatalogShopProductInfo {
                catalog_shop_product_id: f64::from(id),
                name: format!("Product {id}"),
                ..Default::default()
            },
        );
        catalog
            .displays
            .insert(id, CatalogShopProductDisplayInfo::default());
    }
    supply_shop_sections(catalog);
    supply_shop_category_and_bundle(catalog);
}

fn supply_shop_sections(
    catalog: &mut wow_ui_sim::c_api::c_catalog_shop_products::CatalogShopProducts,
) {
    use wow_ui_sim::c_api::c_catalog_shop_products::CatalogShopSectionInfo;
    for (category, product_ids) in [(18, vec![9102, 9101]), (101, vec![9101])] {
        catalog.sections.insert(
            (category, 9),
            CatalogShopSectionInfo {
                id: 9.0,
                product_ids,
                ..Default::default()
            },
        );
    }
}

fn supply_shop_category_and_bundle(
    catalog: &mut wow_ui_sim::c_api::c_catalog_shop_products::CatalogShopProducts,
) {
    use wow_ui_sim::c_api::c_catalog_shop_products::CatalogShopBundleChildInfo;
    catalog.categories.retain(|category| category.id != 18);
    catalog.categories.push(
        wow_ui_sim::c_api::c_catalog_shop_products::CatalogShopCategoryInfo {
            id: 18,
            link_tag: "second-category".into(),
            available: true,
            ..Default::default()
        },
    );
    catalog.bundle_children.insert(
        9103,
        vec![CatalogShopBundleChildInfo {
            child_product_id: 9101.0,
            display_order: 1.0,
            quantity_in_bundle: 2.0,
        }],
    );
}

prefork_full_ui_case! {
fn catalog_shop_original_navigation_and_sort(env: &WowLuaEnv) {
    assert_catalog_shop_loaded(env);
    supply_shop_navigation(env);
    env.exec(NAVIGATION_CASE).unwrap();
}
}

const NAVIGATION_CASE: &str = r#"
    local frame = CatalogShopFrame
    local receiver = {}
    for _, row in ipairs({{9101, 'featured'}, {9102, 'second-category'}}) do
        receiver.linkProductID = row[1]
        frame.SetCatalogShopLinkTagForLinkProduct(receiver)
        assert(receiver.linkTag == row[2], tostring(receiver.linkTag))
    end
    local container = frame.ProductContainerFrame
    container.categoryID = 18
    container.sectionData = {{ID = 9, productIDs = {9101, 9102}}}
    local provider = container.getDataProviderFunc()
    local ids = {}
    for _, item in provider:Enumerate() do table.insert(ids, item.catalogShopProductID) end
    assert(#ids == 2 and ids[1] == 9102 and ids[2] == 9101)
    A_Admin.SetCatalogShopObservations('{"availabilitySeconds":{"9102":0,"9101":240}}')
    provider = container.getDataProviderFunc()
    ids = {}
    for _, item in provider:Enumerate() do table.insert(ids, item.catalogShopProductID) end
    assert(#ids == 1 and ids[1] == 9101)
    local tooltip = CreateFrame('GameTooltip', 'CatalogLaneBundleTooltip', UIParent, 'GameTooltipTemplate')
    tooltip:SetOwner(UIParent, 'ANCHOR_NONE')
    local item = {AddTooltipPrice = function() end}
    for _, id in ipairs({9101, 9102}) do
        tooltip:ClearLines()
        item.elementData = {productID = id}
        HousingMarketSmallProductDisplayMixin.AddTooltipLines(item, tooltip)
        assert((tooltip:NumLines() > 0) == (id == 9101))
    end
"#;

prefork_full_ui_case! {
fn catalog_shop_original_failure_and_refund_consumer(env: &WowLuaEnv) {
    assert_catalog_shop_loaded(env);
    env.exec(REFUND_CASE).unwrap();
}
}

const REFUND_CASE: &str = r#"
    local receiver = {OnError=function(self, err, show, raw) self.err, self.show, self.raw = err, show, raw end}
    for _, raw in ipairs({731, 918}) do
        local err = raw == 731 and 1 or 2
        A_Admin.SetCatalogShopObservations(('{"failure":{"errorResultEnum":%d,"errorResultRaw":%d}}'):format(err, raw))
        CatalogShopFrame.OnEvent_CatalogShop(receiver, 'CATALOG_SHOP_RESULT_ERROR')
        assert(receiver.err == err and receiver.raw == raw and receiver.show == true)
    end
    A_Admin.SetCatalogShopObservations('{"refundableDecors":[{"productId":9101,"decorGuid":"Decor-1-000000000001","timeRemainingSeconds":3600,"name":"Chair","price":"12"},{"productId":9102,"decorGuid":"Decor-1-000000000002","timeRemainingSeconds":7200,"name":"Lamp","price":"28"}]}')
    local text = {SetText = function(self, value) self.text = value end}
    local refund = {RefundTextFrame={RefundText=text}, Hide=function(self) self.shown=false end, Show=function(self) self.shown=true end}
    local previousText
    local refundMixin = rawget(__secureenv, "ProductRefundContainerMixin")
    for _, id in ipairs({9101,9102,9999}) do
        refund.productID=id
        refundMixin.UpdateState(refund)
        assert(refund.shown == (id ~= 9999))
        if refund.shown then
            assert(text.text and text.text ~= previousText)
            previousText = text.text
            refund.UpdateTimer:Cancel()
        end
    end
"#;

prefork_full_ui_case! {
fn catalog_shop_original_mount_visual_consumer(env: &WowLuaEnv) {
    assert_catalog_shop_loaded(env);
    env.exec(MOUNT_CASE).unwrap();
}
}

const MOUNT_CASE: &str = r#"
    A_Admin.SetCatalogShopObservations('{"spellVisuals":{"81":{"animId":17,"spellVisualKitId":231},"82":{"animId":29,"spellVisualKitId":432}}}')
    local actor = {SetModelByCreatureDisplayID=function() return true end, SetAnimationBlendOperation=function() end, SetAnimation=function() end}
    local scene = {GetActorByTag=function() return actor end}
    function scene:AttachPlayerToMount(mount, anim, _, _, visual)
        assert(mount == actor)
        self.anim, self.visual = anim, visual
    end
    for _, row in ipairs({{81,17,231},{82,29,432}}) do
        CatalogShopUtil.SetupModelSceneForMounts(scene, 1, {creatureDisplayInfoID=42, spellVisualID=row[1]})
        assert(scene.anim == row[2] and scene.visual == row[3])
    end
"#;

prefork_full_ui_case! {
fn catalog_shop_original_top_up_consumers(env: &WowLuaEnv) {
    assert_catalog_shop_loaded(env);
    env.exec(r#"assert(C_AddOns.LoadAddOn('Blizzard_HousingMarketCart'))"#).unwrap();
    env.exec(TOP_UP_CASE).unwrap();
}
}

const TOP_UP_CASE: &str = r#"
    local topup = _G.CatalogShopTopUpFrame or rawget(__secureenv, "CatalogShopTopUpFrame")
    local cart = CreateFromMixins(HousingMarketCartFrameMixin)
    cart.eventNamespace = 'CatalogLaneCart'
    function cart:GetParent() return UIParent end
    cart:SetupDataManager()
    local vc = {GetParent = function() return UIParent end}
    for _, row in ipairs({{10,50,81,true},{40,140,82,false}}) do
        local warning = tostring(row[4])
        A_Admin.SetCatalogShopObservations(('{"balances":{"XVV":"%d"},"currencyOffers":[{"productId":81,"currencyCode":"XVV","amount":60},{"productId":82,"currencyCode":"XVV","amount":120}],"showHousingWarning":%s}'):format(row[1],warning))
        CatalogShopFrame.CatalogShopVCFrame.OpenTopUpFlow(vc)
        assert(topup.currentBalance == row[1])
        assert(topup.TopUpProductContainerFrame.HousingWarningText:IsShown() == row[4])
        topup:Hide()
        assert(cart:GetCartCurrencyInfo() == row[1])
        cart.CartDataManager.PurchaseCartCallback({{productID=9101,price=row[2]}})
        assert(topup.suggestedTopUpProduct == row[3] and topup.desiredQuantity == row[2])
        topup:Hide()
    end
"#;
