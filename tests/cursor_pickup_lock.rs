//! A held item stays in its slot and is locked there (clean room 172, Retail and Mists).

use crate::common::event_log;
use wow_ui_sim::lua_api::WowLuaEnv;

/// Backpack: Hearthstone in slot 1, five Refreshing Spring Water in slot 2. Thunderfury is worn.
fn env() -> WowLuaEnv {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        A_Admin.ClearBags()
        A_Admin.AddBagItem(0, 1, 6948, 1)
        A_Admin.AddBagItem(0, 2, 159, 5)
        A_Admin.EquipItem(16, 19019)
        pickup = C_Container.PickupContainerItem

        function assertStack(slot, itemID, count, locked)
            local info = C_Container.GetContainerItemInfo(0, slot)
            if not itemID then
                assert(info == nil, 'slot ' .. slot .. ' is not empty')
                return
            end
            assert(info, 'slot ' .. slot .. ' is empty')
            assert(info.itemID == itemID and info.stackCount == count, info.itemID .. ' x' .. info.stackCount)
            assert(info.isLocked == locked, 'lock of slot ' .. slot)
        end
        "#,
    )
    .unwrap();
    event_log::install(&env);
    env
}

/// The events of `script` whose names start with one of `prefixes`.
fn events(env: &WowLuaEnv, script: &str, prefixes: &[&str]) -> Vec<String> {
    event_log::take(env);
    env.exec(script).unwrap();
    let mut events = event_log::take(env);
    events.retain(|event| prefixes.iter().any(|prefix| event.starts_with(prefix)));
    events
}

const LOCKS: &[&str] = &["ITEM_LOCK", "ITEM_UNLOCKED"];
const INVENTORY: &[&str] = &[
    "BAG_UPDATE",
    "PLAYER_EQUIPMENT_CHANGED",
    "UNIT_INVENTORY_CHANGED",
];

#[test]
fn a_held_bag_item_stays_in_its_locked_slot() {
    let env = env();
    env.exec(
        r#"
        local free = C_Container.GetContainerNumFreeSlots(0)
        pickup(0, 2)
        assert(CursorHasItem())
        assertStack(2, 159, 5, true)
        assertStack(1, 6948, 1, false)
        assert(C_Container.GetContainerNumFreeSlots(0) == free)
        assert(C_Item.GetItemCount(159) == 5)
        ClearCursor()
        assert(not CursorHasItem())
        assertStack(2, 159, 5, false)
        "#,
    )
    .unwrap();
}

#[test]
fn a_held_worn_item_stays_in_its_locked_slot() {
    let env = env();
    env.exec(
        r#"
        PickupInventoryItem(16)
        assert(CursorHasItem())
        assert(GetInventoryItemID('player', 16) == 19019 and IsInventoryItemLocked(16))
        PickupInventoryItem(16)
        assert(not CursorHasItem())
        assert(GetInventoryItemID('player', 16) == 19019 and not IsInventoryItemLocked(16))
        "#,
    )
    .unwrap();
}

#[test]
fn a_pickup_and_its_cancel_send_only_lock_events() {
    for (take, cancel, slot) in [
        ("pickup(0, 1)", "ClearCursor()", "0|1"),
        ("pickup(0, 1)", "pickup(0, 1)", "0|1"),
        (
            "C_Container.SplitContainerItem(0, 2, 2)",
            "pickup(0, 2)",
            "0|2",
        ),
        ("PickupInventoryItem(16)", "ClearCursor()", "16|nil"),
    ] {
        let env = env();
        let changed = format!("ITEM_LOCK_CHANGED|{slot}");
        let mut taken = vec![changed.clone()];
        // The Wrath interface code has no `ITEM_LOCKED`; its EquipmentManager uses `ITEM_UNLOCKED`.
        if !cfg!(feature = "client-wrath") {
            taken.push(format!("ITEM_LOCKED|{slot}"));
        }
        assert_eq!(events(&env, take, LOCKS), taken, "{take}");
        assert_eq!(
            events(&env, cancel, LOCKS),
            [changed, format!("ITEM_UNLOCKED|{slot}")],
            "{cancel}"
        );
        let both = format!("{take}; {cancel}");
        assert!(events(&env, &both, INVENTORY).is_empty(), "{both}");
    }
}

