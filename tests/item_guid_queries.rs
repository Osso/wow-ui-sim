//! API-level coverage for C_Item GUID queries (ItemDocumentation.lua:544/:749/
//! :764/:1498 Retail, :566/:771/:786/:1535 Forever) and, on Retail, the item
//! lock requests (:1621/:1631/:1683/:1693).
#![cfg(any(feature = "client-retail", feature = "client-wowforever"))]

use crate::common;
use wow_ui_sim::lua_api::WowLuaEnv;

const SETUP: &str = r#"
    A_Admin.ClearBags()
    A_Admin.AddBagItem(0, 1, 6948, 1)
    A_Admin.AddBagItem(0, 2, 159, 1)
    HearthGUID = C_Item.GetItemGUID({ bagID = 0, slotIndex = 1 })
    WaterGUID = C_Item.GetItemGUID({ bagID = 0, slotIndex = 2 })
"#;

const GUID_QUERIES: &str = r#"
    assert(C_Item.GetItemIDByGUID(HearthGUID) == 6948)
    assert(C_Item.GetItemIDByGUID(WaterGUID) == 159)
    assert(C_Item.GetItemLinkByGUID(HearthGUID):find("Hitem:6948:", 1, true))
    assert(C_Item.GetItemLinkByGUID(WaterGUID):find("Hitem:159:", 1, true))
    assert(C_Item.IsItemGUIDInInventory(WaterGUID) == true)
    local location = C_Item.GetItemLocation(WaterGUID)
    assert(location.bagID == 0 and location.slotIndex == 2)
    A_Admin.RemoveBagItem(0, 1)
    assert(C_Item.IsItemGUIDInInventory(HearthGUID) == false)
    assert(C_Item.GetItemIDByGUID(HearthGUID) == nil)
    assert(C_Item.GetItemLinkByGUID(HearthGUID) == nil)
    assert(C_Item.GetItemLocation(HearthGUID) == nil)
    A_Admin.AddBagItem(0, 1, 6948, 1)
"#;

const ITEM_OBJECT_LOCATION: &str = r#"
    A_Admin.ClearBags()
    A_Admin.AddBagItem(0, 1, 6948, 1)
    A_Admin.AddBagItem(0, 2, 159, 1)
    for _, slot in ipairs({ 1, 2 }) do
        local guid = C_Item.GetItemGUID({ bagID = 0, slotIndex = slot })
        local location = Item:CreateFromItemGUID(guid):GetItemLocation()
        assert(location.bagID == 0 and location.slotIndex == slot, slot)
    end
"#;

const LOCK_REQUESTS: &str = r#"
    local hearth, water = { bagID = 0, slotIndex = 1 }, { bagID = 0, slotIndex = 2 }
    assert(C_Item.IsLocked(hearth) == false)
    C_Item.LockItem(hearth)
    assert(C_Item.IsLocked(hearth) == true)
    assert(C_Item.IsLocked(water) == false)
    assert(C_Container.GetContainerItemInfo(0, 1).isLocked == true)
    C_Item.UnlockItem(hearth)
    assert(C_Item.IsLocked(hearth) == false)
    C_Item.LockItemByGUID(WaterGUID)
    assert(C_Item.IsLocked(water) == true)
    assert(C_Item.IsLocked(hearth) == false)
    C_Item.UnlockItemByGUID(WaterGUID)
    assert(C_Item.IsLocked(water) == false)
"#;

#[test]
fn item_object_location_consumer_resolves_distinct_bag_guids() {
    common::with_timeout(120, || {
        let env = WowLuaEnv::new().expect("Lua environment");
        common::load_game_startup_inventory(&env);
        env.sync_addon_names_to_lua();
        env.apply_post_load_workarounds();
        wow_ui_sim::startup::fire_startup_events_for_screen(
            &env,
            wow_ui_sim::screen::ScreenKind::Game,
        );
        env.exec(ITEM_OBJECT_LOCATION)
            .expect("Item:GetItemLocation resolves both supplied GUIDs");
        env.exec(
            r#"
            for _, slot in ipairs({1, 2}) do
                local item = Item:CreateFromBagAndSlot(0, slot)
                assert(not item:IsItemLocked())
                item:LockItem()
                assert(item:IsItemLocked())
                item:UnlockItem()
                assert(not item:IsItemLocked())
            end
        "#,
        )
        .expect("original Item lock methods");
    });
}

#[test]
fn item_guid_queries_resolve_the_bag_slot_that_holds_the_item() {
    let env = WowLuaEnv::new().expect("Lua environment");
    env.exec(SETUP).expect("bag fixture");
    env.exec(GUID_QUERIES).expect("GUID queries");
    env.exec(LOCK_REQUESTS).expect("lock requests");
}

#[test]
fn a_worn_item_has_a_guid_that_resolves_to_its_slot() {
    let env = WowLuaEnv::new().expect("Lua environment");
    env.exec(
        r#"
        A_Admin.ClearBags()
        A_Admin.EquipItem(11, 1116)
        A_Admin.EquipItem(12, 1319)
        local first = C_Item.GetItemGUID({ equipmentSlotIndex = 11 })
        local second = C_Item.GetItemGUID({ equipmentSlotIndex = 12 })
        assert(first and second and first ~= second, "each ring has its own GUID")
        assert(C_Item.GetItemGUID({ equipmentSlotIndex = 11 }) == first, "the GUID is stable")
        assert(C_Item.GetItemIDByGUID(first) == 1116 and C_Item.GetItemIDByGUID(second) == 1319)
        assert(C_Item.GetItemLinkByGUID(second) == GetInventoryItemLink("player", 12))
        assert(C_Item.IsItemGUIDInInventory(second))
        assert(C_Item.GetItemLocation(second).equipmentSlotIndex == 12)
        A_Admin.UnequipItem(12)
        assert(C_Item.GetItemIDByGUID(second) == nil and C_Item.GetItemIDByGUID(first) == 1116)
        "#,
    )
    .expect("GUID of a worn item");
}

