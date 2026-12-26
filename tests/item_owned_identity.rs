//! Owned identities survive ordinary simulator inventory transfers.
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::lua_api::state::{BagItem, CursorInfo};

#[test]
fn identity_survives_bag_cursor_equipment_and_backpack_transfers() {
    let env = WowLuaEnv::new().unwrap();
    {
        let mut sim = env.state().borrow_mut();
        sim.bag_items.clear();
        sim.player.equipped_items.clear();
        sim.bag_items.insert(
            (0, 1),
            BagItem {
                item_id: 7005,
                stack_count: 1,
                hyperlink: None,
                durability: None,
                applied_transmog: None,
                owned_identity: Some(71),
            },
        );
    }
    env.exec("C_Container.PickupContainerItem(0, 1)").unwrap();
    assert!(matches!(
        env.state().borrow().cursor_item,
        Some(CursorInfo::Item {
            owned_identity: Some(71),
            ..
        })
    ));
    env.exec("EquipCursorItem(16)").unwrap();
    assert_eq!(
        env.state().borrow().player.equipped_items[&16].owned_identity,
        Some(71)
    );
    env.exec("PickupInventoryItem(16); PutItemInBackpack()")
        .unwrap();
    assert_eq!(
        env.state().borrow().bag_items[&(0, 1)].owned_identity,
        Some(71)
    );
}

#[test]
fn equipped_bag_alias_keeps_its_identity_through_a_canceled_pickup() {
    use wow_ui_sim::lua_api::state::EquippedItem;
    let env = WowLuaEnv::new().unwrap();
    // Slot 21 belongs to the second bag on Wrath, Era and Anniversary.
    let slot: i32 = env
        .eval("return (C_Container.ContainerIDToInventoryID or ContainerIDToInventoryID)(1)")
        .unwrap();
    {
        let mut sim = env.state().borrow_mut();
        let bag = sim.bag_info.get_mut(&1).unwrap();
        bag.item_id = Some(21841);
        bag.inventory_slot = Some(slot);
        bag.owned_identity = Some(71);
        sim.player.equipped_items.insert(
            slot,
            EquippedItem {
                owned_identity: Some(71),
                ..EquippedItem::new(21841)
            },
        );
    }
    env.exec(&format!("PickupInventoryItem({slot})")).unwrap();
    {
        let sim = env.state().borrow();
        // The held bag stays in its slot (clean room 172).
        assert_eq!(sim.bag_info[&1].owned_identity, Some(71));
        assert!(matches!(
            sim.cursor_item,
            Some(CursorInfo::Item {
                owned_identity: Some(71),
                ..
            })
        ));
    }
    env.exec(&format!("EquipCursorItem({slot})")).unwrap();
    let sim = env.state().borrow();
    assert_eq!(sim.player.equipped_items[&slot].owned_identity, Some(71));
    assert_eq!(sim.bag_info[&1].owned_identity, Some(71));
}
