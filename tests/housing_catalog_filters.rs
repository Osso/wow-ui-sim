//! The filters of the housing catalog, used through the stock dashboard and storage panel.
#![cfg(any(feature = "client-retail", feature = "client-ptr"))]

use crate::common;
use wow_ui_sim::lua_api::WowLuaEnv;

/// Supplies entries and opens the stock catalog. `supply(id, name, fields)` adds one entry.
const OPEN_CATALOG: &str = r##"
    function supply(id, name, fields)
        local values = { totalNumStored = 0, totalNumPlaced = 0, remainingRedeemable = 0,
            numStored = 0, destroyableInstanceCount = 0, iconTexture = 134414, placementCost = 1,
            firstAcquisitionBonus = 0, canCustomize = false, isUniqueTrophy = false }
        for key, value in pairs(fields) do values[key] = value end
        local parts = { ('"recordID":%d,"entryType":%d,"name":"%s","sourceText":"Fixture"')
            :format(id, Enum.HousingCatalogEntryType.Decor, name) }
        for key, value in pairs(values) do
            parts[#parts + 1] = ('"%s":%s'):format(key, tostring(value))
        end
        A_Admin.SetHousingCatalogBaseEntry('{' .. table.concat(parts, ',') .. '}')
    end
    function openCatalog()
        assert(C_AddOns.LoadAddOn("Blizzard_HousingTutorials"))
        assert(C_AddOns.LoadAddOn("Blizzard_HousingDashboard"))
        ShowUIPanel(HousingDashboardFrame)
        EventRegistry:TriggerEvent("HousingDashboard.OpenToCatalogFrame")
        catalog = HousingDashboardFrame.CatalogContent
        assert(catalog:IsVisible(), 'the stock catalog is open')
    end
    -- The names in the stock list, in its order.
    function listed(panel)
        local names = {}
        local scrollBox = (panel or catalog).OptionsContainer.ScrollBox
        -- The stock window removes the data provider of an empty list.
        if not scrollBox:HasDataProvider() then return names end
        scrollBox:ForEachElementData(function(data)
            if data.entryVariantID then
                names[#names + 1] = C_HousingCatalog.GetCatalogEntryInfo(data.entryVariantID).name
            end
        end)
        return names
    end
    function listedSet(panel)
        local names = listed(panel)
        table.sort(names)
        return table.concat(names, ',')
    end
    local function find(parent, text)
        for _, row in parent:EnumerateElementDescriptions() do
            if MenuUtil.GetElementText(row) == text then return row end
            local nested = find(row, text)
            if nested then return nested end
        end
    end
    -- Activates one entry of the stock filter menu, in the submenu if there is one.
    function press(text, submenu)
        local dropdown = catalog.Filters.FilterDropdown
        dropdown:OpenMenu()
        local parent = dropdown:GetMenuDescription()
        if submenu then parent = assert(find(parent, submenu), 'no submenu ' .. submenu) end
        local row = assert(find(parent, text), 'no menu entry ' .. text)
        row:Pick(MenuInputContext.MouseButton, 'LeftButton')
        dropdown:CloseMenu()
    end
"##;

fn open_catalog(supply: &str) -> WowLuaEnv {
    let env = common::panel_fixtures::setup_env();
    env.exec(OPEN_CATALOG).unwrap();
    env.exec(supply).unwrap();
    env.exec("openCatalog()").unwrap();
    env.process_timers().unwrap();
    env
}

/// The listed names after the code and one update loop.
fn listed_after(env: &WowLuaEnv, code: &str) -> String {
    env.exec(code).unwrap();
    env.process_timers().unwrap();
    env.eval("return listedSet()").unwrap()
}

#[test]
fn stock_location_filter_selects_indoor_and_outdoor_entries() {
    let env = open_catalog(
        "supply(1, 'Inside', { isAllowedIndoors = true })
         supply(2, 'Outside', { isAllowedOutdoors = true })
         supply(3, 'Anywhere', { isAllowedIndoors = true, isAllowedOutdoors = true })
         supply(4, 'Unknown', {})",
    );
    let all = "Anywhere,Inside,Outside,Unknown";
    assert_eq!(listed_after(&env, ""), all);
    let indoors = listed_after(&env, "press(HOUSING_CATALOG_FILTERS_INDOORS)");
    assert_eq!(indoors, "Anywhere,Inside");
    let outdoors = listed_after(&env, "press(HOUSING_CATALOG_FILTERS_OUTDOORS)");
    assert_eq!(outdoors, "Anywhere,Outside");
    assert_eq!(
        listed_after(
            &env,
            "press(HOUSING_CATALOG_FILTERS_LOCATION_BOTH, HOUSING_CATALOG_FILTERS_LOCATION_LABEL)"
        ),
        all
    );
}

const SUPPLY_OWNERSHIP: &str = "
    supply(1, 'Stored', { totalNumStored = 2, numStored = 2 })
    supply(2, 'Placed', { totalNumPlaced = 1 })
    supply(3, 'Redeemable', { remainingRedeemable = 1 })
    supply(4, 'Missing', {})";

#[test]
fn stock_collection_filter_selects_owned_entries() {
    let env = open_catalog(SUPPLY_OWNERSHIP);
    let all = "Missing,Placed,Redeemable,Stored";
    assert_eq!(listed_after(&env, ""), all);
    let collected = listed_after(&env, "press(HOUSING_CATALOG_FILTERS_COLLECTED)");
    assert_eq!(collected, "Placed,Redeemable,Stored");
    let uncollected = listed_after(&env, "press(HOUSING_CATALOG_FILTERS_UNCOLLECTED)");
    assert_eq!(uncollected, "Missing");
    assert_eq!(
        listed_after(
            &env,
            "press(HOUSING_CATALOG_FILTERS_COLLECTION_BOTH, HOUSING_CATALOG_FILTERS_COLLECTION_LABEL)"
        ),
        all
    );
    let neither = "catalog.catalogSearcher:SetCollected(false) \
                   catalog.catalogSearcher:SetUncollected(false)";
    assert_eq!(listed_after(&env, neither), "");
}

#[test]
fn stock_storage_panel_lists_only_stored_entries() {
    let env = common::panel_fixtures::setup_env();
    env.exec(OPEN_CATALOG).unwrap();
    env.exec(SUPPLY_OWNERSHIP).unwrap();
    env.exec(
        "for _, addon in ipairs({ 'Blizzard_HousingEventHandler', 'Blizzard_SavedSets', 'Blizzard_HousingTutorials', 'Blizzard_HouseEditor' }) do
             assert(C_AddOns.LoadAddOn(addon), addon)
         end
         HouseEditorFrame:Show()
         storage = HouseEditorFrame.StoragePanel
         storage:Show()
         assert(storage:IsVisible() and storage.catalogSearcher:IsStoredOnlyActive())",
    )
    .unwrap();
    env.process_timers().unwrap();
    let listed: String = env.eval("return listedSet(storage)").unwrap();
    assert_eq!(listed, "Redeemable,Stored");
}

#[test]
fn entry_info_has_the_supplied_filter_data() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(OPEN_CATALOG).unwrap();
    env.exec(
        r#"
        supply(1, 'Full', { isAllowedIndoors = true, isAllowedOutdoors = true, size = 66,
            quality = 3, categoryIDs = '[5,6]', subcategoryIDs = '[51]',
            dataTagsByID = '{"8":"Wood","40":"Elven"}' })
        supply(2, 'Plain', {})
        local function info(id)
            return C_HousingCatalog.GetCatalogEntryInfo(
                { recordID = id, entryType = Enum.HousingCatalogEntryType.Decor })
        end
        local full, plain = info(1), info(2)
        assert(full.isAllowedIndoors and full.isAllowedOutdoors)
        assert(full.size == 66 and full.quality == 3)
        assert(#full.categoryIDs == 2 and full.categoryIDs[2] == 6 and full.subcategoryIDs[1] == 51)
        assert(full.dataTagsByID[8] == 'Wood' and full.dataTagsByID[40] == 'Elven')
        assert(plain.isAllowedIndoors == false and plain.isAllowedOutdoors == false)
        assert(plain.size == 0 and plain.quality == nil)
        assert(#plain.categoryIDs == 0 and #plain.subcategoryIDs == 0)
        assert(next(plain.dataTagsByID) == nil)
        "#,
    )
    .unwrap();
}
