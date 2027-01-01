pub(crate) use sim_items::c_api::auction_result_reads::register;
#[cfg(test)]
#[test]
fn auction_result_arrays_track_supplied_rows() {
    crate::lua_api::WowLuaEnv::new().unwrap().exec(r#"
        A_Admin.ClearAuctionReplicateItems()
        A_Admin.ClearOwnedAuctions()
        A_Admin.ClearAuctionBids()
        assert(C_AuctionHouse.GetNumReplicateItems() == 0)
        assert(#C_AuctionHouse.GetOwnedAuctions() == 0 and #C_AuctionHouse.GetBids() == 0)
        A_Admin.AddAuctionReplicateItem("Temporal Alloy",134400,17,3,true,80,"Item Level")
        A_Admin.AddAuctionReplicateItem("Second Alloy",134401,6,2,true,70,"Item Level")
        A_Admin.AddOwnedAuction(101,501,70,3,90,150,0,2,200)
        A_Admin.AddOwnedAuction(102,502,80,4,80,180,0,3,300)
        A_Admin.AddAuctionBid(201,601,60,1,123,456,1,100,"Player-1-12345678")
        assert(C_AuctionHouse.GetNumReplicateItems() == 2)
        local owned = C_AuctionHouse.GetOwnedAuctions()
        assert(#owned == 2 and owned[1].auctionID == 101 and owned[2].itemKey.itemID == 502)
        assert(owned[2].quantity == 4 and owned[2].buyoutAmount == 180 and owned[2].timeLeftSeconds == 300)
        local bids = C_AuctionHouse.GetBids()
        assert(#bids == 1 and bids[1].auctionID == 201 and bids[1].itemKey.itemLevel == 60)
        assert(bids[1].bidder == "Player-1-12345678" and bids[1].bidAmount == 123)
        owned[2].quantity = 99; bids[1].bidAmount = 0
        assert(C_AuctionHouse.GetOwnedAuctions()[2].quantity == 4 and C_AuctionHouse.GetBids()[1].bidAmount == 123)
        A_Admin.ClearAuctionBids(); A_Admin.ClearOwnedAuctions(); A_Admin.ClearAuctionReplicateItems()
        assert(C_AuctionHouse.GetNumReplicateItems() == 0 and #C_AuctionHouse.GetBids() == 0 and #C_AuctionHouse.GetOwnedAuctions() == 0)
    "#).unwrap();
}

#[cfg(test)]
#[test]
fn replicate_details_follow_scan_row_order() {
    crate::lua_api::WowLuaEnv::new().unwrap().exec(r#"
        A_Admin.ClearAuctionReplicateItems()
        A_Admin.AddAuctionReplicateItem("First Alloy",134400,17,3,true,80,"Item Level","|Hitem:123|h[First Alloy]|h",2)
        A_Admin.AddAuctionReplicateItem("Second Alloy",134401,6,2,true,70,"Item Level","|Hitem:456|h[Second Alloy]|h",4)
        assert(C_AuctionHouse.GetReplicateItemInfo(0) == "First Alloy")
        assert(C_AuctionHouse.GetReplicateItemLink(0) == "|Hitem:123|h[First Alloy]|h")
        assert(C_AuctionHouse.GetReplicateItemTimeLeft(0) == 2)
        assert(C_AuctionHouse.GetReplicateItemInfo(1) == "Second Alloy")
        assert(C_AuctionHouse.GetReplicateItemLink(1) == "|Hitem:456|h[Second Alloy]|h")
        assert(C_AuctionHouse.GetReplicateItemTimeLeft(1) == 4)
        A_Admin.ClearAuctionReplicateItems()
        assert(C_AuctionHouse.GetReplicateItemLink(0) == nil)
        assert(C_AuctionHouse.GetReplicateItemTimeLeft(0) == 0)
    "#).unwrap();
}

#[cfg(test)]
#[test]
fn replicate_battle_pet_info_follows_scan_rows() {
    crate::lua_api::WowLuaEnv::new()
        .unwrap()
        .exec(
            r#"
        A_Admin.ClearAuctionReplicateItems()
        A_Admin.AddAuctionReplicateItem("First Pet",134400,1,3,true,25,"Pet Level",nil,1,101,501)
        A_Admin.AddAuctionReplicateItem("Second Pet",134401,1,3,true,25,"Pet Level",nil,2,102,502)
        A_Admin.AddAuctionReplicateItem("Plain Item",134402,1,3,true,70,"Item Level")
        local creature,display = C_AuctionHouse.GetReplicateItemBattlePetInfo(0)
        assert(creature == 101 and display == 501)
        creature,display = C_AuctionHouse.GetReplicateItemBattlePetInfo(1)
        assert(creature == 102 and display == 502)
        assert(select('#', C_AuctionHouse.GetReplicateItemBattlePetInfo(2)) == 0)
        A_Admin.ClearAuctionReplicateItems()
        assert(select('#', C_AuctionHouse.GetReplicateItemBattlePetInfo(0)) == 0)
    "#,
        )
        .unwrap();
}
