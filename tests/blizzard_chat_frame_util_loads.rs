#![cfg(feature = "client-retail")]

use wow_ui_sim::lua_api::WowLuaEnv;

prefork_full_ui_case! {
fn blizzard_chat_frame_util_exposes_auction_house_notification_text(env: &WowLuaEnv) {

    let helper_present: bool = env
        .eval(
            "return type(ChatFrameUtil) == 'table' \
                and type(ChatFrameUtil.GetAuctionHouseNotificationText) == 'function'",
        )
        .expect("ChatFrameUtil query should succeed");
    assert!(
        helper_present,
        "ChatFrameUtil.GetAuctionHouseNotificationText should be defined after Blizzard_ChatFrameUtil load"
    );
}
}

prefork_full_ui_case! {
fn auction_house_notification_text_returns_strings_for_known_types(env: &WowLuaEnv) {

    let bid_placed_matches_constant: bool = env
        .eval(
            "return ChatFrameUtil.GetAuctionHouseNotificationText( \
                Enum.AuctionHouseNotification.BidPlaced, nil) == ERR_AUCTION_BID_PLACED \
             and type(ERR_AUCTION_BID_PLACED) == 'string'",
        )
        .expect("BidPlaced lookup should succeed");
    assert!(
        bid_placed_matches_constant,
        "BidPlaced should resolve to ERR_AUCTION_BID_PLACED constant"
    );

    let auction_won: String = env
        .eval(
            "return ChatFrameUtil.GetAuctionHouseNotificationText( \
                Enum.AuctionHouseNotification.AuctionWon, 'Linen Cloth')",
        )
        .expect("AuctionWon lookup should succeed");
    assert!(
        auction_won.contains("Linen Cloth"),
        "AuctionWon should format ERR_AUCTION_WON_S with the item name; got: {auction_won:?}"
    );

    let unknown_returns_empty: String = env
        .eval("return ChatFrameUtil.GetAuctionHouseNotificationText(-1, nil)")
        .expect("unknown type lookup should succeed");
    assert_eq!(
        unknown_returns_empty, "",
        "unknown notification type should return empty string"
    );
}
}
