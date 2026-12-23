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
        A_Admin.OpenMerchant(false)
        assert(MerchantFrame:IsVisible(), "merchant window")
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
