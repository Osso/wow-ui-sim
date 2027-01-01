use serde::Deserialize;
use std::time::Duration;

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BlackMarketItem {
    #[serde(rename = "marketID")]
    pub market_id: u32,
    #[serde(rename = "itemID")]
    _item_id: u32,
    pub name: String,
    pub texture: String,
    pub quantity: u32,
    pub item_type: String,
    pub usable: bool,
    pub level: u32,
    pub level_type: String,
    pub seller_name: String,
    pub min_bid: u64,
    pub min_increment: u64,
    pub curr_bid: u64,
    pub you_have_high_bid: bool,
    pub num_bids: u32,
    pub time_left: i32,
    pub link: String,
    pub quality: u32,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BlackMarketState {
    pub items: Vec<BlackMarketItem>,
    #[serde(rename = "hotItemMarketID")]
    pub hot_item_market_id: Option<u32>,
    pub view_only: bool,
    #[serde(skip)]
    pub interaction_open: bool,
    /// The clock at the last accepted `RequestItems` of this interaction.
    #[serde(skip)]
    last_request: Option<Duration>,
}

impl BlackMarketState {
    /// Take one list request at the clock value `now`. The first request after the open has no limit.
    pub fn accept_request(&mut self, now: Duration) -> bool {
        let limited = self
            .last_request
            .is_some_and(|last| now <= last + REQUEST_INTERVAL);
        if !self.interaction_open || limited {
            return false;
        }
        self.last_request = Some(now);
        true
    }

    pub fn hot_item(&self) -> Option<&BlackMarketItem> {
        let market_id = self.hot_item_market_id?;
        self.items.iter().find(|item| item.market_id == market_id)
    }
}

/// VERIFIED: the client compares with the last request plus 1. INFERRED: the unit is seconds.
const REQUEST_INTERVAL: Duration = Duration::from_secs(1);
