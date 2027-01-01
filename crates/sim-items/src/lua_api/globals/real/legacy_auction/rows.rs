//! The rows each classic auction list shows, in the order its frame indexes them.

use super::query;
use crate::items::ItemInfo;
use crate::lua_api::SimState;
use crate::lua_api::globals::unit_misc::existing_guid_for_unit;
use crate::lua_api::state::{AuctionBrowseResult, BidAuction, LegacyAuctionSort, OwnedAuction};
use std::cmp::Ordering;

/// `NUM_AUCTION_ITEMS_PER_PAGE` of `Blizzard_AuctionUI`.
const PAGE_SIZE: usize = 50;
const STATUS_ACTIVE: i32 = 0;
const TIME_LEFT_VERY_LONG: i32 = 4;
/// Seller of browse rows that were supplied without one.
const BROWSE_SELLER: &str = "Browse Seller";
/// INFERRED: the next bid must exceed the standing bid by 5%.
const BID_INCREMENT_PERCENT: i64 = 5;

pub(super) struct LegacyRow {
    /// Position of the row in its `SimState` list.
    pub source: usize,
    pub auction_id: i64,
    pub item_id: i32,
    pub item: Option<&'static ItemInfo>,
    pub quantity: i32,
    pub min_bid: i64,
    pub min_increment: i64,
    pub buyout: i64,
    /// Standing bid; 0 when nobody has bid.
    pub bid: i64,
    pub high_bidder: bool,
    pub owner: Option<String>,
    pub sale_status: i32,
    pub time_left: i32,
}

impl LegacyRow {
    /// The least amount the next bid can be.
    pub(super) fn required_bid(&self) -> i64 {
        if self.bid > 0 {
            self.bid + self.min_increment
        } else {
            self.min_bid
        }
    }

    fn current_price(&self) -> i64 {
        if self.bid > 0 { self.bid } else { self.min_bid }
    }

    fn name(&self) -> &str {
        self.item.map_or("", |item| item.name)
    }
}

/// The shown rows of `list` and the number of rows that match.
pub(super) fn listing(sim: &SimState, list: &str) -> (Vec<LegacyRow>, usize) {
    let mut rows: Vec<LegacyRow> = match list {
        "list" => return browse_listing(sim),
        "owner" => (sim.auction_owned.iter().enumerate())
            .map(|(source, entry)| owned_row(sim, source, entry))
            .collect(),
        "bidder" => (sim.auction_bids.iter().enumerate())
            .map(|(source, entry)| bid_row(sim, source, entry))
            .collect(),
        _ => Vec::new(),
    };
    sort_rows(&mut rows, sim.legacy_auction.sorts.get(list));
    let total = rows.len();
    (rows, total)
}

/// The row at a 1-based frame index.
pub(super) fn row_at(sim: &SimState, list: &str, index: i64) -> Option<LegacyRow> {
    let index = usize::try_from(index).ok()?.checked_sub(1)?;
    let mut rows = listing(sim, list).0;
    (index < rows.len()).then(|| rows.swap_remove(index))
}

fn browse_listing(sim: &SimState) -> (Vec<LegacyRow>, usize) {
    let mut rows: Vec<LegacyRow> = (sim.auction_browse_results.iter().enumerate())
        .map(|(source, entry)| browse_row(sim, source, entry))
        .collect();
    let Some(request) = &sim.legacy_auction.query else {
        let total = rows.len();
        return (rows, total);
    };
    rows.retain(|row| query::matches(request, sim.player.level, row));
    sort_rows(&mut rows, sim.legacy_auction.sorts.get("list"));
    let total = rows.len();
    if !request.get_all {
        let start = request.page.saturating_mul(PAGE_SIZE);
        rows = rows.into_iter().skip(start).take(PAGE_SIZE).collect();
    }
    (rows, total)
}

