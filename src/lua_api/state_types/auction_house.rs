//! Auction House sim-state types.

use std::collections::HashMap;

/// One row of the Auction House Browse results list. Drives
/// `C_AuctionHouse.GetBrowseResults`. Seeded with a couple of
/// representative entries.
#[derive(Debug, Clone)]
pub struct AuctionBrowseResult {
    pub auction_id: Option<i64>,
    pub item_id: i32,
    pub item_level: i32,
    /// Seller-posted minimum price in copper.
    pub min_price: i64,
    pub total_quantity: i32,
    pub contains_owner_item: bool,
}

/// One row of the Auction House replicate scan (commodities listing
/// snapshot). Drives `C_AuctionHouse.GetReplicateItemInfo`.
#[derive(Debug, Clone)]
pub struct AuctionReplicateItem {
    pub name: String,
    pub texture: u32,
    pub count: i32,
    pub quality_id: i32,
    pub usable: bool,
    pub level: i32,
    pub level_type: String,
    pub item_link: Option<String>,
    pub time_left: u32,
    pub battle_pet: Option<(u32, u32)>,
}

/// One row of the player's *own* posted auctions (Auctions tab).
/// Drives `C_AuctionHouse.GetNumOwnedAuctions` /
/// `GetOwnedAuctionInfo`. Real retail returns a richer shape; the
/// fields here are the ones the Auctions panel templates actually
/// read.
#[derive(Debug, Clone)]
pub struct OwnedAuction {
    /// Unique auction id assigned by the server. Tests can pass any
    /// non-zero value; the panel uses it as the row key.
    pub auction_id: i32,
    pub item_id: i32,
    pub item_level: i32,
    pub quantity: i32,
    /// Highest bid in copper (0 when no bid has been placed).
    pub bid_amount: i64,
    /// Buyout price in copper (0 when none was set).
    pub buyout_amount: i64,
    /// `Enum.AuctionStatus` (0 = Active, 1 = Sold).
    pub status: i32,
    /// `Enum.AuctionHouseTimeLeftBand` (1 = Short … 4 = VeryLong).
    pub time_left: i32,
    /// Remaining auction duration in seconds.
    pub time_left_seconds: i64,
}

/// Canonical `ItemKey` tuple: `(itemID, itemLevel, itemSuffix,
/// battlePetSpeciesID)`. Used as the lookup key for
/// `state.auction_item_searches` so the same query that returned a row
/// can later read or refresh it. Tests build it via the helper that
/// matches `MakeItemKey`'s shape.
pub type ItemSearchKey = (i32, i32, i32, i32);

/// Per-search-key result bucket. Drives the
/// `C_AuctionHouse.GetNumItemSearchResults` /
/// `GetItemSearchResultInfo` family. `has_full_results == false`
/// signals the addon's "load more" button (i.e. the next
/// `RequestMoreItemSearchResults` call should refill the bucket).
#[derive(Debug, Clone, Default)]
pub struct ItemSearchResults {
    pub entries: Vec<ItemSearchResultInfo>,
    pub has_full_results: bool,
}

/// One row of an item-search result list. Mirrors the canonical retail
/// shape consumed by `AuctionHouseItemBuyFrame.lua`. The 13 fields
/// match the public `ItemSearchResultInfo` struct in
/// `AuctionHouseDocumentation.lua`.
#[derive(Debug, Clone)]
pub struct ItemSearchResultInfo {
    pub owners: Vec<String>,
    /// `Enum.AuctionHouseTimeLeftBand` (0..3).
    pub time_left: i32,
    pub auction_id: i64,
    pub quantity: i32,
    pub item_link: Option<String>,
    pub contains_owner_item: bool,
    pub contains_account_item: bool,
    pub contains_socketed_item: bool,
    /// `nil` when no bid; player GUID when the player is the high
    /// bidder; any other string when another bidder leads.
    pub bidder: Option<String>,
    pub min_bid: Option<i64>,
    pub bid_amount: Option<i64>,
    pub buyout_amount: Option<i64>,
    pub time_left_seconds: i64,
}

