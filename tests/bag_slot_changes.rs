//! A bag that leaves its bag slot leaves no item and no size behind.
//! See `docs/specs/classic-bags-bank.md`.

use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::lua_api::state::BagItem;

/// Small Red Pouch, six slots in every client build.
const POUCH: u32 = 5571;
const LINEN_CLOTH: u32 = 2589;

const HELPERS: &str = r#"
first = C_Container.ContainerIDToInventoryID(1)
second = C_Container.ContainerIDToInventoryID(2)
function assertSlot(bag, item, size)
    local slot = C_Container.ContainerIDToInventoryID(bag)
    local id, link = GetInventoryItemID("player", slot), GetInventoryItemLink("player", slot)
    assert(id == item, "bag "..bag.." item "..tostring(id))
    assert((link ~= nil) == (item ~= nil), "bag "..bag.." link "..tostring(link))
    local slots = C_Container.GetContainerNumSlots(bag)
    assert(slots == size, "bag "..bag.." size "..tostring(slots))
end
function assertCount(item, expected)
    local count = C_Item.GetItemCount(item)
    assert(count == expected, "count of "..item..": "..tostring(count))
end
"#;

fn stack(item_id: u32) -> BagItem {
    BagItem {
        owned_identity: None,
        item_id,
        stack_count: 1,
        hyperlink: None,
        durability: None,
        applied_transmog: None,
    }
}

/// Backpack slot 1 holds the pouch; the four bags of the character are empty.
fn env_with_pouch() -> WowLuaEnv {
    let env = WowLuaEnv::new().unwrap();
    {
        let state = env.state();
        let mut sim = state.borrow_mut();
        sim.bag_items.clear();
        // The item catalog lacks the pouch, so it brings its own link.
        let pouch = BagItem {
            hyperlink: Some(format!("|Hitem:{POUCH}:::::::|h[Small Red Pouch]|h")),
            ..stack(POUCH)
        };
        sim.bag_items.insert((0, 1), pouch);
    }
    env.exec(HELPERS).unwrap();
    env
}

#[test]
fn a_bag_taken_off_leaves_an_empty_slot() {
    let env = env_with_pouch();
    env.exec(
        r#"
        local worn = C_Item.GetItemCount(4500)
        assertSlot(1, 4500, 16)
        PickupInventoryItem(first)
        assert(CursorHasItem())
        -- A held bag stays in its slot (clean room 172).
        assertSlot(1, 4500, 16)
        assertCount(4500, worn)

        C_Container.PickupContainerItem(0, 2)
        assert(not CursorHasItem())
        assertSlot(1, nil, 0)
        assertCount(4500, worn)

        C_Container.PickupContainerItem(0, 1)
        PickupInventoryItem(first)
        assert(not CursorHasItem())
        assertSlot(1, 5571, 6)
        assertCount(5571, 1)
        "#,
    )
    .unwrap();
}

#[test]
fn two_bags_change_places() {
    let env = env_with_pouch();
    env.exec(
        r#"
        local other = GetInventoryItemID("player", second)
        local bags = C_Item.GetItemCount(other)
        C_Container.PickupContainerItem(0, 1)
        PickupInventoryItem(first)
        assert(not CursorHasItem())
        assert(C_Container.GetContainerItemID(0, 1) == 4500)
        local worn = C_Item.GetItemCount(other)

        PickupInventoryItem(first)
        PickupInventoryItem(second)
        assert(not CursorHasItem())
        assertSlot(1, other, 16)
        assertSlot(2, 5571, 6)
        assertCount(5571, 1)
        assertCount(other, worn)
        assert(worn == bags, "a bag got lost")
        "#,
    )
    .unwrap();
}

#[test]
fn a_destroyed_bag_is_gone() {
    let env = env_with_pouch();
    env.exec(
        r#"
        local worn = C_Item.GetItemCount(4500)
        PickupInventoryItem(first)
        DeleteCursorItem()
        assertSlot(1, nil, 0)
        assertCount(4500, worn - 1)
        "#,
    )
    .unwrap();
}

/// INFERRED: the slot keeps a bag with contents.
#[test]
fn no_bag_and_no_contents_get_lost() {
    let env = env_with_pouch();
    env.state()
        .borrow_mut()
        .bag_items
        .insert((1, 3), stack(LINEN_CLOTH));
    env.exec(
        r#"
        PickupInventoryItem(first)
        assert(not CursorHasItem())
        C_Container.PickupContainerItem(0, 1)
        PickupInventoryItem(first)
        assert(CursorHasItem())
        assertSlot(1, 4500, 16)
        assertCount(2589, 1)
        C_Container.PickupContainerItem(0, 1)

        local other = GetInventoryItemID("player", second)
        PickupInventoryItem(second)
        assert(CursorHasItem())
        assertSlot(2, other, 16)
        ClearCursor()
        assert(not CursorHasItem())
        assertSlot(2, other, 16)
        "#,
    )
    .unwrap();
}

#[test]
fn a_held_item_drops_into_the_bag_of_a_bag_slot() {
    let env = env_with_pouch();
    env.state()
        .borrow_mut()
        .bag_items
        .insert((0, 5), stack(LINEN_CLOTH));
    env.exec(
        r#"
        C_Container.PickupContainerItem(0, 5)
        assert(PutItemInBag(second))
        assert(not CursorHasItem())
        assert(C_Container.GetContainerItemID(2, 1) == 2589)
        "#,
    )
    .unwrap();
}

#[cfg(not(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
)))]
#[test]
fn a_bank_bag_taken_off_leaves_an_empty_slot() {
    let env = env_with_pouch();
    env.state().borrow_mut().bank_purchased_slots = 1;
    env.exec(
        r#"
        local bankSlot = C_Container.ContainerIDToInventoryID(5)
        C_Container.PickupContainerItem(0, 1)
        PickupInventoryItem(bankSlot)
        assertSlot(5, 5571, 6)
        assertCount(5571, 0)
        assert(C_Item.GetItemCount(5571, true) == 1)
        PickupInventoryItem(bankSlot)
        C_Container.PickupContainerItem(0, 1)
        assertSlot(5, nil, 0)
        assertCount(5571, 1)
        "#,
    )
    .unwrap();
}

/// 176398 is a reagent bag, the pouch an ordinary bag.
#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
#[test]
fn the_reagent_bag_slot_takes_only_a_reagent_bag() {
    let env = env_with_pouch();
    env.state()
        .borrow_mut()
        .bag_items
        .insert((0, 2), stack(176398));
    env.exec(
        r#"
        local reagentSlot = C_Container.ContainerIDToInventoryID(5)
        assert(first == 31 and reagentSlot == 35)
        assert(C_Container.ContainerIDToInventoryID(6) == nil, "a bank tab is not in a bag slot")
        C_Container.PickupContainerItem(0, 1)
        PutItemInBag(reagentSlot)
        assert(CursorHasItem() and C_Container.GetContainerNumSlots(5) == 0)
        ClearCursor()
        C_Container.PickupContainerItem(0, 2)
        PutItemInBag(first)
        assert(CursorHasItem(), "a reagent bag does not fit an ordinary slot")
        PutItemInBag(reagentSlot)
        assert(not CursorHasItem() and C_Container.GetContainerNumSlots(5) > 0)
        "#,
    )
    .unwrap();
}
