//! Tests for transmog and heirloom collection APIs:
//! C_TransmogCollection, C_Transmog, TransmogUtil, C_Heirloom, C_TransmogSets.

#[path = "c_transmog_heirloom_api/heirloom.rs"]
mod heirloom;

use wow_ui_sim::lua_api::WowLuaEnv;

fn env() -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("Failed to create Lua environment");
    #[cfg(feature = "client-wowforever")]
    supply_head_looks(&env);
    env
}

/// The queries below read five head looks with the IDs 1 to 5. WoW Forever starts with the look
/// IDs of its table, so these tests supply the rows that the other clients start with.
#[cfg(feature = "client-wowforever")]
fn supply_head_looks(env: &WowLuaEnv) {
    let mut sim = env.state().borrow_mut();
    let looks = &mut sim.world.transmog_appearances;
    let head = looks.iter().find(|row| row.category_id == 1).cloned();
    let head = head.expect("head look");
    looks.retain(|row| row.category_id != 1);
    let rows = [
        (1, 31110, 1),
        (2, 34333, 1),
        (3, 44006, 2),
        (4, 77154, 1),
        (5, 99999, 4),
    ];
    looks.extend(rows.map(|(id, item_id, source_type)| {
        let mut look = head.clone();
        look.source_id = id;
        look.visual_id = id;
        look.item_id = item_id;
        look.source_type = source_type;
        look.is_collected = id != 5;
        look
    }));
}

#[cfg(feature = "client-wowforever")]
#[test]
fn forever_starts_with_armor_looks_of_its_own_tables() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local C = C_TransmogCollection
        for category = 1, 11 do
            local rows, collected = C.GetCategoryAppearances(category, nil), 0
            assert(#rows == 5, category .. ": " .. #rows)
            for _, row in ipairs(rows) do
                if row.isCollected then collected = collected + 1 end
            end
            assert(collected == 4, category .. ": " .. collected)
        end
        local head = C.GetSourceInfo(310946)
        assert(head.visualID == 133390 and head.itemID == 277048 and head.categoryID == 1)
        assert(head.name == "Azure Skyforged Helm", tostring(head.name))
        assert(C.GetAppearanceSourceInfo(310946).icon == 7737717)
        assert(C.GetSourceInfo(1) == nil)
        "#,
    )
    .unwrap();
}

// ============================================================================
// C_TransmogCollection
// ============================================================================

#[test]
fn test_transmog_collection_get_appearance_sources() {
    let env = env();
    // visual_id 1 is the first Head appearance in defaults
    let result: String = env
        .eval(
            r#"
            local sources = C_TransmogCollection.GetAppearanceSources(1)
            if #sources ~= 1 then return "count=" .. #sources end
            local s = sources[1]
            if s.sourceID ~= 1 then return "sourceID=" .. tostring(s.sourceID) end
            if s.visualID ~= 1 then return "visualID=" .. tostring(s.visualID) end
            if s.categoryID ~= 1 then return "categoryID=" .. tostring(s.categoryID) end
            if not s.isCollected then return "not collected" end
            return "ok"
            "#,
        )
        .unwrap();
    assert_eq!(result, "ok");
}

#[test]
fn test_transmog_collection_get_appearance_sources_empty() {
    let env = env();
    let count: i32 = env
        .eval("return #C_TransmogCollection.GetAppearanceSources(99999)")
        .unwrap();
    assert_eq!(count, 0);
}

#[test]
fn test_transmog_collection_get_source_info() {
    let env = env();
    // source_id 1 is the first Head appearance in defaults
    let (source_id, is_collected): (i32, bool) = env
        .eval(
            r#"
            local info = C_TransmogCollection.GetSourceInfo(1)
            return info.sourceID, info.isCollected
            "#,
        )
        .unwrap();
    assert_eq!(source_id, 1);
    assert!(is_collected);
}

#[test]
fn test_transmog_collection_player_has_transmog() {
    let env = env();
    let has: bool = env
        .eval("return C_TransmogCollection.PlayerHasTransmog(1, 0)")
        .unwrap();
    assert!(!has);
}

#[test]
fn test_transmog_collection_player_has_transmog_by_item_info() {
    let env = env();
    let has: bool = env
        .eval("return C_TransmogCollection.PlayerHasTransmogByItemInfo('item:1')")
        .unwrap();
    assert!(!has);
}

#[test]
fn test_transmog_collection_player_has_transmog_item_modified_appearance() {
    let env = env();
    let has: bool = env
        .eval("return C_TransmogCollection.PlayerHasTransmogItemModifiedAppearance(999999)")
        .unwrap();
    assert!(!has);
}