/// Per-itemID commodity-search result bucket. Drives the
/// `C_AuctionHouse.GetNumCommoditySearchResults` /
/// `GetCommoditySearchResultInfo` family. Commodity searches do not use
/// the full `ItemKey` tuple — commodities are stack-only items so the
/// `itemID` alone uniquely identifies the listing pile.
/// `has_full_results == false` signals the addon's "load more" button.
#[derive(Debug, Clone, Default)]
pub struct CommoditySearchResults {
    pub entries: Vec<CommoditySearchResultInfo>,
    pub has_full_results: bool,
}

/// One row of a commodity search result list. Mirrors the canonical
/// retail shape consumed by `AuctionHouseCommoditiesBuyFrame.lua` to
/// render the per-unit pricing list.
#[derive(Debug, Clone)]
pub struct CommoditySearchResultInfo {
    pub item_id: i32,
    pub quantity: i32,
    /// Per-unit price in copper. Lowest unit price posts first.
    pub unit_price: i64,
    pub auction_id: i64,
    pub owners: Vec<String>,
    pub time_left_seconds: i64,
    /// How many of `quantity` belong to the player. Used by the buy UI
    /// to gray out rows that would buy back the player's own listing.
    pub num_owner_items: i32,
    pub contains_owner_item: bool,
    pub contains_account_item: bool,
}

/// One sort spec from the `sorts` table accepted by `SendBrowseQuery`,
/// `SendSearchQuery`, `SendSellSearchQuery`, and `SearchForFavorites`.
/// Matches retail's `AuctionHouseSortType` shape.
#[derive(Debug, Clone)]
pub struct AuctionSortSpec {
    /// Numeric `Enum.AuctionHouseSortOrder` (column index).
    pub sort_order: i32,
    pub reverse_sort: bool,
}

/// One row from `BrowseQuery.itemClassFilters`. Mirrors retail's
/// `AuctionHouseItemClassFilter` struct.
#[derive(Debug, Clone)]
pub struct AuctionItemClassFilter {
    pub class_id: i32,
    pub sub_class_id: Option<i32>,
    pub inventory_type: Option<i32>,
}

/// Captured `BrowseQuery` payload stored into
/// `state.auction_last_browse_query` when `SendBrowseQuery` runs. Mirrors
/// retail's `AuctionHouseBrowseQuery` struct so tests can introspect the
/// most-recent query exactly the way the addon submitted it.
#[derive(Debug, Clone, Default)]
pub struct BrowseQuery {
    pub favorites_only: bool,
    /// `(itemID, itemLevel)` of `SearchForItemKeys`; `None` for the other searches.
    pub item_keys: Option<Vec<(i32, i32)>>,
    pub search_string: String,
    pub sorts: Vec<AuctionSortSpec>,
    pub min_level: Option<i32>,
    pub max_level: Option<i32>,
    /// `Enum.AuctionHouseFilter` ids.
    pub filters: Vec<i32>,
    pub item_class_filters: Vec<AuctionItemClassFilter>,
}

/// Distinguishes an item-style sell quote (single-row post with bid +
/// buyout) from a commodity-style sell quote (stack post with a unit
/// price). Drives the dispatch in `ConfirmPostItem`/`ConfirmPostCommodity`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AuctionSellQuoteKind {
    Item,
    Commodity,
}

/// In-flight sell quote stored into `state.auction_sell_quote` when
/// `PostItem`/`PostCommodity` runs. Mirrors the retail flow where
/// `PostX` validates + computes the deposit and `ConfirmPostX`
/// finalizes the listing using the pending quote. `CancelSell` clears
/// it without firing any event.
#[derive(Debug, Clone)]
pub struct AuctionSellQuote {
    pub kind: AuctionSellQuoteKind,
    pub item_id: i32,
    /// 1-based duration index (1 = 12h, 2 = 24h, 3 = 48h).
    pub duration: i32,
    pub quantity: i32,
    /// Per-unit price for commodities, buyout for items. Matches the
    /// shape `AuctionHouseSellFrame` posts to the server.
    pub unit_price: i64,
    /// Copper amount the player must pay to list. `CalculateItemDeposit`
    /// / `CalculateCommodityDeposit` stamp this when the quote is
    /// captured so `Confirm*` can deduct without re-computing.
    pub deposit: i64,
}

