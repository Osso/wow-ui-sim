//! Integration tests for `src/lua_api/globals/inventory_probes.rs`.

use wow_ui_sim::lua_api::WowLuaEnv;

use crate::common::event_log;

fn env() -> WowLuaEnv {
    WowLuaEnv::new().expect("WowLuaEnv init")
}

// ── IsInventoryItemLocked ─────────────────────────────────────────────────────

#[test]
fn is_inventory_item_locked_false_without_cursor_item() {
    let env = env();
    let b: bool = env.eval("return IsInventoryItemLocked(16)").unwrap();
    assert!(!b);
}

#[test]
fn is_inventory_item_locked_true_when_cursor_holds_that_slot() {
    let env = env();
    env.exec("A_Admin.EquipItem(16, 19019); PickupInventoryItem(16); assert(CursorHasItem())")
        .unwrap();
    let b: bool = env.eval("return IsInventoryItemLocked(16)").unwrap();
    assert!(b);
    // Different slot should still be false.
    let b: bool = env.eval("return IsInventoryItemLocked(5)").unwrap();
    assert!(!b);
}

#[test]
fn get_inventory_item_durability_returns_full_durability_for_equipped_items() {
    let env = env();
    {
        let mut st = env.state().borrow_mut();
        st.player
            .equipped_items
            .insert(16, wow_ui_sim::lua_api::state::EquippedItem::new(19019));
    }

    let (current, max): (i32, i32) = env
        .eval("return GetInventoryItemDurability(16)")
        .expect("GetInventoryItemDurability should be callable");
    assert_eq!((current, max), (100, 100));
}

/// Only PTR and Forever keep ammo outside the worn items (`docs/specs/ammo-slot.md`).
#[cfg(any(classic_client_api, feature = "client-wrath"))]
#[test]
fn supplied_ammo_counts_as_a_worn_item() {
    env()
        .exec(
            r#"
            local before = C_Item.GetItemCount(2512)
            A_Admin.EquipItem(0, 2512)
            assert(C_Item.GetItemCount(2512) == before + 1)
            A_Admin.UnequipItem(0)
            assert(C_Item.GetItemCount(2512) == before)
            "#,
        )
        .unwrap();
}

#[test]
fn get_inventory_item_durability_returns_nil_for_empty_slots() {
    let env = env();
    let has_value: bool = env
        .eval("return GetInventoryItemDurability(99) ~= nil")
        .expect("GetInventoryItemDurability should be callable");
    assert!(!has_value);
}

// ── IsEquippableItem / IsConsumableItem ───────────────────────────────────────

#[test]
fn is_equippable_item_follows_the_inventory_type() {
    let env = env();
    let function = if wow_ui_sim::client_profile::ACTIVE.has_legacy_item_globals() {
        "IsEquippableItem"
    } else {
        "C_Item.IsEquippableItem"
    };
    let b: bool = env.eval(&format!("return {function}(19019)")).unwrap();
    assert!(b);
    let b: bool = env.eval(&format!("return {function}(6948)")).unwrap();
    assert!(!b);
}

#[test]
fn is_consumable_item_reads_state_set() {
    let env = env();
    env.state().borrow_mut().consumable_items.insert(6948);
    let function = if wow_ui_sim::client_profile::ACTIVE.has_legacy_item_globals() {
        "IsConsumableItem"
    } else {
        "C_Item.IsConsumableItem"
    };
    let b: bool = env.eval(&format!("return {function}(6948)")).unwrap();
    assert!(b);
    let b: bool = env.eval(&format!("return {function}(19019)")).unwrap();
    assert!(!b);
}

// ── CanLootUnit ───────────────────────────────────────────────────────────────

