use super::*;

pub(in crate::lua_api::state) fn default_auction_browse_results() -> Vec<AuctionBrowseResult> {
    use crate::client_profile::{ACTIVE, ClientProfile};
    if matches!(
        ACTIVE,
        ClientProfile::Wrath
            | ClientProfile::Mists
            | ClientProfile::Era
            | ClientProfile::Anniversary
    ) {
        return classic_browse_results();
    }
    vec![
        AuctionBrowseResult {
            auction_id: Some(1),
            item_id: 210935,
            item_level: 70,
            min_price: 25_000,
            total_quantity: 400,
            contains_owner_item: false,
        },
        AuctionBrowseResult {
            auction_id: Some(2),
            item_id: 122245,
            item_level: 50,
            min_price: 1_500_000,
            total_quantity: 1,
            contains_owner_item: true,
        },
    ]
}

/// Items every classic client has: Refreshing Spring Water and Gnoll Casting
/// Gloves. The classic frames color rows by quality, which ends at 6 there.
fn classic_browse_results() -> Vec<AuctionBrowseResult> {
    let listing = |auction_id, item_id, min_price, total_quantity| AuctionBrowseResult {
        auction_id: Some(auction_id),
        item_id,
        item_level: 0,
        min_price,
        total_quantity,
        contains_owner_item: false,
    };
    vec![listing(1, 159, 500, 20), listing(2, 892, 15_000, 1)]
}

/// Seed the `SimState.auction_replicate_items` list with two
/// commodity rows so `GetReplicateItemInfo(index)` returns data for
/// both index 1 and 2.
pub(in crate::lua_api::state) fn default_auction_replicate_items() -> Vec<AuctionReplicateItem> {
    vec![
        AuctionReplicateItem {
            name: "Aqirite".into(),
            texture: 0,
            count: 20,
            quality_id: 2,
            usable: true,
            level: 70,
            level_type: "Item Level".into(),
            item_link: None,
            time_left: 0,
            battle_pet: None,
        },
        AuctionReplicateItem {
            name: "Burnished Helm of Might".into(),
            texture: 133071,
            count: 1,
            quality_id: 3,
            usable: true,
            level: 50,
            level_type: "Item Level".into(),
            item_link: None,
            time_left: 0,
            battle_pet: None,
        },
    ]
}