fn browse_row(sim: &SimState, source: usize, entry: &AuctionBrowseResult) -> LegacyRow {
    let auction_id = entry.auction_id.unwrap_or(source as i64 + 1);
    let standing = sim
        .auction_bids
        .iter()
        .find(|bid| i64::from(bid.auction_id) == auction_id);
    let bid = standing.map_or(0, |bid| bid.bid_amount);
    let owner = sim
        .auction_index
        .get(&auction_id)
        .map_or(BROWSE_SELLER, |info| info.owner.as_str());
    LegacyRow {
        source,
        auction_id,
        item_id: entry.item_id,
        item: listed_item(sim, entry.item_id),
        quantity: entry.total_quantity,
        min_bid: entry.min_price,
        min_increment: bid_increment(bid),
        buyout: entry.min_price,
        bid,
        high_bidder: standing.is_some_and(|bid| is_player_bid(sim, bid)),
        owner: Some(owner.to_string()),
        sale_status: STATUS_ACTIVE,
        time_left: TIME_LEFT_VERY_LONG,
    }
}

fn owned_row(sim: &SimState, source: usize, entry: &OwnedAuction) -> LegacyRow {
    let auction_id = i64::from(entry.auction_id);
    let start_bid = sim
        .auction_index
        .get(&auction_id)
        .map_or(entry.bid_amount, |info| info.bid_amount);
    LegacyRow {
        source,
        auction_id,
        item_id: entry.item_id,
        item: listed_item(sim, entry.item_id),
        quantity: entry.quantity,
        min_bid: entry.bid_amount.max(start_bid),
        min_increment: bid_increment(entry.bid_amount),
        buyout: entry.buyout_amount,
        bid: entry.bid_amount,
        high_bidder: false,
        owner: None,
        sale_status: entry.status,
        time_left: entry.time_left,
    }
}

fn bid_row(sim: &SimState, source: usize, entry: &BidAuction) -> LegacyRow {
    LegacyRow {
        source,
        auction_id: i64::from(entry.auction_id),
        item_id: entry.item_id,
        item: listed_item(sim, entry.item_id),
        quantity: entry.quantity,
        min_bid: entry.bid_amount,
        min_increment: bid_increment(entry.bid_amount),
        buyout: entry.buyout_amount,
        bid: entry.bid_amount,
        high_bidder: is_player_bid(sim, entry),
        owner: Some(BROWSE_SELLER.to_string()),
        sale_status: STATUS_ACTIVE,
        time_left: entry.time_left,
    }
}

fn listed_item(sim: &SimState, item_id: i32) -> Option<&'static ItemInfo> {
    sim.item_info(u32::try_from(item_id).ok()?)
}

fn is_player_bid(sim: &SimState, bid: &BidAuction) -> bool {
    bid.bidder.is_some() && bid.bidder == existing_guid_for_unit(sim, "player")
}

fn bid_increment(bid: i64) -> i64 {
    if bid == 0 {
        0
    } else {
        (bid * BID_INCREMENT_PERCENT / 100).max(1)
    }
}

/// The criterion that was set last is the primary one.
fn sort_rows(rows: &mut [LegacyRow], sorts: Option<&Vec<LegacyAuctionSort>>) {
    let Some(sorts) = sorts else {
        return;
    };
    rows.sort_by(|left, right| {
        sorts
            .iter()
            .rev()
            .map(|sort| {
                let order = compare(&sort.column, left, right);
                if sort.reverse { order.reverse() } else { order }
            })
            .find(|order| order.is_ne())
            .unwrap_or(Ordering::Equal)
    });
}

fn compare(column: &str, left: &LegacyRow, right: &LegacyRow) -> Ordering {
    match column {
        "name" => left.name().cmp(right.name()),
        "seller" => left.owner.cmp(&right.owner),
        _ => numeric_key(column, left).cmp(&numeric_key(column, right)),
    }
}

/// INFERRED: the value each `Blizzard_AuctionData.lua` sort column orders by.
fn numeric_key(column: &str, row: &LegacyRow) -> i64 {
    let per_unit = |price: i64| price / i64::from(row.quantity.max(1));
    match column {
        "quality" => row.item.map_or(0, |item| i64::from(item.quality)),
        "level" => row.item.map_or(0, |item| i64::from(item.required_level)),
        "duration" => i64::from(row.time_left),
        "quantity" => i64::from(row.quantity),
        "status" => i64::from(row.sale_status) * 2 + i64::from(row.high_bidder),
        "bid" => row.current_price(),
        "buyout" | "totalbuyout" => row.buyout,
        "minbidbuyout" if row.buyout > 0 => row.buyout,
        "minbidbuyout" => row.current_price(),
        "unitbid" => per_unit(row.current_price()),
        "unitprice" => per_unit(row.buyout),
        _ => 0,
    }
}
