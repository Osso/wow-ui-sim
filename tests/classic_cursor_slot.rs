//! Picking up an item on a classic client highlights the slot it fits.
#![cfg(any(
    feature = "client-wrath",
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary"
))]

use crate::common;
use common::panel_fixtures::{clear_recorded_lua_errors, recorded_lua_errors, setup_env};

/// Gnoll Casting Gloves fit the hands slot (10) only.
const PICKUP: &str = r#"
    A_Admin.ClearBags()
    A_Admin.AddBagItem(0, 1, 892, 1)
    local pickup = (C_Container and C_Container.PickupContainerItem) or PickupContainerItem
    pickup(0, 1)
    assert(CursorCanGoInSlot(10), "hands")
    assert(not CursorCanGoInSlot(1) and not CursorCanGoInSlot(0), "other slots")
    ClearCursor()
    assert(not CursorCanGoInSlot(10), "empty cursor")
"#;

#[test]
fn a_held_item_fits_only_its_slot_and_raises_no_error() {
    common::with_timeout(120, || {
        let env = setup_env();
        clear_recorded_lua_errors(&env);
        env.exec(PICKUP).unwrap();
        let errors = recorded_lua_errors(&env);
        assert!(errors.is_empty(), "pickup errors: {}", errors.join("\n"));
    });
}

/// Carried bag slots are 20..23 on Wrath and 31..34 elsewhere.
const HOLD_A_BAG: &str = r#"
    A_Admin.ClearBags()
    A_Admin.AddBagItem(0, 1, 4500, 1)
    local pickup = (C_Container and C_Container.PickupContainerItem) or PickupContainerItem
    pickup(0, 1)
    local toInventory = (C_Container and C_Container.ContainerIDToInventoryID)
        or ContainerIDToInventoryID
    assert(CursorCanGoInSlot(toInventory(1)), "bag slot")
    assert(not CursorCanGoInSlot(10), "hands")
    ClearCursor()
"#;

#[test]
fn a_held_bag_fits_the_bag_slot_of_the_client() {
    common::with_timeout(120, || {
        let env = setup_env();
        env.exec(HOLD_A_BAG).unwrap();
    });
}