/// Clean room answer 392, a: data of the type Item has one of `guid` and `hyperlink`.
#[test]
fn tooltip_data_names_an_owned_item_by_guid_and_another_item_by_link() {
    let env = WowLuaEnv::new().expect("Lua environment");
    env.exec(SETUP).expect("bag fixture");
    env.exec(
        r#"
        A_Admin.EquipItem(11, 1116)
        local function checkGuid(data, guid)
            assert(guid and data.guid == guid and data.hyperlink == nil, tostring(data.guid))
        end
        local function checkLink(data, itemID)
            assert(data.guid == nil and type(data.hyperlink) == "string", tostring(data.guid))
            assert(data.hyperlink:find("|Hitem:" .. itemID .. ":", 1, true), data.hyperlink)
        end
        local wornGUID = C_Item.GetItemGUID({ equipmentSlotIndex = 11 })
        checkGuid(C_TooltipInfo.GetBagItem(0, 2), WaterGUID)
        checkGuid(C_TooltipInfo.GetInventoryItem("player", 11), wornGUID)
        checkGuid(C_TooltipInfo.GetInventoryItemByID(1116), wornGUID)
        checkGuid(C_TooltipInfo.GetItemByGUID(WaterGUID), WaterGUID)
        checkGuid(C_TooltipInfo.GetItemByGUID(wornGUID), wornGUID)
        assert(C_TooltipInfo.GetItemByGUID(wornGUID).id == 1116)

        checkLink(C_TooltipInfo.GetItemByID(159), 159)
        checkLink(C_TooltipInfo.GetHyperlink("item:159"), 159)
        A_Admin.SetMerchantItems({ 6948, 159 })
        checkLink(C_TooltipInfo.GetMerchantItem(2), 159)
        local key = C_TooltipInfo.GetItemKey(19168, 40, 0, 0)
        checkLink(key, 19168)
        assert(key.overrideItemLevel == 40)

        local given = "item:19168:1:::::::50:2"
        local new = C_TooltipInfo.GetHyperlink(given).hyperlink
        assert(new:find("|H" .. given .. ":", 1, true) and new:find("|h[", 1, true), new)
        "#,
    )
    .expect("names of the shown items");
}

#[cfg(feature = "client-wowforever")]
#[test]
fn forever_item_metadata_and_actions_read_owned_records() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(SETUP).unwrap();
    env.state().borrow_mut().item_set_names =
        [(91, "Set Alpha".into()), (92, "Set Beta".into())].into();
    // Forever has no keystone, so the test supplies one.
    let keystone = wow_ui_sim::items::ItemInfo {
        item_class: Some(5),
        item_subclass: Some(1),
        ..wow_ui_sim::items::get_item(6948).unwrap().clone()
    };
    env.state()
        .borrow_mut()
        .item_overrides
        .insert(180653, keystone);
    env.exec(
        r#"
        assert(C_Item.GetItemSetInfo(91) == 'Set Alpha')
        assert(C_Item.GetItemSetInfo(92) == 'Set Beta')
        assert(not C_Item.IsItemKeystoneByID(6948))
        assert(C_Item.IsItemKeystoneByID(180653))
        local itemEvents = {}
        local observer = CreateFrame('Frame')
        observer:RegisterEvent('ITEM_DATA_LOAD_RESULT')
        observer:SetScript('OnEvent', function(_, _, id, success) itemEvents[id] = success end)
        C_Item.RequestLoadItemData({bagID=0, slotIndex=1})
        C_Item.RequestLoadItemData({bagID=0, slotIndex=2})
        assert(itemEvents[6948] and itemEvents[159])
        for _, item in ipairs({6948,159}) do
            C_Item.PickupItem(item)
            assert(select(2, GetCursorInfo()) == item)
        end
        ClearCursor()
    "#,
    )
    .unwrap();
}

#[cfg(feature = "client-wowforever")]
#[test]
fn forever_item_equips_and_binding_follow_two_item_records() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        "A_Admin.ClearBags(); A_Admin.AddBagItem(0, 1, 7005, 1); A_Admin.AddBagItem(0, 2, 19168, 1)",
    )
    .unwrap();
    for (item_id, bonding, slot) in [(7005, 9, 1), (19168, 0, 2)] {
        let mut item = wow_ui_sim::items::get_item(item_id).unwrap().clone();
        item.bonding = bonding;
        env.state()
            .borrow_mut()
            .item_overrides
            .insert(item_id, item);
        let bound: bool = env
            .eval(&format!(
                "return C_Item.IsItemBindToAccountUntilEquip({item_id})"
            ))
            .unwrap();
        assert_eq!(bound, bonding == 9);
        let destination = if slot == 1 { "" } else { ", 16" };
        env.exec(&format!(
            "C_Item.EquipItemByName({item_id}{destination}); assert(not CursorHasItem()); assert(GetInventoryItemID('player', 16) == {item_id})"
        ))
        .unwrap();
    }
    let sim = env.state().borrow();
    let requests: Vec<_> = sim
        .item_equip
        .requests
        .iter()
        .map(|r| (r.item_id, r.destination))
        .collect();
    assert_eq!(requests, [(7005, None), (19168, Some(16))]);
}