/// The other clients keep a `CURSOR_CHANGED` without arguments (named gap).
#[cfg(feature = "retail-12-1-5")]
#[test]
fn a_swap_reports_each_step_in_order() {
    const DRAG: &[&str] = &["ITEM_", "ACTIONBAR_", "CURSOR_"];
    let env = env();
    assert_eq!(
        events(&env, "pickup(0, 1)", DRAG),
        [
            "ACTIONBAR_SHOWGRID",
            "CURSOR_CHANGED|false|1|0|0",
            "ITEM_LOCK_CHANGED|0|1",
            "ITEM_LOCKED|0|1",
        ]
    );
    // The last four are the answer of the server. Its order is a simulator policy.
    assert_eq!(
        events(&env, "pickup(0, 2)", DRAG),
        [
            "ITEM_LOCK_CHANGED|0|2",
            "ITEM_LOCKED|0|2",
            "ACTIONBAR_HIDEGRID",
            "CURSOR_CHANGED|true|0|1|0",
            "ITEM_LOCK_CHANGED|0|1",
            "ITEM_UNLOCKED|0|1",
            "ITEM_LOCK_CHANGED|0|2",
            "ITEM_UNLOCKED|0|2",
        ]
    );
}

#[test]
fn a_swap_puts_the_displaced_item_into_the_source_slot() {
    let env = env();
    env.exec(
        r#"
        pickup(0, 1)
        pickup(0, 2)
        assert(not CursorHasItem())
        assertStack(1, 159, 5, false)
        assertStack(2, 6948, 1, false)
        "#,
    )
    .unwrap();
}

#[test]
fn a_split_part_leaves_the_stack_at_the_drop() {
    let env = env();
    env.exec(
        r#"
        C_Container.SplitContainerItem(0, 2, 2)
        assertStack(2, 159, 5, true)
        pickup(0, 4)
        assert(not CursorHasItem())
        assertStack(2, 159, 3, false)
        assertStack(4, 159, 2, false)
        "#,
    )
    .unwrap();
}

/// VERIFIED (clean room 270): the drop of a split stack does not read the lock of the bag item.
/// INFERRED: the server merges the stacks. The target keeps its lock.
#[cfg(feature = "client-retail")]
#[test]
fn a_split_stack_goes_on_a_locked_bag_item() {
    let env = env();
    env.exec(
        r#"
        A_Admin.AddBagItem(0, 3, 159, 5)
        C_Item.LockItem({ bagID = 0, slotIndex = 3 })
        pickup(0, 2)
        pickup(0, 3)
        assert(CursorHasItem(), 'a whole stack stays on the cursor')
        ClearCursor()
        C_Container.SplitContainerItem(0, 2, 2)
        pickup(0, 3)
        assert(not CursorHasItem())
        assertStack(2, 159, 3, false)
        assertStack(3, 159, 7, true)
        "#,
    )
    .unwrap();
}

/// VERIFIED (clean room 172): a pickup of a locked slot does nothing and reports no error.
#[test]
fn a_locked_slot_gives_nothing() {
    let env = env();
    env.exec("pickup(0, 1); ClickSendMailItemButton(1); assert(HasSendMailItem(1))")
        .unwrap();
    let all = events(&env, "pickup(0, 1)", &[""]);
    assert!(all.is_empty(), "{all:?}");
    env.exec("assert(not CursorHasItem()); assertStack(1, 6948, 1, true)")
        .unwrap();
}

/// The accepted uses: from an equipment slot and from a bag.
fn uses(env: &WowLuaEnv) -> (usize, usize) {
    let sim = env.state().borrow();
    let actions = &sim.container_actions;
    (
        actions.equipped_use_requests.len(),
        actions.use_requests.len(),
    )
}

fn env_with_usable_items() -> WowLuaEnv {
    let env = env();
    let usable = [19019, 6948, 159, 18820];
    env.state()
        .borrow_mut()
        .container_actions
        .usable_items
        .extend(usable);
    env
}

