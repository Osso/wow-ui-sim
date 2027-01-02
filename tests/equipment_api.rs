//! Tests for equipment: equip/unequip items, query inventory slots.

use crate::common::{inventory_slot_info_chunk, texture_text};
use wow_ui_sim::lua_api::WowLuaEnv;

const FOREVER: bool = cfg!(feature = "client-wowforever");

/// The main hand weapon that the default character of this client wears.
const DEFAULT_MAIN_HAND: (u32, &str) =
    if cfg!(any(feature = "client-retail", feature = "client-ptr")) {
        (229169, "Earthen Landlubber's Sword")
    } else if FOREVER {
        (2848, "Bronze Mace")
    } else if cfg!(feature = "client-mists") {
        (17075, "Vis'kag the Bloodletter")
    } else {
        (17182, "Sulfuras, Hand of Ragnaros")
    };

fn env() -> WowLuaEnv {
    WowLuaEnv::new().expect("Failed to create Lua environment")
}

#[test]
fn test_default_gear_main_hand_slot() {
    let env = env();
    let id: u32 = env.eval("return GetInventoryItemID('player', 16)").unwrap();
    assert_eq!(id, DEFAULT_MAIN_HAND.0);
}

#[test]
fn test_empty_offhand_slot_returns_nil() {
    let env = env();
    env.exec("A_Admin.UnequipItem(17)").unwrap();
    let is_nil: bool = env
        .eval("return GetInventoryItemID('player', 17) == nil")
        .unwrap();
    assert!(is_nil);
}

#[test]
fn test_inventory_item_link_contains_name() {
    let env = env();
    let link: String = env
        .eval("return GetInventoryItemLink('player', 16)")
        .unwrap();
    let (id, name) = DEFAULT_MAIN_HAND;
    assert!(link.contains(name), "link={link}");
    assert!(link.contains(&format!("|Hitem:{id}:")), "link={link}");
}

#[test]
fn test_inventory_item_link_nil_for_empty_slot() {
    let env = env();
    env.exec("A_Admin.UnequipItem(17)").unwrap();
    let is_nil: bool = env
        .eval("return GetInventoryItemLink('player', 17) == nil")
        .unwrap();
    assert!(is_nil);
}

#[test]
fn test_inventory_item_texture_returns_value() {
    let env = env();
    let same: bool = env
        .eval("return GetInventoryItemTexture('player', 16) == select(10, C_Item.GetItemInfo(GetInventoryItemID('player', 16)))")
        .unwrap();
    assert!(same, "the slot shows the icon of its item");
}

#[test]
fn test_inventory_item_texture_nil_for_empty_slot() {
    let env = env();
    env.exec("A_Admin.UnequipItem(17)").unwrap();
    let is_nil: bool = env
        .eval("return GetInventoryItemTexture('player', 17) == nil")
        .unwrap();
    assert!(is_nil);
}

#[test]
fn test_inventory_item_texture_uses_ring_fallback_icon_for_missing_item_icon() {
    let env = env();
    env.exec("A_Admin.EquipItem(11, 999999)").unwrap();
    let tex: String = env
        .eval("return tostring(GetInventoryItemTexture('player', 11))")
        .unwrap();
    assert_eq!(tex, texture_text(133358, r"Icons\INV_Jewelry_Ring_16"));
}

#[test]
fn test_bag_slot_texture() {
    let env = env();
    let tex: String = env
        .eval("return tostring(GetInventoryItemTexture('player', (C_Container.ContainerIDToInventoryID(5))))")
        .unwrap();
    // On the classic clients container 5 is an empty bank bag slot.
    let modern = cfg!(any(
        feature = "client-retail",
        feature = "client-ptr",
        feature = "client-wowforever"
    ));
    assert_eq!(tex.contains("INV_Misc_Bag_08"), modern, "{tex}");
}

#[test]
fn test_profession_slot_texture_prefers_equipped_item() {
    let env = env();
    env.exec("A_Admin.EquipItem(20, 7005)").unwrap();
    let item_id: i64 = env.eval("return GetInventoryItemID('player', 20)").unwrap();
    let tex: String = env
        .eval("return tostring(GetInventoryItemTexture('player', 20))")
        .unwrap();
    assert_eq!(item_id, 7005);
    assert_eq!(tex, texture_text(135637, r"Icons\INV_Weapon_ShortBlade_01"));
}

#[test]
fn test_admin_equip_item() {
    let env = env();
    env.exec("A_Admin.EquipItem(17, 17193)").unwrap();
    let id: i64 = env.eval("return GetInventoryItemID('player', 17)").unwrap();
    assert_eq!(id, 17193);
}

#[test]
fn test_admin_unequip_item() {
    let env = env();
    env.exec("A_Admin.EquipItem(17, 17193)").unwrap();
    env.exec("A_Admin.UnequipItem(17)").unwrap();
    let is_nil: bool = env
        .eval("return GetInventoryItemID('player', 17) == nil")
        .unwrap();
    assert!(is_nil);
}

#[test]
fn test_inventory_slot_info() {
    let env = env();
    let (slot_id, texture): (i32, String) = env
        .eval(&inventory_slot_info_chunk(
            "local slot, texture = GetInventorySlotInfo('HeadSlot') return slot, tostring(texture)",
        ))
        .unwrap();
    assert_eq!(slot_id, 1);
    assert_eq!(
        texture,
        texture_text(136516, r"PaperDoll\UI-PaperDoll-Slot-Head")
    );
}

#[test]
fn test_all_default_gear_slots_populated() {
    let env = env();
    let slots: String = env
        .eval(
            "local worn = {}; \
             for s = 1, 19 do \
                 if GetInventoryItemID('player', s) then worn[#worn + 1] = s end \
             end; \
             return table.concat(worn, ',')",
        )
        .unwrap();
    // The Forever character wears its outfit of level 20.
    let expected = if FOREVER {
        "4,5,6,7,9,15,16,17"
    } else if cfg!(any(
        feature = "client-retail",
        feature = "client-ptr",
        feature = "client-mists"
    )) {
        // With a shield.
        "1,2,3,5,6,7,8,9,10,11,12,13,14,15,16,17"
    } else {
        "1,2,3,5,6,7,8,9,10,11,12,13,14,15,16"
    };
    assert_eq!(slots, expected);
}