#[test]
fn can_loot_unit_requires_dead_enemy_target() {
    let env = env();
    let b: bool = env.eval(r#"return CanLootUnit("target")"#).unwrap();
    assert!(!b, "with no target the probe is false");

    // Admin test helper: seed an enemy target at 0 HP.
    use wow_ui_sim::lua_api::state::TargetInfo;
    env.state().borrow_mut().current_target = Some(TargetInfo {
        unit_id: "target".into(),
        name: "Quilboar".into(),
        health: 0,
        health_max: 100,
        power: 0,
        power_max: 0,
        power_type: 0,
        power_type_name: "MANA".into(),
        is_player: false,
        is_enemy: true,
        guid: "Creature-0-0".into(),
        level: 10,
        class_index: 1,
        classification: "normal".into(),
        creature_type: "Humanoid".into(),
        race_index: None,
        reaction: 2,
        has_vehicle_ui: false,
        interaction: Default::default(),
    });
    let b: bool = env.eval(r#"return CanLootUnit("target")"#).unwrap();
    assert!(b);
}

// ── CanMerchant ───────────────────────────────────────────────────────────────

#[test]
#[cfg(not(modern_retail_api))]
fn can_merchant_tracks_merchant_frame_flag() {
    let env = env();
    let b: bool = env.eval("return CanMerchant()").unwrap();
    assert!(!b);
    env.state().borrow_mut().merchant_frame_open = true;
    let b: bool = env.eval("return CanMerchant()").unwrap();
    assert!(b);
}

// ── CanInspect ────────────────────────────────────────────────────────────────

#[test]
fn can_inspect_true_for_player_and_party_members() {
    let env = env();
    env.state().borrow_mut().party_group_active = true;
    let b_player: bool = env.eval(r#"return CanInspect("player")"#).unwrap();
    let b_party: bool = env.eval(r#"return CanInspect("party1")"#).unwrap();
    assert!(b_player);
    assert!(b_party);
}

#[test]
fn can_inspect_false_for_empty_target() {
    let env = env();
    env.state().borrow_mut().current_target = None;
    let b: bool = env.eval(r#"return CanInspect("target")"#).unwrap();
    assert!(!b);
}

#[test]
fn notify_inspect_queues_inspect_ready_for_player_guid() {
    let env = env();
    // Blizzard_InspectUI accepts INSPECT_READY only for UnitGUID(InspectFrame.unit).
    let player_guid: String = env.eval(r#"return UnitGUID("player")"#).unwrap();
    event_log::install(&env);
    env.exec(r#"NotifyInspect("player")"#).unwrap();
    env.process_timers().unwrap();

    // Wrath reports the reply with its own event, which has no payload.
    let expected = if cfg!(feature = "client-wrath") {
        "INSPECT_TALENT_READY".to_string()
    } else {
        format!("INSPECT_READY|{player_guid}")
    };
    assert_eq!(event_log::take(&env), [expected]);
}

/// A bag button shows every count above 0.
#[cfg(modern_retail_api)]
#[test]
fn an_equipped_bag_has_no_count() {
    let env = env();
    env.state().borrow_mut().populate_shipped_scenario();
    let (item, count): (bool, i32) = env
        .eval(
            r#"
            local slot = C_Container.ContainerIDToInventoryID(1)
            return GetInventoryItemID("player", slot) ~= nil, GetInventoryItemCount("player", slot)
        "#,
        )
        .unwrap();
    assert!(item);
    assert_eq!(count, 0);
}

/// A quiver counts its arrows, an empty slot gives 1, and a slot that does not exist no value.
#[cfg(modern_retail_api)]
#[test]
fn inventory_item_count_depends_on_the_kind_of_slot() {
    // Class 11 in the item table of each modern client; most old quivers are plain bags on Retail.
    const QUIVER: u32 = 2002;
    let env = env();
    env.state().borrow_mut().populate_shipped_scenario();
    let slot: i32 = env
        .eval("return C_Container.ContainerIDToInventoryID(1)")
        .unwrap();
    {
        let mut state = env.state().borrow_mut();
        let bag = state.bag_info.get_mut(&1).expect("the first bag");
        bag.item_id = Some(QUIVER);
        bag.inventory_slot = Some(slot);
        state.player.equipped_items.remove(&slot);
        state.player.equipped_items.remove(&2);
    }
    env.exec(&format!(
        r##"
        A_Admin.ClearBags()
        A_Admin.AddBagItem(1, 1, 2512, 200)
        A_Admin.AddBagItem(1, 2, 2512, 50)
        assert(GetInventoryItemCount("player", {slot}) == 250)
        assert(GetInventoryItemCount("player", 5) == 1, "a worn item")
        assert(GetInventoryItemCount("player", 2) == 1, "an empty slot")
        assert(select("#", GetInventoryItemCount("player", 500)) == 0)
        "##
    ))
    .unwrap();
}

#[test]
fn notify_inspect_ignores_uninspectable_target() {
    let env = env();
    env.state().borrow_mut().current_target = None;
    let before = env.state().borrow().events.pending().len();
    env.exec(r#"NotifyInspect("target")"#).unwrap();
    let after = env.state().borrow().events.pending().len();
    assert_eq!(after, before);
}
