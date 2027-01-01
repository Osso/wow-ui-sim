const AUCTION_HOUSE_METHODS: &[(&'static str, AuctionHouseMethod)] = &[
    (
        "GetAuctionItemSubClasses",
        c_auction_house_get_auction_item_sub_classes,
    ),
    (
        "GetReplicateItemInfo",
        c_auction_house_get_replicate_item_info,
    ),
    ("GetBrowseResults", c_auction_house_get_browse_results),
    ("HasFavorites", c_auction_house_has_favorites),
    (
        "HasFullBrowseResults",
        c_auction_house_has_full_browse_results,
    ),
    (
        "RequestMoreBrowseResults",
        c_auction_house_request_more_browse_results,
    ),
    ("GetItemKeyInfo", c_auction_house_get_item_key_info),
    (
        "GetItemKeyRequiredLevel",
        c_auction_house_get_item_key_required_level,
    ),
    ("GetExtraBrowseInfo", c_auction_house_get_extra_browse_info),
    (
        "SupportsCopperValues",
        c_auction_house_supports_copper_values,
    ),
    (
        "FavoritesAreAvailable",
        c_auction_house_favorites_are_available,
    ),
    ("HasMaxFavorites", c_auction_house_has_max_favorites),
    ("IsFavoriteItem", c_auction_house_is_favorite_item),
    ("SetFavoriteItem", c_auction_house_set_favorite_item),
    ("GetFilterGroups", c_auction_house_get_filter_groups),
    ("CloseAuctionHouse", c_auction_house_close_auction_house),
    ("QueryBids", c_auction_house_query_bids),
    ("GetNumBids", c_auction_house_get_num_bids),
    ("GetBidInfo", c_auction_house_get_bid_info),
    ("HasFullBidResults", c_auction_house_has_full_bid_results),
    ("GetNumBidTypes", c_auction_house_get_num_bid_types),
    ("GetBidType", c_auction_house_get_bid_type),
    ("GetMaxBidItemBid", c_auction_house_get_max_bid_item_bid),
    (
        "GetMaxBidItemBuyout",
        c_auction_house_get_max_bid_item_buyout,
    ),
    ("QueryOwnedAuctions", c_auction_house_query_owned_auctions),
    (
        "GetNumOwnedAuctions",
        c_auction_house_get_num_owned_auctions,
    ),
    (
        "GetOwnedAuctionInfo",
        c_auction_house_get_owned_auction_info,
    ),
    (
        "HasFullOwnedAuctionResults",
        c_auction_house_has_full_owned_auction_results,
    ),
    (
        "GetNumOwnedAuctionTypes",
        c_auction_house_get_num_owned_auction_types,
    ),
    (
        "GetOwnedAuctionType",
        c_auction_house_get_owned_auction_type,
    ),
    (
        "GetMaxOwnedAuctionBid",
        c_auction_house_get_max_owned_auction_bid,
    ),
    (
        "GetMaxOwnedAuctionBuyout",
        c_auction_house_get_max_owned_auction_buyout,
    ),
    ("MakeItemKey", c_auction_house_make_item_key),
    ("GetItemKeyFromItem", c_auction_house_get_item_key_from_item),
    (
        "GetTimeLeftBandInfo",
        c_auction_house_get_time_left_band_info,
    ),
    (
        "IsThrottledMessageSystemReady",
        c_auction_house_is_throttled_message_system_ready,
    ),
    (
        "ShouldAutoPopulatePrice",
        c_auction_house_should_auto_populate_price,
    ),
    ("IsSellItemValid", c_auction_house_is_sell_item_valid),
    ("GetCancelCost", c_auction_house_get_cancel_cost),
    (
        "GetAvailablePostCount",
        c_auction_house_get_available_post_count,
    ),
    (
        "GetItemCommodityStatus",
        c_auction_house_get_item_commodity_status,
    ),
    (
        "GetQuoteDurationRemaining",
        crate::c_api::auction_commodity::quote_duration_remaining,
    ),
    (
        "GetNumItemSearchResults",
        c_auction_house_get_num_item_search_results,
    ),
    (
        "GetItemSearchResultInfo",
        c_auction_house_get_item_search_result_info,
    ),
    (
        "GetItemSearchResultsQuantity",
        c_auction_house_get_item_search_results_quantity,
    ),
    (
        "HasFullItemSearchResults",
        c_auction_house_has_full_item_search_results,
    ),
    (
        "GetMaxItemSearchResultBid",
        c_auction_house_get_max_item_search_result_bid,
    ),
    (
        "GetMaxItemSearchResultBuyout",
        c_auction_house_get_max_item_search_result_buyout,
    ),
    (
        "RefreshItemSearchResults",
        c_auction_house_refresh_item_search_results,
    ),
    (
        "RequestMoreItemSearchResults",
        c_auction_house_request_more_item_search_results,
    ),
    ("HasSearchResults", c_auction_house_has_search_results),
    (
        "GetNumCommoditySearchResults",
        c_auction_house_get_num_commodity_search_results,
    ),
    (
        "GetCommoditySearchResultInfo",
        c_auction_house_get_commodity_search_result_info,
    ),
    (
        "GetCommoditySearchResultsQuantity",
        c_auction_house_get_commodity_search_results_quantity,
    ),
    (
        "HasFullCommoditySearchResults",
        c_auction_house_has_full_commodity_search_results,
    ),
    (
        "GetMaxCommoditySearchResultPrice",
        c_auction_house_get_max_commodity_search_result_price,
    ),
    (
        "RefreshCommoditySearchResults",
        c_auction_house_refresh_commodity_search_results,
    ),
    (
        "RequestMoreCommoditySearchResults",
        c_auction_house_request_more_commodity_search_results,
    ),
    ("SendBrowseQuery", c_auction_house_send_browse_query),
    ("SendSearchQuery", c_auction_house_send_search_query),
    (
        "SendSellSearchQuery",
        c_auction_house_send_sell_search_query,
    ),
    ("SearchForFavorites", c_auction_house_search_for_favorites),
    #[cfg(modern_retail_api)]
    ("SearchForItemKeys", c_auction_house_search_for_item_keys),
    (
        "CalculateItemDeposit",
        c_auction_house_calculate_item_deposit,
    ),
    (
        "CalculateCommodityDeposit",
        c_auction_house_calculate_commodity_deposit,
    ),
    ("PostItem", c_auction_house_post_item),
    ("PostCommodity", c_auction_house_post_commodity),
    ("ConfirmPostItem", c_auction_house_confirm_post_item),
    (
        "ConfirmPostCommodity",
        c_auction_house_confirm_post_commodity,
    ),
    ("CancelSell", c_auction_house_cancel_sell),
    ("CancelAuction", c_auction_house_cancel_auction),
    ("PlaceBid", purchases::c_auction_house_place_bid),
    (
        "GetAuctionInfoByID",
        purchases::c_auction_house_get_auction_info_by_id,
    ),
    (
        "RequestOwnedAuctionBidderInfo",
        purchases::c_auction_house_request_owned_auction_bidder_info,
    ),
    (
        "StartCommoditiesPurchase",
        crate::c_api::auction_commodity::start_purchase,
    ),
    (
        "ConfirmCommoditiesPurchase",
        crate::c_api::auction_commodity::confirm_purchase,
    ),
    (
        "CancelCommoditiesPurchase",
        crate::c_api::auction_commodity::cancel_purchase,
    ),
];

/// Wrath, Era and Anniversary have no `C_AuctionHouse`: their `Blizzard_AuctionUI` uses the
/// legacy globals. No stock 3.3.5 file names it, and wowless lists it for neither other client.
pub(super) fn register_auction_house_surface(state: &mut LuaState) -> LuaResult<()> {
    let client = crate::client_profile::ACTIVE;
    if client.is_vanilla_client() || client == crate::client_profile::ClientProfile::Wrath {
        return Ok(());
    }
    let table_ref = ensure_namespace(state, "C_AuctionHouse")?;
    register_auction_house_methods(state, table_ref)
}

fn register_auction_house_methods(state: &mut LuaState, table_ref: GcRef<Table>) -> LuaResult<()> {
    for &(name, func) in AUCTION_HOUSE_METHODS {
        table_set_rust_fn_static(state, table_ref, name, func)?;
    }
    #[cfg(modern_retail_api)]
    if matches!(
        crate::client_profile::ACTIVE,
        crate::client_profile::ClientProfile::Ptr
            | crate::client_profile::ClientProfile::WowForever
    ) {
        table_set_rust_fn_static(state, table_ref, "GetItemKeySampleLink", sample_item_link)?;
    }
    Ok(())
}

fn c_auction_house_get_auction_item_sub_classes(state: &mut LuaState) -> LuaResult<u32> {
    let class_id = i32::from_stack(state, 1)?;
    // Mists, Era and Anniversary list the same rows as `GetAuctionItemSubClasses`.
    let subclasses: Vec<i32> = match classic_item_catalog::catalog() {
        Some(catalog) => catalog.auction_subclasses(class_id).collect(),
        None => (0..standard_subclass_count(class_id)).collect(),
    };
    let array = create_table(state);
    for (i, subclass_id) in subclasses.into_iter().enumerate() {
        set_table_array(state, array, i as i64 + 1, Val::Num(f64::from(subclass_id)));
    }
    state.push(array);
    Ok(1)
}
