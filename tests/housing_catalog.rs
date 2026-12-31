use wow_ui_sim::lua_api::WowLuaEnv;

const HOUSING_CART_SIZE_LIMIT_SCRIPT: &str = r#"
    local getCartSizeLimit = C_HousingCatalog.GetCartSizeLimit
    if type(getCartSizeLimit) ~= "function" then
        return "not_callable"
    end

    local returnCount, cartSizeLimit = select('#', getCartSizeLimit()), getCartSizeLimit()
    if returnCount ~= 1 or type(cartSizeLimit) ~= "number" then
        return "wrong_return_shape"
    end

    if cartSizeLimit ~= 20 then
        return "wrong_value:" .. tostring(cartSizeLimit)
    end

    return "ok"
"#;

const HOUSING_PREVIEW_CART_SCRIPT: &str = r#"
    local previewGUID = "Preview-Decor-1001"

    if C_HousingCatalog.IsPreviewCartItemShown(previewGUID) ~= false then
        return "unknown_preview_should_be_hidden"
    end

    C_HousingCatalog.SetPreviewCartItemShown(previewGUID, true)
    if C_HousingCatalog.IsPreviewCartItemShown(previewGUID) ~= true then
        return "preview_true_not_reflected"
    end

    C_HousingCatalog.SetPreviewCartItemShown(previewGUID, false)
    if C_HousingCatalog.IsPreviewCartItemShown(previewGUID) ~= false then
        return "preview_false_not_reflected"
    end

    return "ok"
"#;

