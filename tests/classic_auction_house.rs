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

/// 12 hours in deposit steps: 720 minutes on Era and Anniversary, else 240.
/// INFERRED for Era and Anniversary: the 720 step is VERIFIED only in the Mists
/// code, for classic expansion level 0 (docs/specs/classic-auction-house.md).
const DEPOSIT_FACTOR: u8 = if cfg!(any(feature = "client-era", feature = "client-anniversary")) {
    1
} else {
    3
};

fn run(script: &'static str) {
    common::with_timeout(120, move || {
        let env = setup_env();
        clear_recorded_lua_errors(&env);
        env.exec(&format!("DEPOSIT_FACTOR = {DEPOSIT_FACTOR}"))
            .unwrap();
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
        A_Admin.ClearAuctionBids()
        A_Admin.AddAuctionBid(201, 159, 1, 20, 400, 5000, 4, 86400, nil)
        AuctionFrameTab2:Click()
        assert(GetNumAuctionItems("bidder") == 1)
        PlaceAuctionBid("bidder", 1, 500)
        assert(GetMoney() == 99500, GetMoney())
        assert(BidButton1Name:GetText() == "Refreshing Spring Water", BidButton1Name:GetText())
        assert(BidButton1.bidAmount == 500)
        assert(BidButton1BidStatus:GetText():find(HIGH_BIDDER, 1, true))
    "#);
}

#[test]
fn leading_bidder_pays_only_the_difference() {
    run(r#"
        local function buyout(bidder, money)
            A_Admin.ClearAuctionBids()
            A_Admin.AddAuctionBid(201, 159, 1, 20, 300, 1000, 4, 86400, bidder)
            A_Admin.SetMoney(money)
            PlaceAuctionBid("bidder", 1, 1000)
            return GetMoney(), GetNumAuctionItems("bidder")
        end
        local function expect(bidder, before, after, rows)
            local money, count = buyout(bidder, before)
            assert(money == after and count == rows, before .. ": " .. money .. ", " .. count)
        end
        local player, other = UnitGUID("player"), "Player-1-00000002"
        expect(player, 699, 699, 1)
        expect(player, 700, 0, 0)
        expect(other, 999, 999, 1)
        expect(other, 1000, 0, 0)
        A_Admin.AddAuctionBid(201, 159, 1, 20, 300, 1000, 4, 86400, player)
        A_Admin.SetMoney(100)
        PlaceAuctionBid("bidder", 1, 400)
        assert(GetMoney() == 0, GetMoney())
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
        local _, art = GetInboxText(1)
        assert(art == 136843 or art == "AuctionStationery", tostring(art))
    "#);
}

/// Per stack `trunc(floor(count * sellPrice * 5 / 100) * minutes / step)`.
/// On Mists, Gnoll Casting Gloves sell for 370: floor(18.5) = 18 for each 12-hour
/// factor. Without the first truncation, factor 3 would give 55 for 12 hours.
#[test]
fn deposit_follows_the_vendor_price_and_not_the_bids() {
    run(r#"
        A_Admin.AddBagItem(0, 1, 892, 1)
        local pickup = (C_Container and C_Container.PickupContainerItem) or PickupContainerItem
        pickup(0, 1)
        ClickAuctionSellItemButton()
        local itemInfo = (C_Item and C_Item.GetItemInfo) or GetItemInfo
        local exact = select(11, itemInfo(892)) * 5 / 100
        local step = math.floor(exact)
        assert(step > 0 and exact > step, 'the price needs a truncation')
        assert(GetAuctionDeposit(1, 100, 0, 1, 1) == step * DEPOSIT_FACTOR)
        assert(GetAuctionDeposit(2, 100, 0, 1, 1) == 2 * step * DEPOSIT_FACTOR)
        assert(GetAuctionDeposit(3, 900000, 999999, 1, 1) == 4 * step * DEPOSIT_FACTOR)
        assert(GetAuctionDeposit(1, 100, 0, 1, 3) == 3 * step * DEPOSIT_FACTOR)
    "#);
}

/// Tough Hunk of Bread sells for 1: 19 give floor(95 / 100) = 0, 20 give 1.
#[test]
fn deposit_has_no_minimum_and_counts_each_stack() {
    run(r#"
        A_Admin.AddBagItem(0, 1, 4540, 20)
        local pickup = (C_Container and C_Container.PickupContainerItem) or PickupContainerItem
        pickup(0, 1)
        ClickAuctionSellItemButton()
        assert(GetAuctionDeposit(1, 100, 0, 19, 1) == 0)
        assert(GetAuctionDeposit(1, 100, 0, 20, 5) == 5 * DEPOSIT_FACTOR)
    "#);
}

#[cfg(not(feature = "client-wrath"))]
#[test]
fn calculate_auction_deposit_returns_no_values() {
    run(r#"
        assert(select('#', CalculateAuctionDeposit(2, 1)) == 0)
    "#);
}

/// The Wrath frame displays `CalculateAuctionDeposit(duration, count)`.
#[cfg(feature = "client-wrath")]
#[test]
fn wrath_calculate_auction_deposit_takes_duration_and_count() {
    run(r#"
        A_Admin.AddBagItem(0, 1, 892, 1)
        PickupContainerItem(0, 1)
        ClickAuctionSellItemButton()
        local step = math.floor(select(11, GetItemInfo(892)) * 5 / 100)
        assert(step > 0, 'the item has a vendor price')
        assert(CalculateAuctionDeposit(2, 1) == 2 * step * DEPOSIT_FACTOR, CalculateAuctionDeposit(2, 1))
        assert(CalculateAuctionDeposit(3) == 4 * step * DEPOSIT_FACTOR)
    "#);
}

#[cfg(not(feature = "client-wrath"))]
#[test]
fn the_post_button_offers_a_wow_token() {
    common::with_timeout(120, || {
        let env = setup_env();
        clear_recorded_lua_errors(&env);
        env.exec(SETUP).unwrap();
        env.exec(
            r#"
            A_Admin.AddBagItem(0, 1, 122270, 1)
            AuctionFrameTab3:Click()
            C_Container.PickupContainerItem(0, 1)
            AuctionsItemButton:Click()
            AuctionsCreateAuctionButton:Click()
            "#,
        )
        .unwrap();
        assert_eq!(recorded_lua_errors(&env), Vec::<String>::new());
        assert_eq!(
            env.state().borrow().wow_token.sale_request.as_deref(),
            Some("Item-0-0-122270")
        );
    });
}

#[test]
fn posting_and_cancelling_move_the_item_to_auction_and_mail() {
    run(r#"
        A_Admin.AddBagItem(0, 1, 4540, 20)
        AuctionFrameTab3:Click()
        local pickup = (C_Container and C_Container.PickupContainerItem) or PickupContainerItem
        pickup(0, 1)
        AuctionsItemButton:Click()
        local name, _, count = GetAuctionSellItemInfo()
        assert(name == "Tough Hunk of Bread" and count == 20, tostring(name))
        MoneyInputFrame_SetCopper(StartPrice, 1000)
        AuctionsCreateAuctionButton:Click()
        assert(GetNumAuctionItems("owner") == 1)
        assert(AuctionsButton1Name:GetText() == "Tough Hunk of Bread", AuctionsButton1Name:GetText())
        assert(not GetAuctionSellItemInfo())
        -- 24 hours: floor(20 * 1 * 5 / 100) = 1, times two 12-hour lengths.
        assert(GetMoney() == 100000 - 2 * DEPOSIT_FACTOR, GetMoney())
        AuctionsButton1:Click()
        AuctionsCancelAuctionButton:Click()
        StaticPopup1Button1:Click()
        assert(GetNumAuctionItems("owner") == 0)
        assert(GetInboxNumItems() == 1)
    "#);
}

#[test]
fn hovering_a_listed_item_and_the_sell_item_shows_the_item() {
    run(r#"
        BrowseSearchButton:Click()
        GameTooltip:Hide()
        BrowseButton1Item:GetScript('OnEnter')(BrowseButton1Item)
        assert(GameTooltip:IsShown())
        local listed = BrowseButton1Name:GetText()
        assert(GameTooltipTextLeft1:GetText() == listed, GameTooltipTextLeft1:GetText())

        A_Admin.AddBagItem(0, 1, 4540, 1)
        local pickup = (C_Container and C_Container.PickupContainerItem) or PickupContainerItem
        pickup(0, 1)
        ClickAuctionSellItemButton()
        GameTooltip:Hide()
        AuctionsItemButton:GetScript('OnEnter')(AuctionsItemButton)
        assert(GameTooltip:IsShown())
        assert(GameTooltipTextLeft1:GetText() == GetAuctionSellItemInfo())
    "#);
}

/// No stock 3.3.5 file names `C_AuctionHouse`, and wowless lists it for neither Era nor
/// Anniversary. There `IsUsingLegacyAuctionClient` keeps the shared bag code away from it.
#[cfg(not(feature = "client-mists"))]
#[test]
fn clients_before_mists_have_only_the_legacy_auction_functions() {
    #[cfg(vanilla_client_api)]
    run("assert(IsUsingLegacyAuctionClient())");
    run(r#"
        assert(C_AuctionHouse == nil, type(C_AuctionHouse))
        assert(type(QueryAuctionItems) == "function" and type(GetAuctionItemInfo) == "function")
    "#);
}