#[test]
fn player_has_transmog_follows_the_collected_rows() {
    env()
        .exec(
            r#"
            local C = C_TransmogCollection
            local seen = {}
            for id = 1, 5 do
                local row = C.GetSourceInfo(id)
                local function check(expected)
                    assert(C.PlayerHasTransmogItemModifiedAppearance(id) == expected, id)
                    assert(C.PlayerHasTransmog(row.itemID, row.itemModID) == expected, id)
                    assert(C.PlayerHasTransmogByItemInfo("item:" .. row.itemID) == expected, id)
                end
                check(row.isCollected)
                seen[row.isCollected] = true
                A_Admin.AddTransmog(id)
                check(true)
                A_Admin.RemoveTransmog(id)
                check(false)
                assert(not C.GetSourceInfo(id).isCollected)
            end
            assert(seen[true] and seen[false])
            "#,
        )
        .unwrap();
}

#[test]
fn test_transmog_add_then_has() {
    let env = env();
    env.exec("A_Admin.AddTransmog(42)").unwrap();
    let has: bool = env
        .eval("return C_TransmogCollection.PlayerHasTransmog(42, 0)")
        .unwrap();
    assert!(has, "Should have transmog after AddTransmog");
}

#[test]
fn test_transmog_add_then_has_by_item_info() {
    let env = env();
    env.exec("A_Admin.AddTransmog(99)").unwrap();
    let has: bool = env
        .eval("return C_TransmogCollection.PlayerHasTransmogByItemInfo('item:99:0')")
        .unwrap();
    assert!(has, "Should find transmog via item info link");
}

#[test]
fn test_transmog_add_then_has_modified_appearance() {
    let env = env();
    env.exec("A_Admin.AddTransmog(77)").unwrap();
    let has: bool = env
        .eval("return C_TransmogCollection.PlayerHasTransmogItemModifiedAppearance(77)")
        .unwrap();
    assert!(has, "Should find transmog via modified appearance ID");
}

#[test]
fn test_transmog_remove_then_not_has() {
    let env = env();
    env.exec("A_Admin.AddTransmog(42)").unwrap();
    env.exec("A_Admin.RemoveTransmog(42)").unwrap();
    let has: bool = env
        .eval("return C_TransmogCollection.PlayerHasTransmog(42, 0)")
        .unwrap();
    assert!(!has, "Should not have transmog after RemoveTransmog");
}

#[test]
fn test_admin_add_transmog_appearance() {
    let env = env();
    let result: String = env
        .eval(
            r#"
            local before = #C_TransmogCollection.GetCategoryAppearances(1, nil)
            A_Admin.AddTransmogAppearance(9999, 1, 77777)
            local after = #C_TransmogCollection.GetCategoryAppearances(1, nil)
            if after ~= before + 1 then return "count: " .. before .. " -> " .. after end
            local info = C_TransmogCollection.GetSourceInfo(9999)
            if info.sourceID ~= 9999 then return "sourceID=" .. tostring(info.sourceID) end
            if info.categoryID ~= 1 then return "categoryID=" .. tostring(info.categoryID) end
            if info.itemID ~= 77777 then return "itemID=" .. tostring(info.itemID) end
            if not info.isCollected then return "not collected" end
            return "ok"
            "#,
        )
        .unwrap();
    assert_eq!(result, "ok");
}

#[test]
fn test_transmog_uncollected_returns_false() {
    let env = env();
    env.exec("A_Admin.AddTransmog(42)").unwrap();
    let has: bool = env
        .eval("return C_TransmogCollection.PlayerHasTransmog(999, 0)")
        .unwrap();
    assert!(!has, "Different ID should not match");
}

#[test]
fn test_transmog_collection_get_item_info_resolves_item_appearance() {
    let env = env();
    env.exec("A_Admin.AddTransmogAppearance(9001, 4, 123456)")
        .unwrap();
    let result: String = env
        .eval(
            r##"
            local visual, source = C_TransmogCollection.GetItemInfo("|cffffffff|Hitem:123456::::|h[Test]|h|r")
            local info = C_TransmogCollection.GetSourceInfo(source)
            return string.format("%s:%d:%d|%d", tostring(visual == info.visualID), source,
                info.itemID, select("#", C_TransmogCollection.GetItemInfo(424242)))
            "##,
        )
        .unwrap();
    assert_eq!(result, "true:9001:123456|0");
}