/// Side-index entry written when a row enters
/// `auction_browse_results` / `auction_owned` / `auction_bids` so
/// `C_AuctionHouse.GetAuctionInfoByID` can answer in O(1) without
/// rescanning every list. Mirrors the 5-tuple Blizzard's
/// `GetAuctionInfoByID` returns: `(owner, bid, buyout, deposit,
/// consortiumCut)`.
#[derive(Debug, Clone)]
pub struct AuctionRowInfo {
    pub owner: String,
    pub bid_amount: i64,
    pub buyout_amount: i64,
    pub deposit: i64,
    /// Server's consortium / commission fee in copper. The retail
    /// formula varies by realm; the sim stores whatever the seeder
    /// passed in so tests can assert exact pass-through.
    pub consortium_cut: i64,
}

/// In-flight commodity-purchase quote written by
/// `StartCommoditiesPurchase` and consumed by
/// `ConfirmCommoditiesPurchase` / `CancelCommoditiesPurchase`. Mirrors
/// the retail flow where Start computes a guaranteed total and Confirm
/// commits to it within the quote window.
#[derive(Debug, Clone)]
pub struct CommodityPurchaseQuote {
    pub item_id: i32,
    pub quantity: i32,
    /// Total copper the player will pay if they confirm before the
    /// quote expires. Sum of cheapest-first unit prices times their
    /// drained quantities.
    pub total_price: i64,
    /// Simulation clock deadline in seconds since startup.
    pub expires_at: f64,
}

/// One row of the player's active bid list (Bids tab). Drives
/// `C_AuctionHouse.GetNumBids` / `GetBidInfo`. The bidder field uses
/// the same shape Blizzard expects from `GetBidStatus`: nil = no bid,
/// player GUID = player's current high bid, anything else = another
/// bidder currently leads.
#[derive(Debug, Clone)]
pub struct BidAuction {
    pub auction_id: i32,
    pub item_id: i32,
    pub item_level: i32,
    pub quantity: i32,
    pub bid_amount: i64,
    pub buyout_amount: i64,
    /// `Enum.AuctionHouseTimeLeftBand` (1 = Short … 4 = VeryLong).
    pub time_left: i32,
    /// Remaining auction duration in seconds.
    pub time_left_seconds: i64,
    pub bidder: Option<String>,
}

/// The money that a bid or buyout needs and takes: the leading bidder pays only the
/// difference to the present bid. VERIFIED (474) for the wallet test on Retail, PTR,
/// Forever and Mists. INFERRED for the charge, and for Era, Anniversary and Wrath.
pub(crate) fn needed_auction_money(price: i64, present_bid: i64, player_leads: bool) -> i64 {
    if player_leads {
        price - present_bid
    } else {
        price
    }
}

/// Client-side state of the classic `Blizzard_AuctionUI`: the sort order of
/// each list, the last browse query and whether the Auctions tab is shown.
/// The auctions themselves stay in the shared auction lists of `SimState`.
#[derive(Debug, Clone, Default)]
pub struct LegacyAuctionState {
    /// Sort criteria per list (`list`, `bidder`, `owner`). The last is primary.
    pub sorts: HashMap<String, Vec<LegacyAuctionSort>>,
    /// The last browse query; `None` shows every browse row in supplied order.
    pub query: Option<LegacyAuctionQuery>,
    pub auctions_tab_showing: bool,
}

#[derive(Debug, Clone)]
pub struct LegacyAuctionSort {
    pub column: String,
    pub reverse: bool,
}

/// The filters of one `QueryAuctionItems` call.
#[derive(Debug, Clone, Default)]
pub struct LegacyAuctionQuery {
    pub text: String,
    pub exact_match: bool,
    /// Required level bounds; 0 is no bound.
    pub min_level: i32,
    pub max_level: i32,
    pub usable_only: bool,
    pub min_quality: i32,
    /// An item passes if the list is empty or one entry accepts it.
    pub categories: Vec<LegacyAuctionCategory>,
    pub page: usize,
    pub get_all: bool,
}

#[derive(Debug, Clone, Copy)]
pub struct LegacyAuctionCategory {
    pub class_id: u8,
    pub subclass_id: Option<u8>,
    pub inventory_type: Option<u8>,
}
