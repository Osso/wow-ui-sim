//! Retail's original container filter-menu consumer must observe the native
//! zero-return result when the bag's inventory slot is empty.

#[cfg(feature = "client-retail")]
use crate::common::blizzard_addon_harness::with_blizzard_addon_startup_shape;

#[cfg(feature = "client-retail")]
const ROOT: &str = "Blizzard_UIPanels_Game";

#[cfg(feature = "client-retail")]
#[test]
fn selected_container_filter_menu_uses_equipped_profession_bag_classification() {
    with_blizzard_addon_startup_shape(&[ROOT], &[], |env, loaded| {
        assert!(loaded.iter().any(|addon| addon == ROOT));
        env.exec(r#"A_Admin.SetGlobalObservations('{"professionBagItemIds":[21858]}')"#)
            .unwrap();
        let query = "return ContainerFrame_CanContainerUseFilterMenu(1)";
        let slot: i32 = env
            .eval("return C_Container.ContainerIDToInventoryID(1)")
            .unwrap();
        for (item, expected) in [(None, true), (Some(21858), false), (Some(21841), true)] {
            let mut sim = env.state().borrow_mut();
            let bag = sim.bag_info.get_mut(&1).unwrap();
            bag.inventory_slot = Some(slot);
            bag.item_id = item;
            drop(sim);
            let allowed: bool = env.eval(query).expect("original filter-menu query");
            assert_eq!(allowed, expected, "equipped bag item {item:?}");
        }
    });
}

#[cfg(all(feature = "optional-tests", feature = "client-retail"))]
#[test]
fn empty_bag_profession_check_returns_no_values_in_filter_menu_consumer() {
    with_blizzard_addon_startup_shape(&[ROOT], &[], |env, loaded| {
        assert!(loaded.iter().any(|addon| addon == ROOT));

        env.state()
            .borrow_mut()
            .bag_info
            .get_mut(&1)
            .unwrap()
            .item_id = None;
        let (return_count, can_use_filter_menu, consumer_called): (i64, bool, bool) = env
            .eval(EMPTY_BAG_FILTER_PROBE)
            .expect("the selected Retail container consumer should run");

        assert_eq!(
            return_count, 0,
            "an empty inventory slot has zero API returns"
        );
        assert!(can_use_filter_menu);
        assert!(consumer_called);
    });
}

#[cfg(all(feature = "optional-tests", feature = "client-retail"))]
const EMPTY_BAG_FILTER_PROBE: &str = r##"
                local inventorySlot = C_Container.ContainerIDToInventoryID(1)
                assert(inventorySlot ~= nil)
                assert(GetInventoryItemID("player", inventorySlot) == nil)

                local returnCount
                local calls = 0
                local original = IsInventoryItemProfessionBag
                local function observeReturns(...)
                    returnCount = select("#", ...)
                    return ...
                end
                IsInventoryItemProfessionBag = function(...)
                    calls = calls + 1
                    return observeReturns(original(...))
                end

                local canUseFilterMenu = ContainerFrame_CanContainerUseFilterMenu(1)
                return returnCount, canUseFilterMenu, calls == 1
                "##;