/// VERIFIED (answer 260, Retail and Mists): a use from the bag reads the lock before the cursor.
#[test]
fn a_held_item_cannot_be_used() {
    let env = env_with_usable_items();
    env.exec("pickup(0, 1)").unwrap();
    let all = events(&env, "C_Container.UseContainerItem(0, 1)", &[""]);
    assert!(all.is_empty(), "{all:?}");
    assert_eq!(uses(&env), (0, 0));
    env.exec("assert(CursorHasItem()); assertStack(1, 6948, 1, true); ClearCursor()")
        .unwrap();
    env.exec("C_Container.UseContainerItem(0, 1)").unwrap();
    assert_eq!(uses(&env), (0, 1));
}

/// VERIFIED (answer 260, Retail and Mists): a use by equipment slot clears the cursor first.
#[test]
fn a_use_by_equipment_slot_clears_the_cursor_first() {
    for (take, slot) in [
        ("PickupInventoryItem(16)", "16|nil"),
        ("pickup(0, 1)", "0|1"),
    ] {
        let env = env_with_usable_items();
        env.exec(take).unwrap();
        let seen = events(&env, "UseInventoryItem(16)", &["ITEM_", "CURSOR_CHANGED"]);
        assert_eq!(seen.len(), 3, "{take}: {seen:?}");
        assert_eq!(seen[0], format!("ITEM_LOCK_CHANGED|{slot}"), "{take}");
        assert_eq!(seen[1], format!("ITEM_UNLOCKED|{slot}"), "{take}");
        assert!(seen[2].starts_with("CURSOR_CHANGED"), "{take}: {seen:?}");
        env.exec("assert(not CursorHasItem())").unwrap();
        assert_eq!(uses(&env), (1, 0), "{take}");
    }
}

/// Wrath has item use by name only as a global.
const USE_ITEM_BY_NAME: &str = if cfg!(feature = "client-wrath") {
    "UseItemByName"
} else {
    "C_Item.UseItemByName"
};

/// VERIFIED (answer 260, Retail and Mists): the search takes the first match without a look at the
/// lock. The trinket 18820 has a use effect, so the Classic clients refuse it when it is free.
#[test]
fn a_use_by_name_stops_at_a_held_first_match() {
    let env = env_with_usable_items();
    env.exec("A_Admin.AddBagItem(0, 3, 159, 5); A_Admin.AddBagItem(0, 4, 18820, 1)")
        .unwrap();
    for (slot, item) in [(2, 159), (4, 18820)] {
        env.exec(&format!("pickup(0, {slot})")).unwrap();
        let all = events(&env, &format!("{USE_ITEM_BY_NAME}({item})"), &[""]);
        assert!(all.is_empty(), "{item}: {all:?}");
        assert_eq!(uses(&env), (0, 0), "{item}");
        env.exec("assert(CursorHasItem()); ClearCursor()").unwrap();
    }
    env.exec(&format!("pickup(0, 3); {USE_ITEM_BY_NAME}(159)"))
        .unwrap();
    let used: Vec<_> = {
        let sim = env.state().borrow();
        let requests = sim.container_actions.use_requests.iter();
        requests.map(|used| (used.bag, used.slot)).collect()
    };
    assert_eq!(used, [(0, 2)], "INFERRED: a free first match is used");
}

#[test]
fn a_consumer_takes_the_held_item_out_of_its_slot_once() {
    let env = env();
    env.exec(
        r#"
        C_Container.SplitContainerItem(0, 2, 2)
        DeleteCursorItem()
        assert(not CursorHasItem())
        assertStack(2, 159, 3, false)

        InitiateTrade('Jaina')
        pickup(0, 2)
        ClickTradeButton(1)
        assert(not CursorHasItem())
        assertStack(2, nil)
        CancelTrade()
        assertStack(2, 159, 3, false)
        "#,
    )
    .unwrap();
}

/// INFERRED: the cursor only refers to the item, so a drop cannot create it again.
#[test]
fn an_item_that_left_its_slot_cannot_be_dropped() {
    for drop in [
        "pickup(0, 4)",
        "PutItemInBackpack()",
        "EquipCursorItem(1)",
        "DeleteCursorItem()",
        "ClearCursor()",
    ] {
        let env = env();
        env.exec("pickup(0, 1); A_Admin.RemoveBagItem(0, 1)")
            .unwrap();
        env.exec(drop).unwrap();
        env.exec("ClearCursor(); assert(not CursorHasItem())")
            .unwrap();
        let sim = env.state().borrow();
        let bags = sim.bag_items.values();
        assert!(
            !bags.map(|item| item.item_id).any(|id| id == 6948),
            "{drop}"
        );
        let mut worn = sim.player.equipped_items.values();
        assert!(!worn.any(|item| item.item_id == 6948), "{drop}");
    }
}