#[cfg(not(modern_retail_api))]
const HOUSING_CATALOG_SCRIPT: &str = r#"
    local featured = C_HousingCatalog.GetFeaturedSmallProducts()
    if #featured ~= 2 then
        return "wrong_featured_count:" .. tostring(#featured)
    end

    if featured[1].entryID ~= 1001 or featured[1].productID ~= 91001 then
        return "wrong_first_featured_product"
    end

    local marketInfo = C_HousingCatalog.GetMarketInfoForDecor(1001)
    if marketInfo.isInCart ~= false or marketInfo.cartCount ~= 0 or marketInfo.wasViewedInStore ~= false then
        return "wrong_initial_market_info"
    end

    if C_HousingCatalog.HousingMarketActionAddToCart(1001) ~= true then
        return "add_to_cart_failed"
    end

    marketInfo = C_HousingCatalog.GetMarketInfoForDecor(1001)
    if marketInfo.isInCart ~= true or marketInfo.cartCount ~= 1 then
        return "add_to_cart_not_reflected"
    end

    if C_HousingCatalog.HousingMarketActionViewInStore(1001) ~= true then
        return "view_in_store_failed"
    end

    marketInfo = C_HousingCatalog.GetMarketInfoForDecor(1001)
    if marketInfo.wasViewedInStore ~= true then
        return "view_in_store_not_reflected"
    end

    if C_HousingCatalog.HousingMarketActionRemoveFromCart(1001) ~= true then
        return "remove_from_cart_failed"
    end

    marketInfo = C_HousingCatalog.GetMarketInfoForDecor(1001)
    if marketInfo.isInCart ~= false or marketInfo.cartCount ~= 0 then
        return "remove_from_cart_not_reflected"
    end

    C_HousingCatalog.HousingMarketActionAddToCart(1001)
    C_HousingCatalog.HousingMarketActionAddToCart(1002)
    C_HousingCatalog.HousingMarketActionClearCart()

    local firstAfterClear = C_HousingCatalog.GetMarketInfoForDecor(1001)
    local secondAfterClear = C_HousingCatalog.GetMarketInfoForDecor(1002)
    if firstAfterClear.isInCart ~= false or secondAfterClear.isInCart ~= false then
        return "clear_cart_not_reflected"
    end

    local bundle = C_HousingCatalog.GetBundleInfo(5001)
    if not bundle or bundle.wasViewed ~= false or #bundle.entryIDs ~= 2 then
        return "wrong_initial_bundle_info"
    end

    if type(bundle.canPreview) ~= "boolean" or bundle.canPreview ~= true then
        return "wrong_bundle_can_preview"
    end

    if C_HousingCatalog.HousingMarketActionViewBundle(5001) ~= true then
        return "view_bundle_failed"
    end

    bundle = C_HousingCatalog.GetBundleInfo(5001)
    if bundle.wasViewed ~= true then
        return "view_bundle_not_reflected"
    end

    return "ok"
"#;

// This surface was unconditional before native ownership; no profile removal.
#[test]
fn housing_catalog_empty_surface_remains_registered() {
    let env = env();
    env.exec(
        r#"
        local id = {recordID = 1001, entryType = 1, variantIdentifier = 1}
        assert(C_HousingCatalog.GetCatalogEntryInfo(id) == nil)
        assert(C_HousingCatalog.GetCatalogEntryVariantInfo(id) == nil)
        assert(#C_HousingCatalog.GetAllVariantInfosForEntry(id) == 0)
        local searcher = C_HousingCatalog.CreateCatalogSearcher()
        searcher:SetStoredOnly(true)
        assert(searcher:IsStoredOnlyActive())
        searcher:ToggleStoredOnly()
        assert(searcher:IsStoredOnlyActive() == false)
        searcher:ToggleBaseVariantOnly()
        assert(searcher:IsBaseVariantOnlyActive() == true)
        searcher:SetSearchText('retained parameter')
        assert(searcher:GetSearchText() == 'retained parameter')
        searcher:SetAutoUpdateOnParamChanges(false)
        local callbacks = 0
        searcher:SetResultsUpdatedCallback(function()
            callbacks = callbacks + 1
            assert(not searcher:IsSearchInProgress())
            assert(#searcher:GetAllSearchItems() == 0)
            assert(#searcher:GetCatalogSearchResults() == 0)
        end)
        searcher:RunSearch()
        assert(callbacks == 1)
        assert(#searcher:GetAllSearchItems() == 0)
        assert(#searcher:GetCatalogSearchResults() == 0)
    "#,
    )
    .unwrap();
}

// Both pins contain the source, but the cart TOC allows only standard game mode.
#[cfg(feature = "client-retail")]
#[test]
fn original_market_cart_uses_distinct_preview_visibility() {
    let ui = wow_ui_sim::client_profile::blizzard_ui_addons_dir_under(std::path::Path::new(env!(
        "WOW_UI_SIM_TEST_SOURCE_ROOT"
    )));
    let (env, loaded) = crate::common::blizzard_addon_harness::build_blizzard_addon_closure_env(
        &ui,
        &[
            "Blizzard_SharedXML",
            "Blizzard_StaticPopup",
            "Blizzard_HousingMarketCart",
        ],
        &[],
    );
    assert!(
        loaded
            .iter()
            .any(|name| name == "Blizzard_HousingMarketCart")
    );
    env.state()
        .borrow_mut()
        .housing
        .catalog
        .shown_preview_guids
        .insert("Preview-Decor-1001".into());
    env.exec(ORIGINAL_CART_PREVIEW_SCRIPT).unwrap();
    let sim = env.state().borrow();
    assert!(
        !sim.housing
            .catalog
            .shown_preview_guids
            .contains("Preview-Decor-1001")
    );
    assert!(
        sim.housing
            .catalog
            .shown_preview_guids
            .contains("Preview-Decor-1002")
    );
}

#[cfg(feature = "client-retail")]
const ORIGINAL_CART_PREVIEW_SCRIPT: &str = r#"
    local selection = {}
    function selection:Select(button) button.selected = true end
    function selection:Deselect(button) button.selected = false end
    function selection:ToggleSelect(button) button.selected = not button.selected end
    function selection:IsElementDataSelected(data) return data.button.selected end
    local cart = { selectionBehavior = selection }
    local initializer = HousingMarketCartFrameMixin.GetElementInitInfoFunc(cart)
    local function init(guid)
        local button = {
            InitItem = function(self, data) data.button = self end,
            SetSelection = function(self, value) self.displayedSelection = value end,
            SetScript = function(self, _, callback) self.click = callback end,
        }
        local data = { decorGUID = guid }
        local _, initialize = initializer(data)
        initialize(button, data)
        return button
    end
    local first, second = init('Preview-Decor-1001'), init('Preview-Decor-1002')
    assert(first.displayedSelection and not second.displayedSelection)
    first.click(first)
    second.click(second)
    assert(not first.displayedSelection and second.displayedSelection)
    assert(not init('Preview-Decor-1001').displayedSelection)
    assert(init('Preview-Decor-1002').displayedSelection)
"#;

fn env() -> WowLuaEnv {
    WowLuaEnv::new().expect("Failed to create Lua environment")
}

#[test]
fn housing_catalog_cart_size_limit_returns_seeded_limit() {
    let env = env();
    let result: String = env
        .eval(HOUSING_CART_SIZE_LIMIT_SCRIPT)
        .expect("seeded C_HousingCatalog cart size limit should be queryable");
    assert_eq!(result, "ok");
}

#[test]
fn housing_preview_cart_state_round_trips() {
    let env = env();
    let result: String = env
        .eval(HOUSING_PREVIEW_CART_SCRIPT)
        .expect("seeded C_HousingCatalog preview cart state should be queryable");
    assert_eq!(result, "ok");
}

#[cfg(not(modern_retail_api))]
#[test]
fn housing_catalog_storefront_and_market_methods_use_seeded_state() {
    let env = env();
    let result: String = env
        .eval(HOUSING_CATALOG_SCRIPT)
        .expect("seeded C_HousingCatalog methods should be queryable");
    assert_eq!(result, "ok");
}

#[cfg(modern_retail_api)]
#[test]
fn the_market_starts_without_products() {
    env()
        .exec(
            r#"
        assert(#C_HousingCatalog.GetFeaturedSmallProducts() == 0)
        assert(#C_HousingCatalog.GetFeaturedBundles() == 0)
        assert(not C_HousingCatalog.HasFeaturedEntries())
        assert(select('#', C_HousingCatalog.GetMarketInfoForDecor(1001)) == 1)
        assert(C_HousingCatalog.GetMarketInfoForDecor(1001) == nil)
        "#,
        )
        .unwrap();
}

#[cfg(modern_retail_api)]
#[test]
fn the_market_answers_the_supplied_products() {
    let env = env();
    crate::common::housing_market::supply_chair_and_lamp(&env);
    env.exec(
        r#"
        local catalog = C_HousingCatalog
        local chair, lamp = unpack(catalog.GetFeaturedSmallProducts())
        assert(chair.productID == 91001 and chair.price == 100)
        assert(chair.originalPrice == nil and chair.canPreview == true)
        local id = chair.entryVariantID
        assert(id.recordID == 1001 and id.variantIdentifier == 1)
        assert(id.entryType == Enum.HousingCatalogEntryType.Decor)
        assert(lamp.productID == 91003 and lamp.originalPrice == 150 and lamp.canPreview == false)

        local info = catalog.GetMarketInfoForDecor(1002)
        assert(info.productID == 91003 and info.price == 125)
        assert(#info.bundleIDs == 1 and info.bundleIDs[1] == 5001)
        assert(catalog.GetMarketInfoForDecor(7) == nil)
        assert(catalog.GetBundleInfo(5001).decorEntries[2].decorID == 1002)
        assert(catalog.HasFeaturedEntries())

        assert(select('#', catalog.HousingMarketActionAddToCart(91001, true)) == 0)
        assert(select('#', catalog.HousingMarketActionViewInStore(91001)) == 0)
        assert(select('#', catalog.HousingMarketActionRemoveFromCart(91001)) == 0)
        assert(select('#', catalog.HousingMarketActionClearCart()) == 0)
        assert(select('#', catalog.RequestHousingMarketInfoRefresh()) == 0)
        assert(select('#', catalog.RequestHousingMarketRefundInfo()) == 0)
        assert(pcall(catalog.HousingMarketActionAddToCart, 91001, "any value"))
        assert(not pcall(catalog.HousingMarketActionAddToCart, 91001))
        assert(not pcall(catalog.HousingMarketActionViewInStore))

        local repeated = [=[{"products":[{"productID":1,"decorID":1,"price":1},
            {"productID":1,"decorID":2,"price":1}]}]=]
        assert(not pcall(A_Admin.SetHousingMarketProducts, repeated))
        assert(#catalog.GetFeaturedSmallProducts() == 2)
        A_Admin.SetHousingMarketProducts('{}')
        assert(#catalog.GetFeaturedSmallProducts() == 0 and catalog.GetBundleInfo(5001) == nil)
        "#,
    )
    .unwrap();
}

/// Clean-room answer 570.
#[cfg(modern_retail_api)]
#[test]
fn a_tainted_caller_cannot_report_a_market_action() {
    env()
        .exec(
            r#"
        local reports = {}
        local listener = CreateFrame("Frame")
        listener:RegisterEvent("ADDON_ACTION_FORBIDDEN")
        listener:SetScript("OnEvent", function(_, _, addon, name)
            reports[#reports + 1] = addon .. "|" .. name
        end)
        local function addon()
            for _, action in ipairs({ "AddToCart", "ClearCart", "RemoveFromCart", "ViewInStore" }) do
                local report = C_HousingCatalog["HousingMarketAction" .. action]
                assert(select('#', report()) == 0, "refused before the arguments are read")
            end
        end
        debug.setobjecttaint(addon, "MarketFixture")
        addon()
        assert(#reports == 4)
        for _, report in ipairs(reports) do
            assert(report == "MarketFixture|report()")
        end
        "#,
        )
        .unwrap();
}
