//! Tests for C_Item, C_Container, C_EncodingUtil, and related global functions (c_item_api.rs).

#[path = "c_item_api/c_container.rs"]
mod c_container;
#[path = "c_item_api/c_item.rs"]
mod c_item;
#[path = "c_item_api/globals_and_inventory.rs"]
mod globals_and_inventory;
#[path = "c_item_api/support.rs"]
mod support;

#[test]
fn c_equipment_set_count_defaults_to_zero() {
    let env = support::env();
    let count: i32 = env
        .eval("return C_EquipmentSet.GetNumEquipmentSets()")
        .unwrap();
    assert_eq!(count, 0);
}

#[test]
fn get_equipment_set_info_returns_saved_set_summary() {
    let env = support::env();
    let info: (String, i64, i64, bool, i64, i64, i64, i64, i64) = env
        .eval(
            "C_EquipmentSet.CreateEquipmentSet('Default Gear', '12345'); \
             local setID = C_EquipmentSet.GetEquipmentSetID('Default Gear'); \
             return C_EquipmentSet.GetEquipmentSetInfo(setID)",
        )
        .unwrap();

    let expected = if cfg!(any(
        feature = "client-retail",
        feature = "client-wowforever"
    )) {
        ("Default Gear".to_string(), 12345, 1, true, 15, 15, 0, 0, 0)
    } else {
        ("Default Gear".to_string(), 12345, 1, false, 15, 0, 15, 0, 0)
    };
    assert_eq!(info, expected);
}

#[test]
fn use_equipment_set_updates_equipped_inventory_items() {
    let env = support::env();
    if cfg!(any(feature = "client-retail", feature = "client-wrath")) {
        env.exec(SAVED_EQUIPMENT_TRANSFER).unwrap();
        return;
    }
    let equipped_id: i64 = env
        .eval(
            "C_EquipmentSet.CreateEquipmentSet('Default Gear', ''); \
             local setID = C_EquipmentSet.GetEquipmentSetID('Default Gear'); \
             A_Admin.EquipItem(1, 229181); \
             C_EquipmentSet.UseEquipmentSet(setID); \
             return GetInventoryItemID('player', 1)",
        )
        .unwrap();
    assert_eq!(equipped_id, 211993);
}

/// These clients equip the saved copy that the player carries. Wrath has no `C_Container`
/// in its own API.
const SAVED_EQUIPMENT_TRANSFER: &str = r#"
    local container = GetContainerItemID and PickupContainerItem and _G or C_Container
    A_Admin.ClearBags()
    C_EquipmentSet.CreateEquipmentSet('Default Gear', '')
    local setID = C_EquipmentSet.GetEquipmentSetID('Default Gear')
    PickupInventoryItem(1)
    container.PickupContainerItem(0, 1)
    assert(container.GetContainerItemID(0, 1) == 211993)
    A_Admin.EquipItem(1, 229181)
    assert(C_EquipmentSet.UseEquipmentSet(setID))
    assert(GetInventoryItemID('player', 1) == 211993)
    assert(container.GetContainerItemID(0, 1) == 229181)
"#;

#[test]
fn equipment_set_unsupplied_locks_respect_profile_contract() {
    use wow_ui_sim::client_profile::{ACTIVE, ClientProfile};
    let env = support::env();
    let result = env.eval::<bool>(
        "C_EquipmentSet.CreateEquipmentSet('Default Gear', ''); \
         local setID = C_EquipmentSet.GetEquipmentSetID('Default Gear'); \
         return C_EquipmentSet.EquipmentSetContainsLockedItems(setID)",
    );
    match ACTIVE {
        ClientProfile::Retail
        | ClientProfile::Ptr
        | ClientProfile::WowForever
        | ClientProfile::Mists => {
            let message = result.unwrap_err().to_string();
            assert!(
                message.contains("native-unknown: C_EquipmentSet.EquipmentSetContainsLockedItems")
            );
            assert!(message.contains("no supplied lock observation"));
        }
        ClientProfile::Wrath | ClientProfile::Era | ClientProfile::Anniversary => {
            assert!(
                !result.unwrap(),
                "excluded profiles retain their legacy default"
            );
        }
    }
}
