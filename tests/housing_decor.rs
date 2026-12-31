use wow_ui_sim::lua_api::WowLuaEnv;

const HOUSING_DECOR_PREVIEW_STATE_SCRIPT: &str = r#"
    if C_HousingDecor.IsPreviewState() ~= false or C_HousingDecor.GetNumPreviewDecor() ~= 0 then
        return "wrong_initial_preview_state"
    end

    C_HousingDecor.EnterPreviewState()
    if C_HousingDecor.IsPreviewState() ~= true or C_HousingDecor.GetNumPreviewDecor() ~= expected_count then
        return "enter_preview_not_reflected"
    end

    C_HousingDecor.ExitPreviewState()
    if C_HousingDecor.IsPreviewState() ~= false or C_HousingDecor.GetNumPreviewDecor() ~= 0 then
        return "exit_preview_not_reflected"
    end

    return "ok"
"#;

const HOUSING_DECOR_SCRIPT: &str = r#"
    if C_HousingDecor.IsDecorSelected() ~= true then
        return "selected_decor_not_reported"
    end

    local info = C_HousingDecor.GetSelectedDecorInfo()
    if not info then
        return "missing_selected_decor_info"
    end

    if info.decorGUID ~= "Decor-Selection-2001" then
        return "wrong_selected_guid:" .. tostring(info.decorGUID)
    end

    if info.name ~= "Azure Reading Lamp" then
        return "wrong_selected_name:" .. tostring(info.name)
    end

    if info.canBeRemoved ~= true then
        return "wrong_selected_removable_state"
    end

    if info.isLocked ~= false then
        return "wrong_selected_locked_state"
    end

    local hyperlink = C_HousingDecor.GetDecorHyperlink(91002)
    if hyperlink ~= "|cff66bbff|Hhousingdecor:91002|h[Azure Upholstery]|h|r" then
        return "wrong_hyperlink:" .. tostring(hyperlink)
    end

    if C_HousingDecor.GetDecorHyperlink(99999) ~= nil then
        return "unknown_hyperlink_should_be_nil"
    end

    return "ok"
"#;

fn env() -> WowLuaEnv {
    WowLuaEnv::new().expect("Failed to create Lua environment")
}

#[test]
fn housing_decor_preview_state_round_trips() {
    let env = env();
    let expected_count = if cfg!(modern_retail_api) { 0 } else { 1 };
    let result: String = env
        .eval(&format!(
            "local expected_count = {expected_count}; {HOUSING_DECOR_PREVIEW_STATE_SCRIPT}"
        ))
        .expect("seeded C_HousingDecor preview state should be queryable");
    assert_eq!(result, "ok");
}

