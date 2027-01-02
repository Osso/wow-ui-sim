use wow_ui_sim::lua_api::WowLuaEnv;

#[cfg(modern_retail_api)]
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
        callbacks = 0
        searcher:SetResultsUpdatedCallback(function()
            callbacks = callbacks + 1
            assert(not searcher:IsSearchInProgress())
            assert(#searcher:GetAllSearchItems() == 0)
            assert(#searcher:GetCatalogSearchResults() == 0)
        end)
        searcher:RunSearch()
        assert(callbacks == 0, 'the search starts after the call')
    "#,
    )
    .unwrap();
    env.process_timers().unwrap();
    env.exec("assert(callbacks == 1)").unwrap();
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

#[cfg(modern_retail_api)]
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

#[cfg(not(feature = "client-wrath"))]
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

/// Entry 1 can be dyed, entry 2 gives house experience, entry 3 neither. Entries 1 and 3 have
/// tag 8, entries 2 and 3 have tag 9.
#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
const SUPPLY_FILTER_FIXTURE: &str = r##"
    A_Admin.SetHousingCatalogFilterGroups([=[[{"groupID":31,"groupName":"Group 31","tags":[
        {"tagID":8,"tagName":"Fixture tag","orderIndex":1,"anyAssociatedEntries":true},
        {"tagID":9,"tagName":"Other tag","orderIndex":2,"anyAssociatedEntries":true}]}]]=])
    local tags = {'"8":"Fixture tag"', '"9":"Other tag"', '"8":"Fixture tag","9":"Other tag"'}
    for id, values in ipairs({{true, 0}, {false, 10}, {false, 0}}) do
        A_Admin.SetHousingCatalogBaseEntry(string.format([=[{
            "recordID":%d,"entryType":%d,"name":"Entry %d","isUniqueTrophy":false,
            "totalNumStored":1,"totalNumPlaced":0,"remainingRedeemable":0,
            "numStored":1,"destroyableInstanceCount":1,
            "iconTexture":134414,"placementCost":1,"firstAcquisitionBonus":%d,
            "sourceText":"Fixture","canCustomize":%s,"isAllowedIndoors":true,"dataTagsByID":{%s}
        }]=], id, Enum.HousingCatalogEntryType.Decor, id, values[2], tostring(values[1]), tags[id]))
    end
    searcher = C_HousingCatalog.CreateCatalogSearcher()
    searches = 0
    searcher:SetResultsUpdatedCallback(function() searches = searches + 1 end)
    -- The record IDs of the results, then the number of searches since the last call.
    function results()
        local ids = {}
        for _, id in ipairs(searcher:GetCatalogSearchResults()) do ids[#ids + 1] = id.recordID end
        table.sort(ids)
        local text = table.concat(ids, ',') .. '|' .. searches
        searches = 0
        return text
    end
"##;

/// Run the code, then the update loop once. Returns the results before and after the loop.
#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
fn results_around_update(env: &WowLuaEnv, code: &str) -> (String, String) {
    env.exec(code).unwrap();
    let before = env.eval("return results()").unwrap();
    env.process_timers().unwrap();
    (before, env.eval("return results()").unwrap())
}

#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
fn pair(before: &str, after: &str) -> (String, String) {
    (before.into(), after.into())
}

/// Clean-room answer 676.
#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn each_searcher_toggle_inverts_only_its_own_flag() {
    let env = env();
    env.exec(SUPPLY_FILTER_FIXTURE).unwrap();
    env.exec(
        r#"
        local names = { 'AllowedIndoors', 'AllowedOutdoors', 'Collected', 'Uncollected',
            'CustomizableOnly', 'FirstAcquisitionBonusOnly', 'StoredOnly', 'BaseVariantOnly' }
        local function flags()
            local all = {}
            for index, name in ipairs(names) do all[index] = searcher['Is' .. name .. 'Active']() end
            return all
        end
        for index, name in ipairs(names) do
            for _ = 1, 2 do
                local expected = flags()
                expected[index] = not expected[index]
                assert(select('#', searcher['Toggle' .. name](searcher)) == 0)
                for other, value in ipairs(flags()) do assert(value == expected[other], name) end
            end
        end
        searcher:ToggleCollected()
        searcher:ToggleUncollected()
        assert(not searcher:IsCollectedActive() and not searcher:IsUncollectedActive())

        assert(searcher:GetFilterTagStatus(31, 8) and searcher:GetFilterTagStatus(31, 9))
        assert(select('#', searcher:ToggleFilterTag(31, 8)) == 0)
        assert(not searcher:GetFilterTagStatus(31, 8) and searcher:GetFilterTagStatus(31, 9))
        searcher:SetAllInFilterTagGroup(31, false)
        assert(not searcher:GetFilterTagStatus(31, 9))
        searcher:SetAllInFilterTagGroup(31, true)
        assert(searcher:GetFilterTagStatus(31, 8) and searcher:GetFilterTagStatus(31, 9))
        for _, unknown in ipairs({ { 31, 77 }, { 99, 8 } }) do
            searcher:ToggleFilterTag(unpack(unknown))
            assert(searcher:GetFilterTagStatus(unpack(unknown)) == false)
        end
        "#,
    )
    .unwrap();
}

/// Clean-room answer 676: a toggle always marks the result dirty, a setter only on a change.
#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn a_searcher_change_searches_in_the_update_loop() {
    let env = env();
    env.exec(SUPPLY_FILTER_FIXTURE).unwrap();
    let run = |code: &str| results_around_update(&env, code);
    // Without auto-update a change waits for a request or for auto-update.
    assert_eq!(
        run("searcher:ToggleCustomizableOnly()"),
        pair("|0", "|0"),
        "a new searcher has no result before its first search"
    );
    assert_eq!(run("searcher:RunSearch()"), pair("|0", "1|1"));
    assert_eq!(
        run("searcher:SetCustomizableOnly(false)"),
        pair("1|0", "1|0")
    );
    assert_eq!(
        run("searcher:SetAutoUpdateOnParamChanges(true)"),
        pair("1|0", "1,2,3|1")
    );
    // With auto-update several changes give one search.
    assert_eq!(
        run("searcher:ToggleFirstAcquisitionBonusOnly() searcher:SetSearchText('entry')"),
        pair("1,2,3|0", "2|1")
    );
    assert_eq!(
        run("searcher:SetFirstAcquisitionBonusOnly(true)"),
        pair("2|0", "2|0")
    );
    assert_eq!(
        run("searcher:ToggleStoredOnly() searcher:ToggleStoredOnly()"),
        pair("2|0", "2|1")
    );
    assert_eq!(run("searcher:ToggleFilterTag(31, 77)"), pair("2|0", "2|0"));
    assert_eq!(run("searcher:ToggleFilterTag(31, 8)"), pair("2|0", "2|1"));
    env.exec("assert(searcher:GetNumSearchItems() == 3)")
        .unwrap();
}

