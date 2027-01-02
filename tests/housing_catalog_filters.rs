//! The filters of the housing catalog, used through the stock dashboard and storage panel.
#![cfg(any(feature = "client-retail", feature = "client-ptr"))]

use crate::common;
use wow_ui_sim::lua_api::WowLuaEnv;

/// Supplies entries and opens the stock catalog. `supply(id, name, fields)` adds one decor entry.
const OPEN_CATALOG: &str = r##"
    function supply(id, name, fields, entryType)
        local values = { totalNumStored = 0, totalNumPlaced = 0, remainingRedeemable = 0,
            numStored = 0, destroyableInstanceCount = 0, iconTexture = 134414, placementCost = 1,
            firstAcquisitionBonus = 0, canCustomize = false, isUniqueTrophy = false,
            isAllowedIndoors = true }
        for key, value in pairs(fields) do values[key] = value end
        local parts = { ('"recordID":%d,"entryType":%d,"name":"%s","sourceText":"Fixture"')
            :format(id, entryType or Enum.HousingCatalogEntryType.Decor, name) }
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
    -- The sort of the searcher, and the marks of "Date Added" and "Alphabetical" in the menu.
    function markedSort()
        local dropdown = catalog.Filters.FilterDropdown
        dropdown:OpenMenu()
        local menu = dropdown:GetMenuDescription()
        local date = find(menu, HOUSING_CHEST_SORT_TYPE_DATE_ADDED):IsSelected()
        local name = find(menu, HOUSING_CHEST_SORT_TYPE_ALPHABETICAL):IsSelected()
        dropdown:CloseMenu()
        return strjoin(' ', tostringall(catalog.catalogSearcher:GetSortType(), date, name))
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
    // The search box reports its text in the next frame.
    env.fire_on_update(0.1).unwrap();
    env.process_timers().unwrap();
    env.eval("return listedSet()").unwrap()
}

