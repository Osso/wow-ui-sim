#![cfg(not(feature = "client-wrath"))]

use wow_ui_sim::c_api::c_transmog_outfit_info::OutfitEntry;
use wow_ui_sim::lua_api::WowLuaEnv;

const TRANSMOG_OUTFIT_INFO_SCRIPT: &str = r#"
    if C_TransmogOutfitInfo.GetActiveOutfitID() ~= 0 or C_TransmogOutfitInfo.GetCurrentlyViewedOutfitID() ~= 0 then
        return "wrong_initial_outfit_state"
    end

    local api = C_TransmogOutfitInfo
    local slot, appearance, option = Enum.TransmogOutfitSlot.WeaponMainHand, Enum.TransmogType.Appearance, 2
    local category = Enum.TransmogOutfitSlotOptionSheatheCategory
    -- Forever reads game rule 109, which is on at the start.
    if A_Admin.SetTransmogAvailability then A_Admin.SetTransmogAvailability(true) end
    assert(select('#', api.GetAllTransmogOutfitOptionSheatheCategoryInfo(190001)) == 0)
    A_Admin.SetTransmogSheatheCategories(190001, '[{"sheatheCategory":0,"categoryName":"Default"},{"sheatheCategory":1,"categoryName":"Back"},{"sheatheCategory":2,"categoryName":"Side"},{"sheatheCategory":3,"categoryName":"Hide"}]')
    local categoryInfo = api.GetAllTransmogOutfitOptionSheatheCategoryInfo(190001)
    if not categoryInfo or #categoryInfo ~= 4 then
        return "wrong_category_count"
    end

    if categoryInfo[1].sheatheCategory ~= Enum.TransmogOutfitSlotOptionSheatheCategory.Default or categoryInfo[1].categoryName ~= "Default" then
        return "wrong_default_category"
    end

    if categoryInfo[4].sheatheCategory ~= Enum.TransmogOutfitSlotOptionSheatheCategory.Hide or categoryInfo[4].categoryName ~= "Hide" then
        return "wrong_hide_category"
    end

    if C_TransmogOutfitInfo.GetAllTransmogOutfitOptionSheatheCategoryInfo(0) ~= nil then
        return "expected_nil_category_info"
    end

    C_TransmogOutfitInfo.ChangeToOutfit(1, false)
    if C_TransmogOutfitInfo.GetActiveOutfitID() ~= 7 or C_TransmogOutfitInfo.GetCurrentlyViewedOutfitID() ~= 0 then
        return "change_to_outfit_failed"
    end

    C_TransmogOutfitInfo.ChangeViewedOutfit(7)
    assert(C_TransmogOutfitInfo.GetCurrentlyViewedOutfitID() == 7, "viewed metadata fixture should be queryable")

    A_Admin.AddTransmogAppearance(190001, Enum.TransmogCollectionType.TwoHAxe, 49623)
    api.SetPendingTransmog(slot, appearance, option, 190001, Enum.TransmogOutfitDisplayType.Assigned)
    local function pendingCategory(expected)
        local row = assert(api.GetViewedOutfitSlotInfo(slot, appearance, option))
        assert(row.transmogID == 190001 and row.hasPending and row.sheatheCategory == expected)
    end
    pendingCategory(category.Default)
    api.SetPendingTransmogSheatheCategory(slot, option, category.Side)
    pendingCategory(category.Side)

    C_TransmogOutfitInfo.ChangeToOutfit(1, true)
    if C_TransmogOutfitInfo.GetActiveOutfitID() ~= 0 or C_TransmogOutfitInfo.GetCurrentlyViewedOutfitID() ~= 7 then
        return "toggle_clear_failed"
    end

    pendingCategory(category.Side)

    C_TransmogOutfitInfo.ChangeToOutfit(2, false)
    assert(C_TransmogOutfitInfo.GetActiveOutfitID() == 9, "second catalog index should select outfit 9 before clearing")
    C_TransmogOutfitInfo.ClearOutfit()
    if C_TransmogOutfitInfo.GetActiveOutfitID() ~= 0 or C_TransmogOutfitInfo.GetCurrentlyViewedOutfitID() ~= 7 then
        return "clear_outfit_failed"
    end
    pendingCategory(category.Side)
    api.SetPendingTransmogSheatheCategory(slot, option, category.Back)
    pendingCategory(category.Back)

    return "ok"
"#;

fn env() -> WowLuaEnv {
    WowLuaEnv::new().expect("Failed to create Lua environment")
}

// Era and Anniversary have neither `IsTransmogEnabled` nor a stock transmog window.
#[cfg(not(vanilla_client_api))]
#[test]
fn transmog_outfit_info_methods_track_outfit_and_sheathe_state() {
    let env = env();
    env.state().borrow_mut().transmog_outfit_catalog.entries = vec![
        OutfitEntry {
            outfit_id: 7,
            name: "Fixture outfit".into(),
            situation_categories: vec![],
            icon: 135_771,
            is_event_outfit: false,
            is_disabled: false,
            player_facing_outfit_index: 1,
        },
        OutfitEntry {
            outfit_id: 9,
            name: "Second fixture outfit".into(),
            situation_categories: vec![],
            icon: 132_489,
            is_event_outfit: false,
            is_disabled: false,
            player_facing_outfit_index: 2,
        },
    ];
    let result: String = env
        .eval(TRANSMOG_OUTFIT_INFO_SCRIPT)
        .expect("C_TransmogOutfitInfo methods should be queryable");
    assert_eq!(result, "ok");
}

/// The stock callers pass the slot ID less one.
#[test]
fn an_inventory_slot_selects_its_outfit_slot() {
    env()
        .exec(
            r#"
        local api = C_TransmogOutfitInfo
        assert(api.GetTransmogOutfitSlotFromInventorySlot(0) == Enum.TransmogOutfitSlot.Head)
        assert(api.GetTransmogOutfitSlotFromInventorySlot(16) == Enum.TransmogOutfitSlot.WeaponOffHand)
        assert(api.GetTransmogOutfitSlotFromInventorySlot(-1) == nil)
        assert(api.GetLinkedSlotInfo(Enum.TransmogOutfitSlot.WeaponRanged) == nil)
        "#,
        )
        .unwrap();
}
