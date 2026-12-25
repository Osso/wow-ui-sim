use super::*;
use crate::lua_api::state_defaults::CLIENT_ITEMS;

pub(in crate::lua_api::state) fn default_auction_browse_results() -> Vec<AuctionBrowseResult> {
    if is_classic_auction_client() {
        return classic_browse_results();
    }
    let [(material, material_level), (armor, armor_level)] = CLIENT_ITEMS.auctions;
    vec![
        AuctionBrowseResult {
            auction_id: Some(1),
            item_id: material as i32,
            item_level: material_level,
            min_price: 25_000,
            total_quantity: 400,
            contains_owner_item: false,
        },
        AuctionBrowseResult {
            auction_id: Some(2),
            item_id: armor as i32,
            item_level: armor_level,
            min_price: 1_500_000,
            total_quantity: 1,
            contains_owner_item: true,
        },
    ]
}

fn is_classic_auction_client() -> bool {
    use crate::client_profile::{ACTIVE, ClientProfile};
    matches!(
        ACTIVE,
        ClientProfile::Wrath
            | ClientProfile::Mists
            | ClientProfile::Era
            | ClientProfile::Anniversary
    )
}

/// The classic frames color rows by quality, which ends at 6 there.
fn classic_browse_results() -> Vec<AuctionBrowseResult> {
    let [(water, _), (gloves, _)] = CLIENT_ITEMS.auctions;
    let listing = |auction_id, item_id: u32, min_price, total_quantity| AuctionBrowseResult {
        auction_id: Some(auction_id),
        item_id: item_id as i32,
        item_level: 0,
        min_price,
        total_quantity,
        contains_owner_item: false,
    };
    vec![listing(1, water, 500, 20), listing(2, gloves, 15_000, 1)]
}

/// Seed the `SimState.auction_replicate_items` list with two
/// commodity rows so `GetReplicateItemInfo(index)` returns data for
/// both index 1 and 2.
pub(in crate::lua_api::state) fn default_auction_replicate_items() -> Vec<AuctionReplicateItem> {
    if is_classic_auction_client() {
        return classic_replicate_items();
    }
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

/// The items of [`classic_browse_results`], with their values from the item table.
fn classic_replicate_items() -> Vec<AuctionReplicateItem> {
    let listing = |name: &str, texture, count, quality_id, level| AuctionReplicateItem {
        name: name.into(),
        texture,
        count,
        quality_id,
        usable: true,
        level,
        level_type: "Item Level".into(),
        item_link: None,
        time_left: 0,
        battle_pet: None,
    };
    vec![
        listing("Refreshing Spring Water", 132788, 20, 1, 1),
        listing("Gnoll Casting Gloves", 132938, 1, 2, 14),
    ]
}