#[test]
fn test_transmog_collection_get_num_transmog_sources() {
    let env = env();
    let count: i32 = env
        .eval("return C_TransmogCollection.GetNumTransmogSources()")
        .unwrap();
    assert_eq!(count, 7, "default source filter list has 7 source types");
}

#[test]
fn test_transmog_collection_filter_surface_supports_wardrobe_dropdowns() {
    let env = env();
    let result: String = env
        .eval(
            r#"
            if C_TransmogCollection.GetClassFilter() ~= 2 then return "class_filter" end
            if not C_TransmogCollection.GetCollectedShown() then return "collected" end
            if not C_TransmogCollection.GetUncollectedShown() then return "uncollected" end
            if C_TransmogCollection.GetAllFactionsShown() then return "factions" end
            if C_TransmogCollection.GetAllRacesShown() then return "races" end
            if not C_TransmogCollection.IsValidTransmogSource(1) then return "source_1" end
            if C_TransmogCollection.IsValidTransmogSource(99) then return "source_99" end
            if C_TransmogCollection.GetFilteredCategoryCollectedCount(1) ~= 4 then return "collected_count" end
            if C_TransmogCollection.GetFilteredCategoryTotal(1) ~= 5 then return "total_count" end
            local sources = C_TransmogCollection.GetValidAppearanceSourcesForClass(1, 2, 1, nil)
            if #sources ~= 1 then return "valid_sources=" .. #sources end
            if not sources[1].playerCanCollect then return "playerCanCollect" end
            return "ok"
            "#,
        )
        .unwrap();
    assert_eq!(result, "ok");
}

#[test]
fn test_transmog_collection_seeds_shirts_and_tabards() {
    let env = env();
    let counts = if cfg!(feature = "client-wowforever") {
        "SHIRTS, TABARDS = 5, 5"
    } else {
        "SHIRTS, TABARDS = 2, 1"
    };
    env.exec(counts).unwrap();
    let result: String = env
        .eval(
            r#"
            local shirtRows = C_TransmogCollection.GetCategoryAppearances(Enum.TransmogCollectionType.Shirt, nil)
            if #shirtRows ~= SHIRTS then return "shirts=" .. tostring(#shirtRows) end

            local tabardRows = C_TransmogCollection.GetCategoryAppearances(Enum.TransmogCollectionType.Tabard, nil)
            if #tabardRows ~= TABARDS then return "tabards=" .. tostring(#tabardRows) end

            return "ok"
            "#,
        )
        .unwrap();
    assert_eq!(result, "ok");
}

#[test]
fn test_transmog_collection_source_type_filter_changes_category_results() {
    let env = env();
    let result: String = env
        .eval(
            r#"
            if #C_TransmogCollection.GetCategoryAppearances(1, nil) ~= 5 then return "initial" end
            C_TransmogCollection.SetSourceTypeFilter(1, false)
            if C_TransmogCollection.IsUsingDefaultFilters() then return "still_default" end
            if C_TransmogCollection.IsSourceTypeFilterChecked(1) then return "source_1_checked" end
            local filtered = C_TransmogCollection.GetCategoryAppearances(1, nil)
            if #filtered ~= 2 then return "filtered_count=" .. #filtered end
            for _, appearance in ipairs(filtered) do
                if appearance.sourceType == 1 then return "source_1_present" end
            end
            C_TransmogCollection.SetDefaultFilters()
            if not C_TransmogCollection.IsUsingDefaultFilters() then return "not_default" end
            if #C_TransmogCollection.GetCategoryAppearances(1, nil) ~= 5 then return "restored" end
            return "ok"
            "#,
        )
        .unwrap();
    assert_eq!(result, "ok");
}

#[test]
fn test_transmog_collection_collected_filters_change_counts_and_results() {
    let env = env();
    let result: String = env
        .eval(
            r#"
            C_TransmogCollection.SetUncollectedShown(false)
            if C_TransmogCollection.GetUncollectedShown() then return "uncollected_still_shown" end
            if C_TransmogCollection.GetFilteredCategoryTotal(1) ~= 4 then return "collected_total" end
            if #C_TransmogCollection.GetCategoryAppearances(1, nil) ~= 4 then return "collected_rows" end
            C_TransmogCollection.SetCollectedShown(false)
            C_TransmogCollection.SetUncollectedShown(true)
            if C_TransmogCollection.GetCollectedShown() then return "collected_still_shown" end
            if C_TransmogCollection.GetFilteredCategoryTotal(1) ~= 1 then return "uncollected_total" end
            local rows = C_TransmogCollection.GetCategoryAppearances(1, nil)
            if #rows ~= 1 then return "uncollected_rows=" .. #rows end
            if rows[1].isCollected then return "row_collected" end
            return "ok"
            "#,
        )
        .unwrap();
    assert_eq!(result, "ok");
}

