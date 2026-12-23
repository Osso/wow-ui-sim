#![cfg(feature = "client-mists")]

#[path = "common/lua_error_output.rs"]
mod lua_error_output;

use std::process::Command;

#[path = "common/bounded_process.rs"]
mod bounded_process;

#[path = "common/wow_sim_binary.rs"]
mod wow_sim_binary;

fn assert_flow_has_no_lua_errors(label: &str, script: &str) {
    let output = bounded_process::output(
        90,
        Command::new(wow_sim_binary::path()).args([
            "--no-addons",
            "--no-saved-vars",
            "--exec-lua",
            script,
            "lua-errors",
        ]),
    )
    .expect("failed to run wow-sim");

    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);

    assert!(
        output.status.success(),
        "wow-sim failed\nstdout:\n{stdout}\nstderr:\n{stderr}"
    );
    lua_error_output::assert_no_lua_errors(label, &stdout, &stderr);
}

/// `Blizzard_AuctionHouseUI/Classic/Blizzard_AuctionHouseUtil.lua:10-16` names
/// the Classic item qualities at file scope.
#[test]
fn mists_auction_house_ui_loads_and_shows_without_lua_errors() {
    assert_flow_has_no_lua_errors(
        "auction house UI",
        r#"
        assert(C_AddOns.LoadAddOn("Blizzard_AuctionHouseUI"))
        ShowUIPanel(AuctionHouseFrame)
        assert(AuctionHouseFrame:IsShown(), "AuctionHouseFrame did not open")
        "#,
    );
}

#[test]
fn mists_auction_house_supports_browse_bid_post_and_cancel() {
    assert_flow_has_no_lua_errors(
        "auction house flow",
        r#"
            A_Admin.ClearAuctionBrowseResults()
            A_Admin.ClearAuctionBids()
            A_Admin.ClearOwnedAuctions()
            A_Admin.ClearBags()
            -- Bids and deposits are paid from the character's money.
            A_Admin.SetMoney(100000)

            A_Admin.AddAuctionBrowseResult(6948, 1, 2500, 1, false, 7001)
            A_Admin.AddBagItem(0, 1, 6948, 1)

            AuctionFrame_LoadUI()
            AuctionFrame_Show()
            if not (AuctionFrame and AuctionFrame:IsShown()) then
                error("AuctionFrame did not open")
            end

            QueryAuctionItems("", nil, nil, 0, 0, 0, 0, 0, 0)
            BrowseSearchButton:Click()
            BrowseSearchCountText:SetText("")
            AuctionFrameBrowse_Update()

            local browseCount, browseTotal = GetNumAuctionItems("list")
            if browseCount ~= 1 or browseTotal ~= 1 then
                error("browse count=" .. tostring(browseCount) .. "/" .. tostring(browseTotal))
            end

            local name, texture, count, quality, canUse, level, levelColHeader,
                minBid, minIncrement, buyoutPrice, bidAmount, highBidder,
                bidderFullName, owner, ownerFullName, saleStatus, itemID =
                GetAuctionItemInfo("list", 1)
            if name ~= "Hearthstone" then
                error("browse name=" .. tostring(name))
            end
            if itemID ~= 6948 then
                error("browse itemID=" .. tostring(itemID))
            end
            if buyoutPrice ~= 2500 then
                error("browse buyout=" .. tostring(buyoutPrice))
            end

            -- A buyout ends the listing and mails the item; it leaves no bid.
            PlaceAuctionBid("list", 1, buyoutPrice)
            if GetNumAuctionItems("list") ~= 0 or GetNumAuctionItems("bidder") ~= 0 then
                error("buyout left a listing or a bid")
            end
            if GetMoney() ~= 97500 or GetInboxNumItems() ~= 1 then
                error("buyout money/mail=" .. GetMoney() .. "/" .. GetInboxNumItems())
            end

            PickupContainerItem(0, 1)
            ClickAuctionSellItemButton()
            local sellName, sellTexture, sellCount = GetAuctionSellItemInfo()
            if sellName ~= "Hearthstone" then
                error("sell name=" .. tostring(sellName))
            end
            if sellCount ~= 1 then
                error("sell count=" .. tostring(sellCount))
            end

            StartAuction(1000, 4000, 1, 1, 1)
            local ownedCount = GetNumAuctionItems("owner")
            if ownedCount ~= 1 then
                error("owned count after post=" .. tostring(ownedCount))
            end

            local canCancel = CanCancelAuction(1)
            if not canCancel then
                error("posted auction cannot cancel")
            end
            -- A cancelled auction leaves the list and its item returns by mail.
            -- (saleStatus 1 means sold: Blizzard_AuctionUI.lua owner rows.)
            CancelAuction(1)
            if GetNumAuctionItems("owner") ~= 0 or GetInboxNumItems() ~= 2 then
                error("cancel rows/mail=" .. GetNumAuctionItems("owner") .. "/" .. GetInboxNumItems())
            end
            "#,
    );
}
