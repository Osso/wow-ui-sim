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
    /// The client has a list: an answer to an earlier request, or one that the NPC sent by itself.
    #[serde(skip)]
    has_list: bool,
}

impl BlackMarketState {
    /// Take one list request at the clock value `now`. The first request after the open has no limit.
    pub fn accept_request(&mut self, now: Duration, answer_waits: bool) -> bool {
        let limited = self
            .last_request
            .is_some_and(|last| now <= last + REQUEST_INTERVAL);
        if !self.interaction_open || limited {
            return false;
        }
        self.has_list = self.is_answered(answer_waits);
        self.last_request = Some(now);
        true
    }

    /// Whether the client has the list. `answer_waits`: the answer to the last request is not sent yet.
    fn is_answered(&self, answer_waits: bool) -> bool {
        self.has_list || (self.last_request.is_some() && !answer_waits)
    }

    /// The NPC of the open market sends another list.
    pub fn replace_list(&mut self, supplied: &Self) {
        self.items.clone_from(&supplied.items);
        self.hot_item_market_id = supplied.hot_item_market_id;
        self.has_list = true;
    }

    /// The list that the client has: none before the first answer.
    pub fn known_items(&self, answer_waits: bool) -> &[BlackMarketItem] {
        if self.is_answered(answer_waits) {
            &self.items
        } else {
            &[]
        }
    }
}

/// VERIFIED: the client compares with the last request plus 1. INFERRED: the unit is seconds.
const REQUEST_INTERVAL: Duration = Duration::from_secs(1);
