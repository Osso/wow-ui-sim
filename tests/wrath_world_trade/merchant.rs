use super::{bag_count, open_env, run};

#[test]
fn merchant_window_lists_prices_and_buys_on_right_click() {
    let env = open_env();
    run(
        &env,
        r#"
        A_Admin.ClearBags()
        A_Admin.SetMoney(10000)
        A_Admin.SetMerchantItems({ 159, 2840 })
        A_Admin.SetMerchantOfferCost(1, 25)
        A_Admin.SetMerchantOfferCost(2, 100)
        A_Admin.OpenMerchant(false, "Innkeeper Farley", 295)
        assert(MerchantFrame:IsVisible(), "merchant window")
        assert(MerchantNameText:GetText() == "Innkeeper Farley", MerchantNameText:GetText())
        assert(MerchantItem1Name:GetText() == "Refreshing Spring Water", MerchantItem1Name:GetText())
        assert(MerchantItem2Name:GetText() == "Copper Bar", MerchantItem2Name:GetText())
        assert(select(3, GetMerchantItemInfo(2)) == 100)
        "#,
    );
    run(
        &env,
        r#"
        MerchantItem1ItemButton:Click("RightButton")
        assert(GetMoney() == 9975, GetMoney())
        assert(GetItemCount(159) == 1, "add-ons read the count from the global")
        "#,
    );
    assert_eq!(bag_count(&env, 159), 1, "bought item");
}

#[test]
fn merchant_buys_a_bag_item_and_sells_it_back() {
    let env = open_env();
    run(
        &env,
        r#"
        A_Admin.ClearBags()
        A_Admin.SetMoney(10000)
        A_Admin.AddBagItem(0, 1, 2840, 1)
        A_Admin.SetMerchantItems({ 159 })
        A_Admin.OpenMerchant(false)
        UseContainerItem(0, 1)
        assert(GetMoney() > 10000, GetMoney())
        MerchantFrameTab2:Click()
        assert(MerchantItem1Name:GetText() == "Copper Bar", MerchantItem1Name:GetText())
        "#,
    );
    run(
        &env,
        r#"
        MerchantItem1ItemButton:Click()
        assert(GetMoney() == 10000, GetMoney())
        "#,
    );
    assert_eq!(bag_count(&env, 2840), 1, "bought back item");
}

/// `FrameXML/ContainerFrame.lua:783` calls `ShowInspectCursor`; the slot's `OnLeave` calls
/// `ResetCursor`.
#[test]
fn the_dress_up_key_over_a_bag_item_shows_the_inspect_cursor() {
    let env = open_env();
    let displayed = || env.state().borrow().cursor_storage.presentation_display;
    run(
        &env,
        r#"
        A_Admin.ClearBags()
        A_Admin.AddBagItem(0, 1, 2840, 1)
        OpenBackpack()
        for index = 1, ContainerFrame1.size do
            local button = _G["ContainerFrame1Item"..index]
            if button:GetID() == 1 then BAR = button end
        end
        BAR:GetScript("OnEnter")(BAR)
        "#,
    );
    assert_eq!(displayed(), 1, "no key: pointer");
    env.state().borrow_mut().modifier_keys.control = true;
    run(&env, r#"BAR:GetScript("OnEnter")(BAR)"#);
    assert_eq!(displayed(), 7, "inspect");
    run(&env, r#"BAR:GetScript("OnLeave")(BAR)"#);
    assert_eq!(displayed(), 1, "pointer after leave");
}

/// 50 lost points of an epic sword with item level 65: `DurabilityCosts` has 69 for it and
/// `DurabilityQuality` 2.5, so 50 * 69 * 2.5.
#[test]
fn a_repair_merchant_takes_the_cost_of_the_durability_tables() {
    let env = open_env();
    run(
        &env,
        r#"
        A_Admin.ClearBags()
        A_Admin.SetMoney(10000)
        A_Admin.AddBagItem(0, 1, 1728, 1)
        A_Admin.SetBagItemDurability(0, 1, 50, 100)
        A_Admin.OpenMerchant(true)
        assert(GetRepairAllCost() == 8625, GetRepairAllCost())
        RepairAllItems()
        assert(GetMoney() == 1375 and GetRepairAllCost() == 0, GetMoney())
        "#,
    );
}
