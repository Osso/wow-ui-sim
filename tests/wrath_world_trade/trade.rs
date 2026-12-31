use super::{bag_count, open_env, run, run_with_replies};

#[test]
fn trade_window_exchanges_items_and_money_when_both_accept() {
    let env = open_env();
    run_with_replies(
        &env,
        r#"
        A_Admin.ClearBags()
        A_Admin.SetMoney(10000)
        A_Admin.AddBagItem(0, 1, 159, 1)
        InitiateTrade("Jaina")
        "#,
    );
    run_with_replies(
        &env,
        r#"
        assert(TradeFrame:IsVisible(), "trade window")
        assert(TradeFrameRecipientNameText:GetText() == "Jaina", TradeFrameRecipientNameText:GetText())
        PickupContainerItem(0, 1)
        TradePlayerItem1ItemButton:Click()
        assert(TradePlayerItem1Name:GetText() == "Refreshing Spring Water", TradePlayerItem1Name:GetText())
        A_Admin.SetTradeTargetItem(1, 2840)
        A_Admin.SetTradeTargetMoney(5000)
        "#,
    );
    run_with_replies(
        &env,
        r#"
        assert(TradeRecipientItem1Name:GetText() == "Copper Bar", TradeRecipientItem1Name:GetText())
        TradeFrameTradeButton:Click()
        "#,
    );
    run_with_replies(
        &env,
        r#"
        assert(TradeFrame:IsVisible(), "one side accepted")
        A_Admin.AcceptTradeAsTarget()
        "#,
    );
    run(
        &env,
        r#"
        assert(not TradeFrame:IsVisible(), "settled trade stays open")
        assert(GetMoney() == 15000, GetMoney())
        "#,
    );
    assert_eq!(bag_count(&env, 2840), 1, "received item");
    assert_eq!(bag_count(&env, 159), 0, "given item");
}

#[test]
fn cancelled_trade_closes_and_returns_the_offer() {
    let env = open_env();
    run_with_replies(
        &env,
        r#"
        A_Admin.ClearBags()
        A_Admin.AddBagItem(0, 1, 159, 1)
        InitiateTrade("Jaina")
        "#,
    );
    run_with_replies(
        &env,
        r#"
        PickupContainerItem(0, 1)
        TradePlayerItem1ItemButton:Click()
        CancelTrade()
        "#,
    );
    run(
        &env,
        r#"assert(not TradeFrame:IsVisible(), "cancelled trade stays open")"#,
    );
    assert_eq!(bag_count(&env, 159), 1, "returned offer");
}

#[test]
fn accepting_the_trade_dialog_opens_the_window() {
    let env = open_env();
    run_with_replies(
        &env,
        r#"
        A_Admin.RequestTrade("Jaina")
        local dialog = assert(StaticPopup_FindVisible("TRADE"), "the trade dialog opens")
        _G[dialog:GetName() .. "Button1"]:Click()
        "#,
    );
    run(
        &env,
        r#"
        assert(TradeFrame:IsVisible() and not StaticPopup_FindVisible("TRADE"))
        assert(TradeFrameRecipientNameText:GetText() == "Jaina")
        assert(InitiateRolePoll == nil, "3.3.5a does not have it")
        "#,
    );
}
