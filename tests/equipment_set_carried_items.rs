//! Using a set moves carried items on the clients with `C_EquipmentSet` and error numbers.
//! Wrath has the same cases in `wrath_character_pane.rs`.
#![cfg(any(
    feature = "client-ptr",
    feature = "client-mists",
    feature = "client-wowforever"
))]

use crate::common;

/// Runs `body` with a set "Tank" that saves a head item and an empty neck slot. The bags are
/// empty, and `errors` collects the texts of the original UIErrorsFrame.
fn use_saved_set(body: &str) {
    common::panel_fixtures::setup_env()
        .exec(&format!(
            r#"
            local HEAD, NECK, SAVED, OTHER_HEAD, OTHER_NECK = 1, 2, 211993, 229181, 211996
            local HEARTHSTONE = 6948
            local bagItem = C_Container.GetContainerItemID
            local function worn(slot) return GetInventoryItemID("player", slot) end
            local errors = {{}}
            hooksecurefunc(UIErrorsFrame, "AddMessage", function(_, text) errors[#errors + 1] = text end)
            A_Admin.ClearBags()
            A_Admin.EquipItem(HEAD, SAVED)
            A_Admin.UnequipItem(NECK)
            C_EquipmentSet.CreateEquipmentSet("Tank", "12345")
            local setID = C_EquipmentSet.GetEquipmentSetID("Tank")
            {body}
            "#
        ))
        .expect("use a saved set");
}

#[test]
fn using_a_set_puts_the_old_items_into_the_bags() {
    use_saved_set(
        r#"
        PickupInventoryItem(HEAD)
        C_Container.PickupContainerItem(0, 3)
        assert(bagItem(0, 3) == SAVED and not worn(HEAD))
        A_Admin.EquipItem(HEAD, OTHER_HEAD)
        A_Admin.EquipItem(NECK, OTHER_NECK)

        assert(C_EquipmentSet.UseEquipmentSet(setID))
        assert(worn(HEAD) == SAVED, "the saved item is worn")
        assert(bagItem(0, 3) == OTHER_HEAD, "the old item takes its place")
        assert(not worn(NECK) and bagItem(0, 1) == OTHER_NECK, "the empty slot is empty")
        assert(#errors == 0, errors[1])
        "#,
    );
}

#[test]
fn full_bags_stop_the_whole_set_with_the_client_error() {
    use_saved_set(
        r#"
        PickupInventoryItem(HEAD)
        C_Container.PickupContainerItem(0, 3)
        for bag = 0, 4 do
            for slot = 1, C_Container.GetContainerNumSlots(bag) do
                if not bagItem(bag, slot) then A_Admin.AddBagItem(bag, slot, HEARTHSTONE) end
            end
        end
        A_Admin.EquipItem(HEAD, OTHER_HEAD)
        A_Admin.EquipItem(NECK, OTHER_NECK)
        assert(bagItem(0, 3) == SAVED, "fixture: the saved item is in a full bag")

        assert(not C_EquipmentSet.UseEquipmentSet(setID))
        assert(worn(HEAD) == OTHER_HEAD and worn(NECK) == OTHER_NECK, "nothing moves")
        assert(bagItem(0, 3) == SAVED, "the saved item stays in the bag")
        assert(#errors == 1 and errors[1] == ERR_EQUIPMENT_MANAGER_BAGS_FULL, tostring(errors[1]))
        "#,
    );
}

#[test]
fn a_missing_saved_item_keeps_the_worn_item() {
    use_saved_set(
        r#"
        A_Admin.EquipItem(HEAD, OTHER_HEAD)
        assert(C_EquipmentSet.UseEquipmentSet(setID))
        assert(worn(HEAD) == OTHER_HEAD, "no item comes from nothing")
        assert(errors[1] == ERR_EQUIPMENT_MANAGER_MISSING_ITEM_S:format("Tank"), tostring(errors[1]))
        "#,
    );
}

/// Forever saves the instance (R88h218), so another copy of the item is not the saved one.
#[cfg(feature = "client-wowforever")]
#[test]
fn another_copy_is_not_the_saved_item() {
    use_saved_set(
        r#"
        A_Admin.EquipItem(HEAD, OTHER_HEAD)
        A_Admin.AddBagItem(0, 1, SAVED)
        C_EquipmentSet.UseEquipmentSet(setID)
        assert(worn(HEAD) == OTHER_HEAD and bagItem(0, 1) == SAVED)
        assert(errors[1] == ERR_EQUIPMENT_MANAGER_MISSING_ITEM_S:format("Tank"), tostring(errors[1]))
        "#,
    );
}
