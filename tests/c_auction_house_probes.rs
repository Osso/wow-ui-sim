//! Tests for `C_AuctionHouse` probes backed by
//! `SimState.auction_browse_results` + `auction_replicate_items`.
//!
//! Era and Anniversary have no `C_AuctionHouse` (wowless API lists).
#![cfg(not(vanilla_client_api))]

use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::lua_api::state::{AuctionBrowseResult, OwnedAuction};

/// Mooncloth, a stackable trade good that every client has.
const MOONCLOTH_ITEM_ID: i32 = 14342;
const COMMODITY_STATUS_UNKNOWN: i32 = 0;
const COMMODITY_STATUS_ITEM: i32 = 1;
const COMMODITY_STATUS_COMMODITY: i32 = 2;

fn env() -> WowLuaEnv {
    WowLuaEnv::new().expect("Failed to create Lua environment")
}

/// Mists, Era and Anniversary have their own rows; `classic_item_catalog` tests them.
#[cfg(not(any(
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary"
)))]
#[test]
fn get_auction_item_sub_classes_returns_standard_ranges() {
    let env = env();
    let (consumable_count, armor_count, tradegoods_count, unknown_count): (i32, i32, i32, i32) =
        env.eval(
            r#"
            return #C_AuctionHouse.GetAuctionItemSubClasses(0),
                   #C_AuctionHouse.GetAuctionItemSubClasses(4),
                   #C_AuctionHouse.GetAuctionItemSubClasses(7),
                   #C_AuctionHouse.GetAuctionItemSubClasses(999)
            "#,
        )
        .unwrap();
    assert_eq!(consumable_count, 12);
    assert_eq!(armor_count, 12);
    assert_eq!(tradegoods_count, 21);
    assert_eq!(unknown_count, 0, "unknown class ids yield empty arrays");
}

