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