#[test]
fn housing_decor_selection_and_hyperlink_methods_use_the_placed_decor() {
    let env = env();
    #[cfg(modern_retail_api)]
    {
        use crate::common::placed_decor::{LAMP, place_chair_and_lamp};
        assert!(env.eval::<bool>("return C_HousingDecor.GetNumDecorPlaced() == 0 and not C_HousingDecor.IsDecorSelected()").unwrap());
        place_chair_and_lamp(&env, Some(LAMP));
    }
    let result: String = env
        .eval(HOUSING_DECOR_SCRIPT)
        .expect("C_HousingDecor methods should be queryable");
    assert_eq!(result, "ok");
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn decor_links_use_explicit_catalog_identity() {
    let env = env();
    let decor: i32 = env
        .eval("return Enum.HousingCatalogEntryType.Decor")
        .unwrap();
    let room: i32 = env
        .eval("return Enum.HousingCatalogEntryType.Room")
        .unwrap();
    supply_record(&env, decor, 1002, "Azure Reading Lamp");
    supply_record(&env, decor, 900001, "Fixture Lantern");
    supply_record(&env, room, 900001, "Unrelated room");
    env.exec(
        r#"
        for _, row in ipairs({{1002,'Azure Reading Lamp'}, {900001,'Fixture Lantern'}}) do
            assert(C_HousingDecor.GetDecorName(row[1]) == row[2])
            local link = C_HousingDecor.GetDecorHyperlink(row[1])
            assert(link == ('|cff66bbff|Hhousingdecor:%d|h[%s]|h|r'):format(unpack(row)))
        end
        assert(C_HousingDecor.GetDecorHyperlink(99999) == nil)
    "#,
    )
    .unwrap();
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn supply_record(env: &WowLuaEnv, entry_type: i32, record_id: i32, name: &str) {
    use wow_ui_sim::c_api::c_housing::catalog::{HousingCatalogEntryID, HousingCatalogEntryRecord};
    env.state().borrow_mut().housing.catalog.entries.insert(
        HousingCatalogEntryID {
            record_id,
            entry_type,
        },
        HousingCatalogEntryRecord {
            item_id: None,
            name: name.into(),
            is_unique_trophy: false,
            total_num_stored: None,
            total_num_placed: None,
            remaining_redeemable: None,
        },
    );
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn original_collected_decor_toast_tracks_catalog_icon() {
    let env = env();
    crate::common::load_game_startup_inventory(&env);
    env.sync_addon_names_to_lua();
    env.apply_post_load_workarounds();
    wow_ui_sim::startup::fire_startup_events_for_screen(&env, wow_ui_sim::screen::ScreenKind::Game);
    env.exec(r#"
        assert(C_AddOns.IsAddOnLoaded('Blizzard_ObjectiveTracker'))
        local kind = Enum.HousingCatalogEntryType.Decor
        for _, row in ipairs({{49001,134400},{49002,134414}}) do
            A_Admin.SetHousingCatalogBaseEntry(([=[{"recordID":%d,"entryType":%d,"name":"Lane decor","isUniqueTrophy":false,"totalNumStored":0,"totalNumPlaced":0,"remainingRedeemable":0,"numStored":0,"destroyableInstanceCount":0,"iconTexture":%d,"placementCost":0,"firstAcquisitionBonus":0,"sourceText":"","canCustomize":false}]=]):format(row[1],kind,row[2]))
            AdventureObjectiveTracker:OnTrackableItemCollected(Enum.ContentTrackingType.Decor,row[1])
            local found = false
            for toast in ObjectiveTrackerManager.rewardsToastPool:EnumerateActive() do
                for reward in toast.framePool:EnumerateActive() do
                    if reward.Label:GetText() == 'Lane decor' and reward.ItemIcon:GetTexture() == row[2] then found = true end
                end
            end
            assert(found, 'original collected decor toast did not display supplied icon')
            ObjectiveTrackerManager.rewardsToastPool:ReleaseAll()
        end
    "#).unwrap();
}

#[cfg(modern_retail_api)]
#[test]
fn the_end_of_the_preview_state_removes_the_previews() {
    use crate::common::placed_decor::{add_preview_chairs, place_chair_and_lamp};
    let env = env();
    place_chair_and_lamp(&env, None);
    for leave in [
        "C_HousingDecor.ExitPreviewState()",
        "C_HouseEditor.LeaveHouseEditor()",
    ] {
        env.exec("C_HousingDecor.EnterPreviewState()").unwrap();
        add_preview_chairs(&env, 2);
        env.exec(&format!(
            r#"
            assert(C_HousingDecor.GetNumPreviewDecor() == 2)
            assert(C_HousingDecor.GetNumDecorPlaced() == 2)
            assert(#C_HousingDecor.GetAllPlacedDecor() == 2)
            {leave}
            assert(not C_HousingDecor.IsPreviewState())
            assert(C_HousingDecor.GetNumPreviewDecor() == 0)
            assert(C_HousingDecor.GetNumDecorPlaced() == 2)
            "#
        ))
        .unwrap();
    }
}

#[cfg(modern_retail_api)]
const LISTEN: &str = r#"
    Events = {}
    local frame = CreateFrame("Frame")
    for _, name in ipairs({ "HOUSING_DECOR_PREVIEW_LIST_REMOVE_FROM_WORLD",
        "HOUSING_NUM_DECOR_PLACED_CHANGED", "HOUSING_STORAGE_ENTRY_UPDATED",
        "HOUSING_BASIC_MODE_SELECTED_TARGET_CHANGED",
        "HOUSING_DECOR_ADD_TO_PREVIEW_LIST" }) do
        frame:RegisterEvent(name)
    end
    frame:SetScript("OnEvent", function(_, ...) Events[#Events + 1] = {...} end)
"#;

#[cfg(modern_retail_api)]
#[test]
fn a_bought_preview_becomes_a_piece_of_the_house() {
    let env = env();
    crate::common::placed_decor::add_preview_chairs(&env, 2);
    env.exec(LISTEN).unwrap();
    env.exec(
        r#"
        local catalog = C_HousingCatalog
        assert(catalog.PromotePreviewDecor(1001, "Preview-Decor-1") == false, "nothing is stored")
        A_Admin.SetHousingCatalogBaseEntry([[{"recordID":1001,"entryType":1,
            "name":"Sunspire Chair","isUniqueTrophy":false,"totalNumStored":1,"totalNumPlaced":0,
            "remainingRedeemable":0,"numStored":1,"destroyableInstanceCount":0,
            "iconTexture":134414,"placementCost":3,"firstAcquisitionBonus":0,"sourceText":"",
            "canCustomize":false}]])
        wipe(Events)
        assert(catalog.PromotePreviewDecor(2001, "Preview-Decor-1") == false, "another decor")
        assert(catalog.PromotePreviewDecor(1001, "Preview-Decor-9") == false, "no such piece")
        assert(catalog.PromotePreviewDecor(1001, "Preview-Decor-1") == true)
        assert(catalog.PromotePreviewDecor(1001, "Preview-Decor-2") == false, "the chest is empty")
        assert(#Events == 0)
        assert(C_HousingDecor.GetNumDecorPlaced() == 1 and C_HousingDecor.GetNumPreviewDecor() == 1)
        assert(C_HousingDecor.GetDecorInstanceInfoForGUID("Preview-Decor-1").isPreview == nil)
        "#,
    )
    .unwrap();
    env.process_timers().unwrap();
    env.exec(
        r#"
        assert(#Events == 2 and Events[1][1] == "HOUSING_NUM_DECOR_PLACED_CHANGED")
        assert(Events[2][1] == "HOUSING_STORAGE_ENTRY_UPDATED" and Events[2][2].recordID == 1001)
        "#,
    )
    .unwrap();
}

#[cfg(modern_retail_api)]
#[test]
fn a_deleted_preview_leaves_the_world() {
    let env = env();
    crate::common::placed_decor::place_chair_and_lamp(&env, None);
    crate::common::placed_decor::add_preview_chairs(&env, 1);
    env.exec(LISTEN).unwrap();
    env.exec(
        r#"
        local delete = C_HousingCatalog.DeletePreviewCartDecor
        delete("Decor-Selection-1001")
        assert(#Events == 0 and C_HousingDecor.GetNumDecorPlaced() == 2, "no preview")
        assert(select('#', delete("Preview-Decor-1")) == 0)
        assert(#Events == 1 and Events[1][2] == "Preview-Decor-1")
        assert(C_HousingDecor.GetNumPreviewDecor() == 0)
        delete("Preview-Decor-1")
        assert(#Events == 1)
        "#,
    )
    .unwrap();
}

#[cfg(modern_retail_api)]
#[test]
fn a_preview_placement_offers_the_piece_to_the_cart() {
    let env = env();
    crate::common::housing_market::supply_catalog_lamp(&env);
    env.exec(LISTEN).unwrap();
    env.exec(
        r#"
        local mode = C_HousingBasicMode
        mode.StartPlacingPreviewDecor(7)
        mode.StartPlacingPreviewDecor(1002, 4)
        assert(not mode.IsPlacingNewDecor() and #Events == 0, "an unknown decor or bundle")

        mode.StartPlacingPreviewDecor(1002)
        assert(mode.IsPlacingNewDecor() and #Events == 2)
        local item = Events[1][2]
        assert(Events[1][1] == "HOUSING_DECOR_ADD_TO_PREVIEW_LIST")
        assert(item.id == 6948 and item.decorID == 1002 and item.productID == 91003)
        assert(item.name == "Sunspire Lamp" and item.icon == 134414)
        assert(item.price == 150 and item.salePrice == 125)
        assert(item.isBundleParent == false and item.isBundleChild == false)
        assert(C_HousingDecor.GetNumPreviewDecor() == 1)
        local _, hasTarget, targetType, isPreview = unpack(Events[2])
        assert(hasTarget and isPreview and targetType == Enum.HousingBasicModeTargetType.Decor)

        mode.CancelActiveEditing()
        assert(not mode.IsPlacingNewDecor() and C_HousingDecor.GetNumPreviewDecor() == 0)
        assert(#Events == 3 and Events[3][2] == item.decorGUID)

        mode.StartPlacingPreviewDecor(1002, 5001)
        local child = Events[4][2]
        assert(child.bundleCatalogShopProductID == 5001 and child.productID == nil)
        assert(child.isBundleChild and child.price == 0 and child.decorGUID ~= item.decorGUID)
        "#,
    )
    .unwrap();
}

/// Clean-room answer 579.
#[cfg(modern_retail_api)]
#[test]
fn a_finished_placement_puts_the_new_decor_into_the_house() {
    let env = env();
    crate::common::housing_market::supply_catalog_lamp(&env);
    env.exec(PLACE_LISTEN).unwrap();
    env.exec(
        r#"
        local mode = C_HousingBasicMode
        Lamp = { recordID = 1002, entryType = 1, variantIdentifier = 0 }
        A_Admin.SetHousingCatalogBaseEntry([[{"recordID":1002,"entryType":1,"itemID":6948,
            "name":"Sunspire Lamp","isUniqueTrophy":false,"totalNumStored":1,"totalNumPlaced":0,
            "remainingRedeemable":0,"numStored":1,"destroyableInstanceCount":0,
            "iconTexture":134414,"placementCost":3,"firstAcquisitionBonus":0,"sourceText":"",
            "canCustomize":true}]])
        wipe(Events)
        mode.FinishPlacingNewDecor()
        assert(#Events == 1 and Events[1][1] == "HOUSING_DECOR_PLACE_FAILURE" and Events[1][2] == 81)
        "#,
    )
    .unwrap();
    env.state().borrow_mut().housing.active_house_editor_mode = 1;
    env.exec(
        r#"
        local mode = C_HousingBasicMode
        wipe(Events)
        mode.FinishPlacingNewDecor()
        assert(#Events == 1 and Events[1][2] == 26, "nothing is at the cursor")
        mode.StartPlacingNewDecor(Lamp)
        assert(mode.IsPlacingNewDecor())
        wipe(Events)
        assert(select('#', mode.FinishPlacingNewDecor()) == 0)
        assert(#Events == 1 and not mode.IsPlacingNewDecor())
        local event, guid, size, isNew, isPreview = unpack(Events[1])
        assert(event == "HOUSING_DECOR_PLACE_SUCCESS" and size == 0)
        local name = C_HousingDecor.GetDecorInstanceInfoForGUID(guid).name
        assert(name == "Sunspire Lamp", "the stock decor list reads the name in this event")
        assert(isNew == true and isPreview == false)
        assert(C_HousingDecor.GetNumDecorPlaced() == 1)
        "#,
    )
    .unwrap();
    env.process_timers().unwrap();
    env.exec(
        r#"
        assert(#Events == 4 and Events[2][1] == "HOUSING_NUM_DECOR_PLACED_CHANGED")
        assert(Events[3][1] == "HOUSING_NEW_DECOR_PLACE_COMPLETE")
        assert(Events[4][1] == "HOUSING_STORAGE_ENTRY_UPDATED" and Events[4][2].recordID == 1002)
        assert(Events[3][2] == Events[1][2])
        local info = C_HousingDecor.GetDecorInstanceInfoForGUID(Events[3][2])
        assert(info.decorID == 1002 and info.name == "Sunspire Lamp" and info.canBeCustomized)
        assert(C_HousingDecor.GetNumDecorPlaced() == 1)
        C_HousingBasicMode.StartPlacingNewDecor(Lamp)
        assert(not C_HousingBasicMode.IsPlacingNewDecor(), "the chest is empty")

        C_HousingBasicMode.StartPlacingPreviewDecor(1002)
        wipe(Events)
        C_HousingBasicMode.FinishPlacingNewDecor()
        assert(#Events == 1 and Events[1][4] == true and Events[1][5] == true)
        C_HousingBasicMode.CancelActiveEditing()
        assert(C_HousingDecor.GetNumPreviewDecor() == 1, "the preview stays in the house")
        "#,
    )
    .unwrap();
}

#[cfg(modern_retail_api)]
const PLACE_LISTEN: &str = r#"
    Events = {}
    local frame = CreateFrame("Frame")
    for _, name in ipairs({ "HOUSING_DECOR_PLACE_SUCCESS", "HOUSING_DECOR_PLACE_FAILURE",
        "HOUSING_NUM_DECOR_PLACED_CHANGED", "HOUSING_NEW_DECOR_PLACE_COMPLETE",
        "HOUSING_STORAGE_ENTRY_UPDATED" }) do
        frame:RegisterEvent(name)
    end
    frame:SetScript("OnEvent", function(_, ...) Events[#Events + 1] = {...} end)
"#;
