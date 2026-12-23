//! The classic `Blizzard_AuctionUI`, driven through its own buttons.
#![cfg(any(
    feature = "client-wrath",
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary"
))]

use crate::common;
use common::panel_fixtures::{clear_recorded_lua_errors, recorded_lua_errors, setup_env};

/// Refreshing Spring Water (quality 1) and Gnoll Casting Gloves (quality 2).
const SETUP: &str = r#"
    local loaded, reason = C_AddOns.LoadAddOn("Blizzard_AuctionUI")
    assert(loaded, tostring(reason))
    A_Admin.SetMoney(100000)
    A_Admin.ClearBags()
    A_Admin.ClearAuctionBrowseResults()
    A_Admin.ClearAuctionBids()
    A_Admin.ClearOwnedAuctions()
    A_Admin.AddAuctionBrowseResult(892, 0, 15000, 1, false, 71)
    A_Admin.AddAuctionBrowseResult(159, 0, 500, 20, false, 72)
    AuctionFrame_Show()
    assert(AuctionFrame:IsShown())
"#;

fn run(script: &'static str) {
    common::with_timeout(120, move || {
        let env = setup_env();
        clear_recorded_lua_errors(&env);
        env.exec(SETUP).unwrap();
        env.exec(script).unwrap();
        let errors = recorded_lua_errors(&env);
        assert!(errors.is_empty(), "AuctionUI errors: {}", errors.join("\n"));
    });
}

#[test]
fn search_sorts_by_quality_and_a_sort_click_reverses_it() {
    run(r#"
        BrowseSearchButton:Click()
        assert(GetNumAuctionItems("list") == 2)
        local column = GetAuctionSort("list", 1)
        assert(column == "quality", tostring(column))
        assert(BrowseButton1Name:GetText() == "Refreshing Spring Water", BrowseButton1Name:GetText())
        assert(BrowseButton2Name:GetText() == "Gnoll Casting Gloves", BrowseButton2Name:GetText())
        BrowseQualitySort:Click()
        assert(BrowseButton1Name:GetText() == "Gnoll Casting Gloves", BrowseButton1Name:GetText())
    "#);
}

#[test]
fn search_text_keeps_only_matching_names() {
    run(r#"
        BrowseName:SetText("spring")
        BrowseSearchButton:Click()
        assert(GetNumAuctionItems("list") == 1)
        assert(BrowseButton1Name:GetText() == "Refreshing Spring Water", BrowseButton1Name:GetText())
        assert(BrowseButton1.itemCount == 20)
        assert(not BrowseButton2:IsShown())
    "#);
}

#[test]
fn bid_shows_on_the_bids_tab() {
    run(r#"
        BrowseSearchButton:Click()
        PlaceAuctionBid("list", 1, 500)
        assert(GetMoney() == 99500, GetMoney())
        AuctionFrameTab2:Click()
        assert(GetNumAuctionItems("bidder") == 1)
        assert(BidButton1Name:GetText() == "Refreshing Spring Water", BidButton1Name:GetText())
        assert(BidButton1.bidAmount == 500)
        assert(BidButton1BidStatus:GetText():find(HIGH_BIDDER, 1, true))
    "#);
}

#[test]
fn buyout_button_pays_and_mails_the_item() {
    run(r#"
        BrowseSearchButton:Click()
        BrowseButton1:Click()
        BrowseBuyoutButton:Click()
        StaticPopup1Button1:Click()
        assert(GetMoney() == 99500, GetMoney())
        assert(GetNumAuctionItems("list") == 1)
        assert(GetInboxNumItems() == 1)
    "#);
}

#[test]
fn posting_and_cancelling_move_the_item_to_auction_and_mail() {
    run(r#"
        A_Admin.AddBagItem(0, 1, 159, 5)
        AuctionFrameTab3:Click()
        local pickup = (C_Container and C_Container.PickupContainerItem) or PickupContainerItem
        pickup(0, 1)
        AuctionsItemButton:Click()
        local name, _, count = GetAuctionSellItemInfo()
        assert(name == "Refreshing Spring Water" and count == 5, tostring(name))
        MoneyInputFrame_SetCopper(StartPrice, 1000)
        AuctionsCreateAuctionButton:Click()
        assert(GetNumAuctionItems("owner") == 1)
        assert(AuctionsButton1Name:GetText() == "Refreshing Spring Water", AuctionsButton1Name:GetText())
        assert(not GetAuctionSellItemInfo())
        assert(GetMoney() < 100000, "no deposit was paid")
        AuctionsButton1:Click()
        AuctionsCancelAuctionButton:Click()
        StaticPopup1Button1:Click()
        assert(GetNumAuctionItems("owner") == 0)
        assert(GetInboxNumItems() == 1)
    "#);
}