#[test]
fn test_transmog_collection_search_filters_category_results() {
    let env = env();
    let result: String = env
        .eval(
            r#"
            local searchType = Enum.TransmogSearchType.Items
            if not C_TransmogCollection.SetSearch(searchType, "99999") then return "not_finished" end
            if C_TransmogCollection.IsSearchInProgress(searchType) then return "in_progress" end
            if C_TransmogCollection.IsSearchDBLoading() then return "db_loading" end
            if C_TransmogCollection.SearchSize(searchType) ~= 1 then return "size" end
            if C_TransmogCollection.SearchProgress(searchType) ~= 1 then return "progress" end
            local rows = C_TransmogCollection.GetCategoryAppearances(1, nil)
            if #rows ~= 1 then return "rows=" .. #rows end
            if rows[1].itemID ~= 99999 then return "item=" .. tostring(rows[1].itemID) end
            C_TransmogCollection.ClearSearch(searchType)
            if #C_TransmogCollection.GetCategoryAppearances(1, nil) ~= 5 then return "cleared" end
            return "ok"
            "#,
        )
        .unwrap();
    assert_eq!(result, "ok");
}

#[test]
fn category_lists_one_row_for_each_look() {
    let env = env();
    // Item 99999 is the only uncollected head item; give it the look of the first.
    env.state()
        .borrow_mut()
        .world
        .transmog_appearances
        .iter_mut()
        .find(|row| row.item_id == 99999)
        .expect("uncollected head source")
        .visual_id = 1;
    env.exec(
        r#"
        local api = C_TransmogCollection
        assert(#api.GetAppearanceSources(1) == 2, 'both sources stay available')
        assert(#api.GetCategoryAppearances(1, nil) == 4, 'the shared look has one row')
        assert(api.GetFilteredCategoryTotal(1) == 4)
        assert(api.GetFilteredCategoryCollectedCount(1) == 4)

        api.SetSearch(Enum.TransmogSearchType.Items, '99999')
        local found = api.GetCategoryAppearances(1, nil)
        assert(#found == 1 and found[1].visualID == 1)
        assert(found[1].isCollected, 'the other source collected this look')
        api.ClearSearch(Enum.TransmogSearchType.Items)

        api.SetSearch(Enum.TransmogSearchType.BaseSets, '99999')
        assert(#api.GetCategoryAppearances(1, nil) == 4, 'a set search leaves the items')
        "#,
    )
    .unwrap();
}

#[test]
fn all_appearance_sources_are_the_source_ids_of_the_look() {
    let env = env();
    let (sources, unknown): (String, i32) = env
        .eval(
            "local all = C_TransmogCollection.GetAllAppearanceSources
            return table.concat(all(1), ','), #all(2147483647)",
        )
        .unwrap();
    assert_eq!((sources.as_str(), unknown), ("1", 0));
}

#[test]
fn test_transmog_collection_get_illusions_empty() {
    let env = env();
    let count: i32 = env
        .eval("return #C_TransmogCollection.GetIllusions()")
        .unwrap();
    assert_eq!(count, 0);
}

#[test]
fn test_transmog_collection_get_appearance_camera_id() {
    let env = env();
    let id: i32 = env
        .eval("return C_TransmogCollection.GetAppearanceCameraID(1)")
        .unwrap();
    assert_eq!(id, 0);
}

#[test]
fn test_transmog_collection_get_category_appearances() {
    let env = env();
    let result: String = env
        .eval(
            r#"
            local appearances = C_TransmogCollection.GetCategoryAppearances(1, nil)
            if #appearances ~= 5 then return "count=" .. #appearances end
            local a = appearances[1]
            if not a.visualID then return "no visualID" end
            if a.isCollected == nil then return "no isCollected" end
            if a.uiOrder ~= 1 then return "uiOrder=" .. tostring(a.uiOrder) end
            return "ok"
            "#,
        )
        .unwrap();
    assert_eq!(result, "ok");
}

#[test]
fn test_transmog_collection_get_category_appearances_empty() {
    let env = env();
    let count: i32 = env
        .eval("return #C_TransmogCollection.GetCategoryAppearances(99, nil)")
        .unwrap();
    assert_eq!(count, 0);
}

#[test]
fn test_transmog_collection_get_category_info_armor() {
    let env = env();
    let (name, is_weapon): (String, bool) = env
        .eval("return C_TransmogCollection.GetCategoryInfo(1)")
        .unwrap();
    assert_eq!(name, "Head");
    assert!(!is_weapon);
}

#[test]
fn test_transmog_collection_get_category_info_weapon() {
    let env = env();
    let result: String = env
        .eval(
            r#"
            local name, isWeapon, canEnchant, canMainHand, canOffHand = C_TransmogCollection.GetCategoryInfo(14)
            if name ~= "One-Handed Swords" then return "name=" .. tostring(name) end
            if not isWeapon then return "not weapon" end
            if not canEnchant then return "not enchantable" end
            if not canMainHand then return "not mainhand" end
            if not canOffHand then return "not offhand" end
            return "ok"
            "#,
        )
        .unwrap();
    assert_eq!(result, "ok");
}

#[test]
fn test_transmog_collection_get_category_info_shield() {
    let env = env();
    let result: String = env
        .eval(
            r#"
            local name, isWeapon, canEnchant, canMainHand, canOffHand = C_TransmogCollection.GetCategoryInfo(18)
            if not isWeapon then return "not weapon" end
            if canEnchant then return "enchantable" end
            if canMainHand then return "mainhand" end
            if not canOffHand then return "not offhand" end
            return "ok"
            "#,
        )
        .unwrap();
    assert_eq!(result, "ok");
}

#[test]
fn player_knows_exactly_the_collected_sources() {
    env()
        .exec(
            r#"
            local C = C_TransmogCollection
            local seen = {}
            for id = 1, 5 do
                local collected = C.GetSourceInfo(id).isCollected
                assert(C.PlayerKnowsSource(id) == collected, id)
                seen[collected] = true
            end
            assert(seen[true] and seen[false])
            A_Admin.RemoveTransmog(1)
            assert(C.PlayerKnowsSource(1) == false)
            assert(C.PlayerKnowsSource(999999) == false)
            "#,
        )
        .unwrap();
}

#[test]
fn test_transmog_collection_is_appearance_hidden_visual() {
    let env = env();
    let hidden: bool = env
        .eval("return C_TransmogCollection.IsAppearanceHiddenVisual(1)")
        .unwrap();
    assert!(!hidden);
}

#[test]
fn test_transmog_collection_is_source_type_filter_checked() {
    let env = env();
    let checked: bool = env
        .eval("return C_TransmogCollection.IsSourceTypeFilterChecked(1)")
        .unwrap();
    assert!(checked);
}

#[cfg(not(feature = "retail-12-0-0"))]
#[test]
#[cfg(not(modern_retail_api))]
fn test_transmog_collection_get_show_missing_source_in_item_tooltips() {
    let env = env();
    let show: bool = env
        .eval("return C_TransmogCollection.GetShowMissingSourceInItemTooltips()")
        .unwrap();
    assert!(show);
}

// ============================================================================
// C_Transmog
// ============================================================================

#[test]
fn test_transmog_get_all_set_appearances_by_id_empty() {
    let env = env();
    let count: i32 = env
        .eval("return #C_Transmog.GetAllSetAppearancesByID(1)")
        .unwrap();
    assert_eq!(count, 0);
}

#[test]
#[cfg(not(modern_retail_api))]
fn test_transmog_get_applied_source_id_nil() {
    let env = env();
    let is_nil: bool = env
        .eval("return C_Transmog.GetAppliedSourceID(1) == nil")
        .unwrap();
    assert!(is_nil);
}

#[test]
#[cfg(not(modern_retail_api))]
fn test_admin_set_transmog_for_slot() {
    let env = env();
    let result: String = env
        .eval(
            r#"
            -- No transmog applied initially
            if C_Transmog.GetAppliedSourceID(1) ~= nil then return "not nil initially" end
            A_Admin.SetTransmogForSlot(1, 42)
            local id = C_Transmog.GetAppliedSourceID(1)
            if id ~= 42 then return "id=" .. tostring(id) end
            -- Other slots unaffected
            if C_Transmog.GetAppliedSourceID(2) ~= nil then return "slot 2 affected" end
            return "ok"
            "#,
        )
        .unwrap();
    assert_eq!(result, "ok");
}

#[test]
#[cfg(not(modern_retail_api))]
fn test_transmog_applied_altered_appearance() {
    let env = env();
    let result: String = env
        .eval(
            r#"
            if C_Transmog.GetAppliedAlteredAppearance(1) ~= nil then return "not nil initially" end
            A_Admin.SetTransmogForSlot(1, 42)
            local altered = C_Transmog.GetAppliedAlteredAppearance(1)
            if altered ~= 42 then return "altered=" .. tostring(altered) end
            return "ok"
            "#,
        )
        .unwrap();
    assert_eq!(result, "ok");
}

#[test]
#[cfg(not(modern_retail_api))]
fn test_transmog_player_has_transmog_by_item_info_and_is_at_npc() {
    let env = env();
    let result: String = env
        .eval(
            r#"
            if C_Transmog.IsAtTransmogNPC() then return "at npc unexpectedly" end
            if not C_Transmog.PlayerHasTransmogByItemInfo("item:31110") then return "missing collected item" end
            if C_Transmog.PlayerHasTransmogByItemInfo("item:99989") then return "found uncollected item" end
            A_Admin.AddTransmog(77)
            if not C_Transmog.PlayerHasTransmogByItemInfo("item:77:0") then return "missing collected source id" end
            return "ok"
            "#,
        )
        .unwrap();
    assert_eq!(result, "ok");
}

// ============================================================================
// TransmogUtil
// ============================================================================

// Retail (7d49a70109) and Forever (1d562c9d38) use the original
// Blizzard_TransmogShared TransmogUtil instead of the bare-environment
// stand-in; blizzard_transmog_shared_loads.rs covers that consumer.
#[cfg(not(any(feature = "retail-12-1-5", feature = "client-wowforever")))]
#[test]
fn test_transmog_util_get_transmog_location() {
    let env = env();
    let (slot_name, transmog_type, modification): (String, i32, i32) = env
        .eval(
            r#"
            local loc = TransmogUtil.GetTransmogLocation("HeadSlot", 0, 0)
            return loc.slotName, loc.transmogType, loc.modification
            "#,
        )
        .unwrap();
    assert_eq!(slot_name, "HeadSlot");
    assert_eq!(transmog_type, 0);
    assert_eq!(modification, 0);
}

// Retail (7d49a70109) and Forever (1d562c9d38) use the original
// Blizzard_TransmogShared TransmogUtil instead of the bare-environment
// stand-in; blizzard_transmog_shared_loads.rs covers that consumer.
#[cfg(not(any(feature = "retail-12-1-5", feature = "client-wowforever")))]
#[test]
fn test_transmog_util_get_transmog_location_boolean_modification() {
    let env = env();
    let (slot_name, modification): (String, i32) = env
        .eval(
            r#"
            local loc = TransmogUtil.GetTransmogLocation("HEADSLOT", 0, false)
            return loc.slotName, loc.modification
            "#,
        )
        .unwrap();
    assert_eq!(slot_name, "HEADSLOT");
    assert_eq!(modification, 0);
}

// Retail (7d49a70109) and Forever (1d562c9d38) use the original
// Blizzard_TransmogShared TransmogUtil instead of the bare-environment
// stand-in; blizzard_transmog_shared_loads.rs covers that consumer.
#[cfg(not(any(feature = "retail-12-1-5", feature = "client-wowforever")))]
#[test]
fn test_transmog_location_methods() {
    let env = env();
    let result: String = env
        .eval(
            r#"
            local loc = TransmogUtil.GetTransmogLocation("HEADSLOT", 0, false)
            if not loc:IsAppearance() then return "not appearance" end
            if loc:IsIllusion() then return "is illusion" end
            if loc:IsEitherHand() then return "is hand" end
            if loc:IsSecondary() then return "is secondary" end
            if loc:GetSlotName() ~= "HEADSLOT" then return "bad slot" end
            local loc2 = TransmogUtil.GetTransmogLocation("HEADSLOT", 0, false)
            if not loc:IsEqual(loc2) then return "not equal" end
            local loc3 = TransmogUtil.GetTransmogLocation("MAINHANDSLOT", 0, false)
            if not loc3:IsMainHand() then return "not mainhand" end
            if not loc3:IsEitherHand() then return "not either hand" end
            return "ok"
            "#,
        )
        .unwrap();
    assert_eq!(result, "ok", "TransmogLocation methods: {result}");
}

// Retail (7d49a70109) and Forever (1d562c9d38) use the original
// Blizzard_TransmogShared TransmogUtil instead of the bare-environment
// stand-in; blizzard_transmog_shared_loads.rs covers that consumer.
#[cfg(not(any(feature = "retail-12-1-5", feature = "client-wowforever")))]
#[test]
fn test_transmog_util_create_transmog_location() {
    let env = env();
    let (slot_id, transmog_type, modification): (i32, i32, i32) = env
        .eval(
            r#"
            local loc = TransmogUtil.CreateTransmogLocation(1, 0, 0)
            return loc.slotID, loc.transmogType, loc.modification
            "#,
        )
        .unwrap();
    assert_eq!(slot_id, 1);
    assert_eq!(transmog_type, 0);
    assert_eq!(modification, 0);
}

#[test]
fn test_transmog_util_get_best_item_modified_appearance_id_nil() {
    let env = env();
    let is_nil: bool = env
        .eval("return TransmogUtil.GetBestItemModifiedAppearanceID(nil) == nil")
        .unwrap();
    assert!(is_nil);
}

// ============================================================================
// C_TransmogSets
// ============================================================================

#[cfg(not(any(feature = "retail-12-1-5", feature = "client-wowforever")))]
#[test]
fn test_transmog_sets_get_base_set_id() {
    let env = env();
    let id: i32 = env.eval("return C_TransmogSets.GetBaseSetID(1)").unwrap();
    assert_eq!(id, 0);
}

post_wrath_ui_fixture! {
#[cfg(not(any(feature = "retail-12-1-5", feature = "client-wowforever")))]
#[test]
fn test_transmog_sets_get_variant_sets_empty() {
    let env = env();
    let count: i32 = env
        .eval("return #C_TransmogSets.GetVariantSets(1)")
        .unwrap();
    assert_eq!(count, 0);
}
}

// The 3.3.5 client has no transmogrification sets.
#[cfg(not(feature = "client-wrath"))]
#[test]
fn test_transmog_sets_get_set_info() {
    let env = env();
    let missing: bool = env
        .eval("return C_TransmogSets.GetSetInfo(1) == nil")
        .unwrap();
    assert!(missing, "unknown catalog entry must not fabricate set zero");
}

#[cfg(not(any(feature = "retail-12-1-5", feature = "client-wowforever")))]
#[test]
fn test_transmog_sets_get_set_primary_appearances_empty() {
    let env = env();
    let count: i32 = env
        .eval("return #C_TransmogSets.GetSetPrimaryAppearances(1)")
        .unwrap();
    assert_eq!(count, 0);
}

#[cfg(not(any(feature = "retail-12-1-5", feature = "client-wowforever")))]
#[test]
fn test_transmog_sets_get_all_sets_empty() {
    let env = env();
    let count: i32 = env.eval("return #C_TransmogSets.GetAllSets()").unwrap();
    assert_eq!(count, 0);
}

#[cfg(not(any(feature = "retail-12-1-5", feature = "client-wowforever")))]
#[test]
fn test_transmog_sets_get_base_sets_empty() {
    let env = env();
    let result: String = env
        .eval(
            r#"
            local baseSets = C_TransmogSets.GetBaseSets()
            if type(baseSets) ~= "table" then return "type=" .. type(baseSets) end
            if #baseSets ~= 0 then return "count=" .. tostring(#baseSets) end
            return "ok"
            "#,
        )
        .unwrap();
    assert_eq!(result, "ok");
}

#[cfg(not(any(feature = "retail-12-1-5", feature = "client-wowforever")))]
#[test]
fn test_transmog_sets_get_usable_sets_empty() {
    let env = env();
    let count: i32 = env.eval("return #C_TransmogSets.GetUsableSets()").unwrap();
    assert_eq!(count, 0);
}

#[cfg(not(feature = "client-wrath"))]
#[test]
fn test_transmog_sets_has_available_sets_false_when_set_inventory_is_empty() {
    let env = env();
    let has_available_sets: bool = env
        .eval("return C_TransmogSets.HasAvailableSets()")
        .unwrap();
    assert!(!has_available_sets);
}

#[cfg(not(any(feature = "retail-12-1-5", feature = "client-wowforever")))]
#[test]
fn test_transmog_sets_is_base_set_collected() {
    let env = env();
    let collected: bool = env
        .eval("return C_TransmogSets.IsBaseSetCollected(1)")
        .unwrap();
    assert!(!collected);
}

#[cfg(not(any(feature = "retail-12-1-5", feature = "client-wowforever")))]
#[test]
fn test_transmog_sets_get_sources_for_slot_empty() {
    let env = env();
    let count: i32 = env
        .eval("return #C_TransmogSets.GetSourcesForSlot(1, 1)")
        .unwrap();
    assert_eq!(count, 0);
}

#[cfg(not(feature = "client-wrath"))]
#[test]
fn transmog_set_sources_and_new_marks_read_the_supplied_data() {
    env()
        .exec(
            r##"
            local sets = C_TransmogSets
            A_Admin.SetTransmogSetCatalog({
                {setID=71, name="Set", collected=true, validForCharacter=true,
                    slotSources={{slot=1,sourceIDs={101,102}},{slot=3,sourceIDs={103}}}},
            })
            assert(table.concat(sets.GetSourceIDsForSlot(71, 1), ",") == "101,102")
            assert(table.concat(sets.GetSourceIDsForSlot(71, 3), ",") == "103")
            assert(select("#", sets.GetSourceIDsForSlot(71, 5)) == 0)

            assert(sets.IsNewSource(101) == false)
            A_Admin.SetNewTransmogSources("[101,103]")
            assert(sets.IsNewSource(101) and sets.IsNewSource(103))
            assert(sets.SetHasNewSources(71) and #sets.GetSetNewSources(71) == 2)
            sets.ClearNewSource(101)
            assert(sets.IsNewSource(101) == false and sets.IsNewSource(103))
            assert(not sets.SetHasNewSourcesForSlot(71, 1) and sets.SetHasNewSourcesForSlot(71, 3))
            assert(table.concat(sets.GetSetNewSources(71), ",") == "103")
            sets.ClearSetNewSourcesForSlot(71, 3)
            assert(not sets.IsNewSource(103) and not sets.SetHasNewSources(71))
            assert(sets.GetAllSetAppearancesByID == nil, "only C_Transmog declares this query")
            "##,
        )
        .expect("the set source queries should follow the supplied data");
}

/// The client tables of Era and Anniversary have no transmog set, so the catalog starts empty.
#[cfg(vanilla_client_api)]
#[test]
fn transmog_set_queries_read_the_supplied_catalog() {
    env()
        .exec(
            r#"
            local sets = C_TransmogSets
            assert(#sets.GetAllSets() == 0 and #sets.GetAvailableSets() == 0)
            assert(not sets.HasUsableSets())
            assert(not pcall(sets.GetVariantSets), "a set ID is required")
            assert(not pcall(sets.SetSetsFilter, 1), "a filter value is required")

            A_Admin.SetTransmogSetCatalog({
                {setID=9101, name="Base", classMask=1, collected=true, validForCharacter=true,
                    slotSources={{slot=1,sourceIDs={8101}},{slot=3,sourceIDs={8102}}}},
                {setID=9102, name="Variant", baseSetID=9101, classMask=1, collected=true,
                    validForCharacter=true},
            })
            assert(#sets.GetAllSets() == 2 and sets.HasUsableSets())
            assert(#sets.GetBaseSets() == 1 and sets.GetBaseSets()[1].setID == 9101)
            local variants = sets.GetVariantSets(9101)
            assert(#variants == 1 and variants[1].setID == 9102)
            assert(sets.GetBaseSetID(9102) == 9101 and sets.IsBaseSetCollected(9101))
            assert(table.concat(sets.GetAllSourceIDs(9101), ",") == "8101,8102")
            "#,
        )
        .expect("the set queries should follow the supplied catalog");
}

#[cfg(feature = "client-retail")]
fn category_count_fixture() -> WowLuaEnv {
    let env = env();
    env.state().borrow_mut().world.transmog_appearances.clear();
    env.exec("A_Admin.AddTransmogAppearance(9001, 1, 122245); A_Admin.AddTransmogAppearance(9002, 1, 122246); A_Admin.AddTransmogAppearance(9003, 2, 122247)").unwrap();
    let mut sim = env.state().borrow_mut();
    sim.world.transmog_appearances[1].is_collected = false;
    let mut duplicate = sim.world.transmog_appearances[0].clone();
    duplicate.source_id += 100;
    sim.world.transmog_appearances.push(duplicate);
    drop(sim);
    env
}

#[cfg(feature = "client-retail")]
#[test]
fn retail_transmog_category_total_reads_catalog() {
    let env = category_count_fixture();
    env.exec("assert(C_TransmogCollection.GetCategoryTotal(1) == 2); assert(C_TransmogCollection.GetCategoryTotal(2) == 1)").unwrap();
}

#[cfg(feature = "client-retail")]
#[test]
fn retail_transmog_category_collected_counts_visuals() {
    let env = category_count_fixture();
    env.exec("assert(C_TransmogCollection.GetCategoryCollectedCount(1) == 1); assert(C_TransmogCollection.GetCategoryCollectedCount(2) == 1)").unwrap();
    env.state().borrow_mut().world.transmog_appearances[1].is_collected = true;
    env.exec("assert(C_TransmogCollection.GetCategoryCollectedCount(1) == 2); assert(C_TransmogCollection.GetCategoryCollectedCount(2) == 1)").unwrap();
}
