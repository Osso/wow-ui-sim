pub trait AuctionRow {
    fn item_id(&self) -> i32;
    fn item_level(&self) -> i32;
    fn auction_id(&self) -> i32;
    fn quantity(&self) -> i32;
    fn bid_amount(&self) -> i64;
    fn buyout_amount(&self) -> i64;
    fn time_left(&self) -> i32;
    fn time_left_seconds(&self) -> i64;
}

impl AuctionRow for OwnedAuction {
    fn item_id(&self) -> i32 {
        self.item_id
    }

    fn item_level(&self) -> i32 {
        self.item_level
    }

    fn auction_id(&self) -> i32 {
        self.auction_id
    }

    fn quantity(&self) -> i32 {
        self.quantity
    }

    fn bid_amount(&self) -> i64 {
        self.bid_amount
    }

    fn buyout_amount(&self) -> i64 {
        self.buyout_amount
    }

    fn time_left(&self) -> i32 {
        self.time_left
    }

    fn time_left_seconds(&self) -> i64 {
        self.time_left_seconds
    }
}

impl AuctionRow for BidAuction {
    fn item_id(&self) -> i32 {
        self.item_id
    }

    fn item_level(&self) -> i32 {
        self.item_level
    }

    fn auction_id(&self) -> i32 {
        self.auction_id
    }

    fn quantity(&self) -> i32 {
        self.quantity
    }

    fn bid_amount(&self) -> i64 {
        self.bid_amount
    }

    fn buyout_amount(&self) -> i64 {
        self.buyout_amount
    }

    fn time_left(&self) -> i32 {
        self.time_left
    }

    fn time_left_seconds(&self) -> i64 {
        self.time_left_seconds
    }
}
