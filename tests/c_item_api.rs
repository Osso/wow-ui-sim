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

    let expected = if cfg!(feature = "client-wowforever") {
        ("Default Gear".to_string(), 12345, 1, true, 8, 8, 0, 0, 0)
    } else if cfg!(feature = "retail-12-1-5") {
        ("Default Gear".to_string(), 12345, 1, true, 15, 15, 0, 0, 0)
    } else {
        ("Default Gear".to_string(), 12345, 1, false, 15, 0, 15, 0, 0)
    };
    assert_eq!(info, expected);
}

#[test]
fn use_equipment_set_updates_equipped_inventory_items() {
    let env = support::env();
    env.exec(SAVED_EQUIPMENT_TRANSFER).unwrap();
}

/// A set equips the saved copy that the player carries. Wrath has no `C_Container`
/// in its own API.
const SAVED_EQUIPMENT_TRANSFER: &str = r#"
    local container = GetContainerItemID and PickupContainerItem and _G or C_Container
    A_Admin.ClearBags()
    A_Admin.EquipItem(1, 12640)
    C_EquipmentSet.CreateEquipmentSet('Default Gear', '')
    local setID = C_EquipmentSet.GetEquipmentSetID('Default Gear')
    PickupInventoryItem(1)
    container.PickupContainerItem(0, 1)
    assert(container.GetContainerItemID(0, 1) == 12640)
    A_Admin.EquipItem(1, 17193)
    assert(C_EquipmentSet.UseEquipmentSet(setID))
    assert(GetInventoryItemID('player', 1) == 12640)
    assert(container.GetContainerItemID(0, 1) == 17193)
"#;

#[test]
fn equipment_set_without_supplied_locks_is_not_locked() {
    let env = support::env();
    let locked: bool = env
        .eval(
            "C_EquipmentSet.CreateEquipmentSet('Default Gear', ''); \
             local setID = C_EquipmentSet.GetEquipmentSetID('Default Gear'); \
             return C_EquipmentSet.EquipmentSetContainsLockedItems(setID)",
        )
        .unwrap();
    assert!(!locked);
}

/// VERIFIED on Mists (clean room request 118); INFERRED on the other clients.
#[test]
fn equipment_set_is_locked_while_an_item_is_on_the_cursor_or_in_the_mail() {
    let env = support::env();
    env.exec(
        r#"
        local container = GetContainerItemID and PickupContainerItem and _G or C_Container
        A_Admin.ClearBags()
        C_EquipmentSet.CreateEquipmentSet('Default Gear', '')
        local setID = C_EquipmentSet.GetEquipmentSetID('Default Gear')
        local function isLocked() return C_EquipmentSet.EquipmentSetContainsLockedItems(setID) end
        local worn = GetInventoryItemID('player', 5)
        PickupInventoryItem(5)
        container.PickupContainerItem(0, 1)
        assert(worn and container.GetContainerItemID(0, 1) == worn and isLocked() == false, 'in the bag')
        container.PickupContainerItem(0, 1)
        assert(isLocked() == true, 'on the cursor')
        ClickSendMailItemButton(1)
        assert(HasSendMailItem(1) and isLocked() == true, 'in the mail')
        ClearSendMail()
        assert(isLocked() == false, 'mail cleared')
        "#,
    )
    .unwrap();
}