/// VERIFIED (clean room 172, Retail and Mists): the second value says that the slot is empty.
#[test]
fn an_equipment_event_says_if_the_slot_is_empty() {
    const EQUIPMENT: &[&str] = &["PLAYER_EQUIPMENT_CHANGED"];
    let env = env();
    assert_eq!(
        events(&env, "PickupInventoryItem(16); pickup(0, 4)", EQUIPMENT),
        ["PLAYER_EQUIPMENT_CHANGED|16|true"]
    );
    assert_eq!(
        events(&env, "pickup(0, 4); PickupInventoryItem(16)", EQUIPMENT),
        ["PLAYER_EQUIPMENT_CHANGED|16|false"]
    );
}

/// A second stack of five Refreshing Spring Water in slot 3. Slots 2 and 3 have the identities
/// 92 and 93.
fn env_with_two_named_stacks() -> WowLuaEnv {
    let env = env();
    env.exec("A_Admin.AddBagItem(0, 3, 159, 5)").unwrap();
    {
        let mut sim = env.state().borrow_mut();
        for (slot, identity) in [(2, 92), (3, 93)] {
            sim.bag_items.get_mut(&(0, slot)).unwrap().owned_identity = Some(identity);
            sim.item_equip.inputs.insert(identity, Default::default());
        }
    }
    env
}

fn identity(env: &WowLuaEnv, slot: i32) -> Option<u64> {
    env.state()
        .borrow()
        .bag_items
        .get(&(0, slot))?
        .owned_identity
}

/// INFERRED: each native item has a GUID, and stacks merge.
#[test]
fn stacks_with_an_identity_merge_and_the_source_leaves_no_record() {
    let env = env_with_two_named_stacks();
    env.exec("C_Container.SplitContainerItem(0, 2, 2); pickup(0, 3)")
        .unwrap();
    env.exec("assertStack(2, 159, 3, false); assertStack(3, 159, 7, false)")
        .unwrap();
    assert_eq!((identity(&env, 2), identity(&env, 3)), (Some(92), Some(93)));
    env.exec("pickup(0, 2); pickup(0, 3); assertStack(2); assertStack(3, 159, 10, false)")
        .unwrap();
    assert_eq!(identity(&env, 3), Some(93));
    let sim = env.state().borrow();
    assert!(!sim.item_equip.inputs.contains_key(&92));
    assert!(sim.item_equip.inputs.contains_key(&93));
}

#[test]
fn a_bound_or_refundable_stack_does_not_merge_with_another() {
    use wow_ui_sim::c_api::container_purchase::PurchaseRecord;
    for refundable in [false, true] {
        let env = env_with_two_named_stacks();
        {
            let mut sim = env.state().borrow_mut();
            if refundable {
                let record = PurchaseRecord::default();
                sim.purchase_inputs.records.insert(92, record);
            } else {
                sim.item_equip.inputs.get_mut(&92).unwrap().bound_marker = 1;
            }
        }
        env.exec("C_Container.SplitContainerItem(0, 2, 2); pickup(0, 3)")
            .unwrap();
        env.exec("assertStack(2, 159, 5, false); assertStack(3, 159, 5, false)")
            .unwrap();
        env.exec("pickup(0, 2); pickup(0, 3)").unwrap();
        assert_eq!((identity(&env, 2), identity(&env, 3)), (Some(93), Some(92)));
    }
}

#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
#[test]
fn a_lock_that_ended_does_not_stop_a_merge() {
    let env = env();
    env.exec(
        r#"
        A_Admin.AddBagItem(0, 3, 159, 5)
        for slot = 2, 3 do
            C_Item.LockItem({ bagID = 0, slotIndex = slot })
            C_Item.UnlockItem({ bagID = 0, slotIndex = slot })
        end
        C_Container.SplitContainerItem(0, 2, 2)
        pickup(0, 3)
        assertStack(2, 159, 3, false)
        assertStack(3, 159, 7, false)
        pickup(0, 2)
        pickup(0, 3)
        assert(not CursorHasItem())
        assertStack(2)
        assertStack(3, 159, 10, false)
        "#,
    )
    .unwrap();
}