#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn original_filter_menu_toggles_the_searcher() {
    let ui = wow_ui_sim::client_profile::blizzard_ui_addons_dir_under(std::path::Path::new(env!(
        "WOW_UI_SIM_TEST_SOURCE_ROOT"
    )));
    let (env, _) = crate::common::blizzard_addon_harness::build_blizzard_addon_closure_env(
        &ui,
        &["Blizzard_SharedXML", "Blizzard_HousingTemplates"],
        &[],
    );
    env.exec(SUPPLY_FILTER_FIXTURE).unwrap();
    env.exec(OPEN_ORIGINAL_FILTER_MENU).unwrap();
    env.process_timers().unwrap();
    env.exec("searches = 0").unwrap();
    for (entry, getter, filtered) in [
        (
            "HOUSING_CATALOG_FILTERS_DYEABLE",
            "IsCustomizableOnlyActive()",
            "1|1",
        ),
        (
            "HOUSING_CATALOG_FILTERS_FIRST_ACQUISITION",
            "IsFirstAcquisitionBonusOnlyActive()",
            "2|1",
        ),
        ("'Fixture tag'", "GetFilterTagStatus(31, 8)", "2,3|1"),
    ] {
        let press = format!("press({entry})");
        let state = format!("return searcher:{getter}");
        let initial: bool = env.eval(&state).unwrap();
        assert_eq!(
            results_around_update(&env, &press),
            pair("1,2,3|0", filtered)
        );
        assert_eq!(env.eval::<bool>(&state).unwrap(), !initial, "{entry}");
        assert_eq!(results_around_update(&env, &press).1, "1,2,3|1");
        assert_eq!(env.eval::<bool>(&state).unwrap(), initial, "{entry}");
    }
}

#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
const OPEN_ORIGINAL_FILTER_MENU: &str = r#"
    local filters = CreateFrame('Frame', nil, UIParent, 'HousingCatalogFiltersTemplate')
    filters:SetPoint('CENTER')
    filters:Initialize(searcher)
    filters:SetCollectionFiltersAvailable(true)
    searcher:SetAutoUpdateOnParamChanges(true)
    searcher:RunSearch()
    local function find(parent, text)
        for _, row in parent:EnumerateElementDescriptions() do
            if MenuUtil.GetElementText(row) == text then return row end
            local nested = find(row, text)
            if nested then return nested end
        end
    end
    function press(text)
        local dropdown = filters.FilterDropdown
        dropdown:OpenMenu()
        assert(dropdown:IsMenuOpen(), 'the original menu is open')
        local row = assert(find(dropdown:GetMenuDescription(), text), 'no menu entry ' .. text)
        local selected = row:IsSelected()
        row:Pick(MenuInputContext.MouseButton, 'LeftButton')
        assert(row:IsSelected() ~= selected, 'the check mark follows ' .. text)
        dropdown:CloseMenu()
    end
"#;