#[cfg(not(any(
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary"
)))]
#[test]
fn get_auction_item_sub_classes_returns_zero_based_ids() {
    let env = env();
    let (first, last): (i32, i32) = env
        .eval(
            r#"
            local subs = C_AuctionHouse.GetAuctionItemSubClasses(4)
            return subs[1], subs[#subs]
            "#,
        )
        .unwrap();
    // The array is Lua-indexed (1..N) but carries the retail subclass
    // ids starting at 0.
    assert_eq!(first, 0);
    assert_eq!(last, 11);
}

#[test]
fn get_replicate_item_info_returns_first_seeded_row() {
    let env = env();
    let (name, texture, count, quality, usable, level, level_type): (
        String,
        i32,
        i32,
        i32,
        bool,
        i32,
        String,
    ) = env
        .eval("return C_AuctionHouse.GetReplicateItemInfo(0)")
        .unwrap();
    let expected = if cfg!(any(classic_client_api, feature = "client-wrath")) {
        ("Refreshing Spring Water", 132788, 1, 1)
    } else {
        ("Aqirite", 0, 2, 70)
    };
    assert_eq!((name.as_str(), texture, quality, level), expected);
    assert_eq!(count, 20);
    assert!(usable);
    assert_eq!(level_type, "Item Level");
}

#[test]
fn get_replicate_item_info_supports_multiple_rows() {
    let env = env();
    let second_name: String = env
        .eval("return (C_AuctionHouse.GetReplicateItemInfo(1))")
        .unwrap();
    let expected = if cfg!(any(classic_client_api, feature = "client-wrath")) {
        "Gnoll Casting Gloves"
    } else {
        "Burnished Helm of Might"
    };
    assert_eq!(second_name, expected);
}

#[test]
fn get_replicate_item_info_returns_nothing_out_of_range() {
    let env = env();
    let (high, negative): (i32, i32) = env
        .eval(
            r#"
            return select('#', C_AuctionHouse.GetReplicateItemInfo(99)),
                   select('#', C_AuctionHouse.GetReplicateItemInfo(-1))
            "#,
        )
        .unwrap();
    assert_eq!(high, 0);
    assert_eq!(negative, 0);
}

#[test]
fn get_browse_results_returns_seeded_rows_with_retail_fields() {
    let env = env();
    let (count, first_item_id, first_min_price, first_qty, second_owner): (
        i32,
        i32,
        i64,
        i32,
        bool,
    ) = env
        .eval(
            r#"
            local rows = C_AuctionHouse.GetBrowseResults()
            return #rows,
                   rows[1].itemKey.itemID,
                   rows[1].minPrice,
                   rows[1].totalQuantity,
                   rows[2].containsOwnerItem
            "#,
        )
        .unwrap();
    assert_eq!(count, 2);
    let retail = cfg!(any(feature = "client-retail", feature = "client-ptr"));
    let classic = !cfg!(modern_retail_api);
    // Aqirite on Retail and PTR, Refreshing Spring Water elsewhere.
    assert_eq!(first_item_id, if retail { 210935 } else { 159 });
    assert_eq!(first_min_price, if classic { 500 } else { 25_000 });
    assert_eq!(first_qty, if classic { 20 } else { 400 });
    assert_eq!(
        second_owner, !classic,
        "the second row is the owner's own listing"
    );
}

#[test]
fn get_browse_results_item_key_carries_zeroed_defaults() {
    let env = env();
    let (suffix, battle_pet): (i32, i32) = env
        .eval(
            r#"
            local rows = C_AuctionHouse.GetBrowseResults()
            return rows[1].itemKey.itemSuffix, rows[1].itemKey.battlePetSpeciesID
            "#,
        )
        .unwrap();
    assert_eq!(suffix, 0);
    assert_eq!(battle_pet, 0);
}

#[test]
fn get_browse_results_appearance_link_is_nil() {
    let env = env();
    let is_nil: bool = env
        .eval("return C_AuctionHouse.GetBrowseResults()[1].appearanceLink == nil")
        .unwrap();
    assert!(is_nil);
}

#[test]
fn browse_results_reflect_sim_state_mutation() {
    let env = env();
    {
        let mut state = env.state().borrow_mut();
        state.auction_browse_results.clear();
        state.auction_browse_results.push(AuctionBrowseResult {
            auction_id: Some(99),
            item_id: 12345,
            item_level: 70,
            min_price: 99,
            total_quantity: 7,
            contains_owner_item: false,
        });
    }
    let (count, item_id, min_price): (i32, i32, i64) = env
        .eval(
            r#"
            local rows = C_AuctionHouse.GetBrowseResults()
            return #rows, rows[1].itemKey.itemID, rows[1].minPrice
            "#,
        )
        .unwrap();
    assert_eq!(count, 1);
    assert_eq!(item_id, 12345);
    assert_eq!(min_price, 99);
}

#[test]
fn replicate_items_reflect_sim_state_mutation() {
    let env = env();
    env.exec(
        r#"
        A_Admin.ClearAuctionReplicateItems()
        A_Admin.AddAuctionReplicateItem('Custom Stone', 999, 3, 4, false, 50, 'Item Level')
    "#,
    )
    .unwrap();
    let (name, texture, quality, usable): (String, i32, i32, bool) = env
        .eval(
            r#"
            local n, t, c, q, u, l, lt = C_AuctionHouse.GetReplicateItemInfo(0)
            return n, t, q, u
            "#,
        )
        .unwrap();
    assert_eq!(name, "Custom Stone");
    assert_eq!(texture, 999);
    assert_eq!(quality, 4);
    assert!(!usable);
}

#[test]
fn make_item_key_returns_canonical_4_field_table() {
    let env = env();
    let (item_id, item_level, suffix, species): (i32, i32, i32, i32) = env
        .eval(
            r#"
            local key = C_AuctionHouse.MakeItemKey(12345, 70, 99, 42)
            return key.itemID, key.itemLevel, key.itemSuffix, key.battlePetSpeciesID
            "#,
        )
        .unwrap();
    assert_eq!(item_id, 12345);
    assert_eq!(item_level, 70);
    assert_eq!(suffix, 99);
    assert_eq!(species, 42);
}

#[test]
fn make_item_key_zeroes_optional_args_when_omitted() {
    let env = env();
    let (item_id, item_level, suffix, species): (i32, i32, i32, i32) = env
        .eval(
            r#"
            local key = C_AuctionHouse.MakeItemKey(7777)
            return key.itemID, key.itemLevel, key.itemSuffix, key.battlePetSpeciesID
            "#,
        )
        .unwrap();
    assert_eq!(item_id, 7777);
    assert_eq!(item_level, 0);
    assert_eq!(suffix, 0);
    assert_eq!(species, 0);
}

#[test]
fn get_item_key_info_resolves_make_item_key_result() {
    let env = env();
    let (name, icon, quality): (String, i32, i32) = env
        .eval(
            r#"
            local key = C_AuctionHouse.MakeItemKey(14342, 70)
            local info = C_AuctionHouse.GetItemKeyInfo(key)
            return info.itemName, info.iconFileID, info.quality
            "#,
        )
        .unwrap();
    assert_eq!(name, "Mooncloth");
    assert!(icon > 0, "iconFileID should be populated");
    assert!(quality >= 0, "quality should be populated");
}

#[test]
fn get_item_key_from_item_resolves_item_id_to_full_key() {
    let env = env();
    let (item_id, item_level): (i32, i32) = env
        .eval(
            r#"
            local key = C_AuctionHouse.GetItemKeyFromItem({ itemID = 6451 })
            return key.itemID, key.itemLevel
            "#,
        )
        .unwrap();
    assert_eq!(item_id, 6451, "Heavy Silk Bandage");
    assert_eq!(item_level, 1, "itemLevel filled in from items DB");
}

#[test]
fn get_item_key_from_item_returns_nil_when_location_missing_id() {
    let env = env();
    let is_nil: bool = env
        .eval("return C_AuctionHouse.GetItemKeyFromItem({}) == nil")
        .unwrap();
    assert!(is_nil);
}

#[test]
fn get_time_left_band_info_returns_min_max_seconds_per_band() {
    let env = env();
    let (short_min, short_max, medium_min, medium_max, long_max, very_long_max): (
        i64,
        i64,
        i64,
        i64,
        i64,
        i64,
    ) = env
        .eval(
            r#"
            local sMin, sMax = C_AuctionHouse.GetTimeLeftBandInfo(0)
            local mMin, mMax = C_AuctionHouse.GetTimeLeftBandInfo(1)
            local _, lMax = C_AuctionHouse.GetTimeLeftBandInfo(2)
            local _, vMax = C_AuctionHouse.GetTimeLeftBandInfo(3)
            return sMin, sMax, mMin, mMax, lMax, vMax
            "#,
        )
        .unwrap();
    assert_eq!(short_min, 0);
    assert_eq!(short_max, 30 * 60);
    assert_eq!(medium_min, 30 * 60);
    assert_eq!(medium_max, 2 * 60 * 60);
    assert_eq!(long_max, 12 * 60 * 60);
    assert_eq!(very_long_max, 48 * 60 * 60);
}

#[test]
fn get_time_left_band_info_returns_nothing_for_unknown_band() {
    let env = env();
    let count: i32 = env
        .eval("return select('#', C_AuctionHouse.GetTimeLeftBandInfo(99))")
        .unwrap();
    assert_eq!(count, 0);
}

#[test]
fn is_throttled_message_system_ready_reflects_state_flag() {
    let env = env();
    let default_ready: bool = env
        .eval("return C_AuctionHouse.IsThrottledMessageSystemReady()")
        .unwrap();
    assert!(default_ready, "default sim state is throttle-ready");

    {
        let mut state = env.state().borrow_mut();
        state.auction_throttle_ready = false;
    }
    let throttled: bool = env
        .eval("return C_AuctionHouse.IsThrottledMessageSystemReady()")
        .unwrap();
    assert!(!throttled, "flips to false after state mutation");
}

#[test]
fn should_auto_populate_price_reflects_state_flag() {
    let env = env();
    let default_auto: bool = env
        .eval("return C_AuctionHouse.ShouldAutoPopulatePrice()")
        .unwrap();
    assert!(default_auto);

    {
        let mut state = env.state().borrow_mut();
        state.auction_should_auto_populate_price = false;
    }
    let disabled: bool = env
        .eval("return C_AuctionHouse.ShouldAutoPopulatePrice()")
        .unwrap();
    assert!(!disabled);
}

#[test]
fn is_sell_item_valid_blocks_soulbound_items() {
    let env = env();
    // Hearthstone (6948): bonding=1 (BoP) → not sellable.
    let bop_valid: bool = env
        .eval("return C_AuctionHouse.IsSellItemValid({ itemID = 6948 })")
        .unwrap();
    assert!(!bop_valid);

    // Mooncloth: bonding=0 → sellable.
    let commodity_valid: bool = env
        .eval("return C_AuctionHouse.IsSellItemValid({ itemID = 14342 })")
        .unwrap();
    assert!(commodity_valid);
}

#[test]
fn is_sell_item_valid_returns_false_for_missing_location() {
    let env = env();
    let valid: bool = env
        .eval("return C_AuctionHouse.IsSellItemValid({})")
        .unwrap();
    assert!(!valid);
}

#[test]
fn get_cancel_cost_returns_5_percent_of_buyout() {
    let env = env();
    {
        let mut state = env.state().borrow_mut();
        state.auction_owned.push(OwnedAuction {
            auction_id: 4242,
            item_id: MOONCLOTH_ITEM_ID,
            item_level: 70,
            quantity: 5,
            bid_amount: 1_000,
            buyout_amount: 100_000,
            status: 0,
            time_left: 3,
            time_left_seconds: 12 * 3600,
        });
    }
    let cost: i64 = env
        .eval("return C_AuctionHouse.GetCancelCost(4242)")
        .unwrap();
    assert_eq!(cost, 5_000, "5% of 100_000 buyout");
}

#[test]
fn get_cancel_cost_returns_zero_for_unknown_auction() {
    let env = env();
    let cost: i64 = env
        .eval("return C_AuctionHouse.GetCancelCost(999999)")
        .unwrap();
    assert_eq!(cost, 0);
}

#[cfg(not(feature = "retail-12-1-5"))]
#[test]
fn get_available_post_count_returns_max_stack_minus_listed_quantity() {
    let env = env();
    {
        let mut state = env.state().borrow_mut();
        state.auction_owned.push(OwnedAuction {
            auction_id: 1,
            item_id: MOONCLOTH_ITEM_ID,
            item_level: 70,
            quantity: 5,
            bid_amount: 0,
            buyout_amount: 0,
            status: 0,
            time_left: 3,
            time_left_seconds: 12 * 3600,
        });
    }
    let available: i32 = env
        .eval("return C_AuctionHouse.GetAvailablePostCount({ itemID = 14342 })")
        .unwrap();
    let max_stack = if cfg!(feature = "client-ptr") {
        1000
    } else {
        20
    };
    assert_eq!(available, max_stack - 5);
}

#[cfg(feature = "client-retail")]
#[test]
fn get_available_post_count_reads_carried_stack_not_listings() {
    let env = env();
    env.exec(
        r#"
        A_Admin.ClearBags()
        A_Admin.ClearOwnedAuctions()
        A_Admin.AddBagItem(0, 2, 2840, 3)
        A_Admin.AddBagItem(0, 3, 2835, 7)
        A_Admin.AddOwnedAuction(101, 2840, 0, 10, 0, 100, 0, 2, 1800)
        assert(C_AuctionHouse.GetAvailablePostCount({bagID = 0, slotIndex = 2}) == 3)
        assert(C_AuctionHouse.GetAvailablePostCount({bagID = 0, slotIndex = 3}) == 7)
        assert(C_AuctionHouse.GetAvailablePostCount({bagID = 0, slotIndex = 4}) == 0)
        assert(C_AuctionHouse.GetAvailablePostCount({itemID = 2840}) == 0)
        A_Admin.SetMoney(500000)
        for _, sample in ipairs({{2, 3}, {3, 7}}) do
            local location = {bagID = 0, slotIndex = sample[1]}
            local before = C_AuctionHouse.GetNumOwnedAuctions()
            C_AuctionHouse.PostCommodity(location, 1, sample[2] + 1, 100)
            assert(C_AuctionHouse.GetNumOwnedAuctions() == before)
            assert(C_AuctionHouse.GetAvailablePostCount(location) == sample[2])
            C_AuctionHouse.PostCommodity(location, 1, sample[2], 100)
            assert(C_AuctionHouse.GetNumOwnedAuctions() == before + 1)
            assert(C_AuctionHouse.GetAvailablePostCount(location) == 0)
            assert(C_AuctionHouse.GetOwnedAuctionInfo(before + 1).quantity == sample[2])
        end
    "#,
    )
    .unwrap();
}

#[test]
fn get_available_post_count_returns_zero_for_unknown_item() {
    let env = env();
    let available: i32 = env
        .eval("return C_AuctionHouse.GetAvailablePostCount({})")
        .unwrap();
    assert_eq!(available, 0);
}

#[test]
fn get_item_commodity_status_classifies_item_vs_commodity() {
    let env = env();
    let (commodity, item, unknown): (i32, i32, i32) = env
        .eval(
            r#"
            return C_AuctionHouse.GetItemCommodityStatus({ itemID = 14342 }),
                   C_AuctionHouse.GetItemCommodityStatus({ itemID = 12640 }),
                   C_AuctionHouse.GetItemCommodityStatus({})
            "#,
        )
        .unwrap();
    assert_eq!(commodity, COMMODITY_STATUS_COMMODITY, "Mooncloth stacks");
    assert_eq!(
        item, COMMODITY_STATUS_ITEM,
        "Lionheart Helm is gear, not a commodity"
    );
    assert_eq!(unknown, COMMODITY_STATUS_UNKNOWN);
}

#[test]
fn get_quote_duration_remaining_defaults_to_zero() {
    let env = env();
    let remaining: i64 = env
        .eval("return C_AuctionHouse.GetQuoteDurationRemaining()")
        .unwrap();
    assert_eq!(remaining, 0);
}