#[test]
fn stock_location_filter_selects_indoor_and_outdoor_entries() {
    let env = open_catalog(
        "supply(1, 'Inside', { isAllowedIndoors = true })
         supply(2, 'Outside', { isAllowedIndoors = false, isAllowedOutdoors = true })
         supply(3, 'Anywhere', { isAllowedIndoors = true, isAllowedOutdoors = true })
         supply(4, 'Nowhere', { isAllowedIndoors = false })",
    );
    let all = "Anywhere,Inside,Outside";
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
    let stored: f64 = env
        .eval("return catalog.catalogSearcher:GetSearchCount()")
        .unwrap();
    assert_eq!(
        stored, 3.0,
        "two stored and one unredeemed, not the placed one"
    );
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
        supply(1, 'Full', { isAllowedOutdoors = true, size = 66,
            quality = 3, categoryIDs = '[5,6]', subcategoryIDs = '[51]',
            dataTagsByID = '{"8":"Wood","40":"Elven"}' })
        supply(2, 'Plain', { isAllowedIndoors = false })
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

fn supply_seating_category(env: &WowLuaEnv) {
    use wow_ui_sim::c_api::c_housing::catalog::{
        HousingCatalogCategoryRecord, HousingCatalogSubcategoryRecord,
    };
    let modes = vec![1, 2];
    let mut state = env.state().borrow_mut();
    let catalog = &mut state.housing.catalog;
    let category = |order_index, name: &str, subcategory_ids| HousingCatalogCategoryRecord {
        order_index,
        name: Some(name.into()),
        icon: None,
        subcategory_ids,
        any_stored_entries: true,
        editor_mode_contexts: modes.clone(),
    };
    catalog
        .categories
        .insert(5, category(1, "Seating", vec![51, 52]));
    catalog
        .categories
        .insert(6, category(2, "Lighting", vec![]));
    for (id, name) in [(51, "Chairs"), (52, "Benches")] {
        catalog.subcategories.insert(
            id,
            HousingCatalogSubcategoryRecord {
                order_index: id,
                parent_category_id: 5,
                name: Some(name.into()),
                icon: None,
                any_stored_entries: true,
                editor_mode_contexts: modes.clone(),
            },
        );
    }
}

fn open_furnished_catalog() -> WowLuaEnv {
    let env = common::panel_fixtures::setup_env();
    supply_seating_category(&env);
    env.exec(OPEN_CATALOG).unwrap();
    env.exec(
        r#"
        A_Admin.SetHousingCatalogFilterGroups([=[[
            {"groupID":31,"groupName":"Material","tags":[
                {"tagID":8,"tagName":"Wood","orderIndex":1,"anyAssociatedEntries":true},
                {"tagID":9,"tagName":"Stone","orderIndex":2,"anyAssociatedEntries":true},
                {"tagID":-33,"tagName":"Other material","orderIndex":3,"anyAssociatedEntries":true}]},
            {"groupID":32,"groupName":"Style","tags":[
                {"tagID":40,"tagName":"Elven","orderIndex":1,"anyAssociatedEntries":true},
                {"tagID":41,"tagName":"Orcish","orderIndex":2,"anyAssociatedEntries":true},
                {"tagID":-33,"tagName":"Other style","orderIndex":3,"anyAssociatedEntries":true}]}]]=])
        supply(1, 'Elegant Chair', { categoryIDs = '[5]', subcategoryIDs = '[51]',
            dataTagsByID = '{"8":"Wood","40":"Elven"}' })
        supply(2, 'Stone Bench', { categoryIDs = '[5]', subcategoryIDs = '[52]',
            dataTagsByID = '{"9":"Stone","41":"Orcish"}' })
        supply(3, 'Lamp', { categoryIDs = '[6]', dataTagsByID = '{"9":"Stone","40":"Elven"}' })
        supply(4, 'Plain', {})
        openCatalog()
        function clickCategory(id)
            local frame = assert(catalog.Categories.categoryFramesByID[id], 'no category ' .. id)
            frame:Click()
        end
        function clickSubcategory(id)
            for frame in catalog.Categories.subcategoryPool:EnumerateActive() do
                if frame.ID == id then return frame:Click() end
            end
            error('no subcategory ' .. id)
        end
        function search(text)
            catalog.SearchBox:SetFocus()
            catalog.SearchBox:SetText(text)
        end
        "#,
    )
    .unwrap();
    env.process_timers().unwrap();
    env
}

const ALL_FURNITURE: &str = "Elegant Chair,Lamp,Plain,Stone Bench";

#[test]
fn stock_category_list_selects_the_entries_of_a_category() {
    let env = open_furnished_catalog();
    assert_eq!(listed_after(&env, ""), ALL_FURNITURE);
    assert_eq!(listed_after(&env, "clickCategory(6)"), "Lamp");
}

#[test]
fn stock_subcategory_list_selects_the_entries_of_a_subcategory() {
    let env = open_furnished_catalog();
    let seating = listed_after(&env, "clickCategory(5)");
    assert_eq!(seating, "Elegant Chair,Stone Bench");
    assert_eq!(listed_after(&env, "clickSubcategory(52)"), "Stone Bench");
}

#[test]
fn stock_search_box_selects_by_name_category_and_tag() {
    let env = open_furnished_catalog();
    for (text, expected) in [
        ("elegant", "Elegant Chair"),
        ("seating", "Elegant Chair,Stone Bench"),
        ("benches", "Stone Bench"),
        ("stone", "Lamp,Stone Bench"),
        ("gant ch", "Elegant Chair"),
        ("chair elegant", "Elegant Chair"),
        ("\"chair elegant\"", ""),
        ("stone -bench", "Lamp"),
        ("seating -stone | lamp", "Elegant Chair,Lamp"),
        ("fixture", ""),
        ("nothing", ""),
        ("", ALL_FURNITURE),
    ] {
        let listed = listed_after(&env, &format!("search('{text}')"));
        assert_eq!(listed, expected, "{text}");
    }
}

#[test]
fn stock_tag_filter_selects_entries_with_an_active_tag_of_each_group() {
    let env = open_furnished_catalog();
    let without_wood = listed_after(&env, "press('Wood', 'Material')");
    assert_eq!(without_wood, "Lamp,Plain,Stone Bench");
    let tagged = listed_after(&env, "press('Other material', 'Material')");
    assert_eq!(tagged, "Lamp,Stone Bench");
    assert_eq!(listed_after(&env, "press('Orcish', 'Style')"), "Lamp");
    // A group without an active tag does not restrict.
    let elven_or_plain = listed_after(&env, "press('Stone', 'Material')");
    assert_eq!(elven_or_plain, "Elegant Chair,Lamp,Plain");
    assert_eq!(
        listed_after(&env, "press(CHECK_ALL, 'Style')"),
        ALL_FURNITURE
    );
}

#[test]
fn stock_catalog_lists_only_the_base_variant() {
    use wow_ui_sim::c_api::c_housing::catalog::{
        HousingCatalogEntryVariantID, HousingCatalogVariantRecord,
    };
    let env = open_catalog("supply(1, 'Chair', {})");
    let entry_type = env
        .eval("return Enum.HousingCatalogEntryType.Decor")
        .unwrap();
    env.state().borrow_mut().housing.catalog.variants.insert(
        HousingCatalogEntryVariantID {
            record_id: 1,
            entry_type,
            variant_identifier: 77,
        },
        HousingCatalogVariantRecord {
            num_stored: 1,
            destroyable_instance_count: 1,
            dye_slots: Vec::new(),
        },
    );
    assert_eq!(
        listed_after(&env, "catalog.catalogSearcher:RunSearch()"),
        "Chair"
    );
    let variants = listed_after(&env, "catalog.catalogSearcher:SetBaseVariantOnly(false)");
    assert_eq!(variants, "Chair,Chair");
}

#[test]
fn stock_sort_menu_orders_the_entries() {
    let env = open_catalog(
        "supply(1, 'forge', {})
         supply(2, 'Zither', {})
         supply(3, 'Anvil', {})",
    );
    let order_after = |code: &str| {
        listed_after(&env, code);
        env.eval::<String>("return table.concat(listed(), ',')")
            .unwrap()
    };
    let alphabetical = "Anvil,forge,Zither";
    let by_date = "forge,Zither,Anvil";
    assert_eq!(order_after(""), by_date);
    let marked = || -> String { env.eval("return markedSort()").unwrap() };
    assert_eq!(marked(), "0 true false");
    let sorted = order_after("press(HOUSING_CHEST_SORT_TYPE_ALPHABETICAL)");
    assert_eq!(sorted, alphabetical);
    assert_eq!(marked(), "1 false true");
    let again = order_after("press(HOUSING_CHEST_SORT_TYPE_DATE_ADDED)");
    assert_eq!(again, by_date);
}

#[test]
fn rooms_come_first_and_are_stored_by_their_total() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(OPEN_CATALOG).unwrap();
    env.exec(
        "local room = Enum.HousingCatalogEntryType.Room
         supply(1, 'Zither', { numStored = 1 })
         supply(2, 'Total only', { totalNumStored = 1 })
         supply(3, 'Hall', { totalNumStored = 1 }, room)
         supply(4, 'Attic', { numStored = 1 }, room)
         searcher = C_HousingCatalog.CreateCatalogSearcher()
         function names()
             local names = {}
             for _, id in ipairs(searcher:GetCatalogSearchResults()) do
                 names[#names + 1] = C_HousingCatalog.GetCatalogEntryInfo(id).name
             end
             return table.concat(names, ',')
         end",
    )
    .unwrap();
    let names_after = |code: &str| -> String {
        env.exec(code).unwrap();
        env.process_timers().unwrap();
        env.eval("return names()").unwrap()
    };
    assert_eq!(
        names_after("searcher:RunSearch()"),
        "Hall,Attic,Zither,Total only"
    );
    assert_eq!(
        names_after("searcher:SetStoredOnly(true) searcher:RunSearch()"),
        "Hall,Zither"
    );
}
