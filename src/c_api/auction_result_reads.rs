//! Bulk reads of the existing auction result cache.
// C_AuctionHouse.GetBids: AuctionHouseDocumentation.lua:207.
// C_AuctionHouse.GetNumReplicateItems: Retail AuctionHouseDocumentation.lua:536; Forever AuctionHouseDocumentation.lua:552.
// C_AuctionHouse.GetOwnedAuctions: Retail AuctionHouseDocumentation.lua:575; Forever AuctionHouseDocumentation.lua:591.
use super::{ensure_namespace, helpers::set_table_array};
use crate::event::Event;
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, create_string, create_table, create_table_with_fields,
};
use crate::lua_api::state::{BidAuction, OwnedAuction};
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    let ns = ensure_namespace(state, "C_AuctionHouse")?;
    table_set_rust_fn_static(state, ns, "GetNumReplicateItems", replicate_count)?;
    table_set_rust_fn_static(state, ns, "ReplicateItems", replicate_items)?;
    table_set_rust_fn_static(state, ns, "GetOwnedAuctions", owned_auctions)?;
    // Retail AuctionHouseDocumentation.lua:642,657; Forever:658,673.
    table_set_rust_fn_static(state, ns, "GetReplicateItemLink", replicate_link)?;
    table_set_rust_fn_static(state, ns, "GetReplicateItemTimeLeft", replicate_time_left)?;
    // Retail AuctionHouseDocumentation.lua:593; Forever:609.
    table_set_rust_fn_static(
        state,
        ns,
        "GetReplicateItemBattlePetInfo",
        replicate_battle_pet,
    )?;
    table_set_rust_fn_static(state, ns, "GetBids", bids)
}

/// VERIFIED (clean-room answer 512): a throttled call sends no request.
/// INFERRED: the reply of the server is `REPLICATE_ITEM_LIST_UPDATE` after the call.
fn replicate_items(state: &mut LuaState) -> LuaResult<u32> {
    let mut sim = borrow_state_mut(state)?;
    if sim.auction_throttle_ready {
        sim.events.push(Event {
            name: "REPLICATE_ITEM_LIST_UPDATE".into(),
            args: Vec::new(),
        });
    }
    Ok(0)
}

fn replicate_count(state: &mut LuaState) -> LuaResult<u32> {
    let count = borrow_state(state)?.auction_replicate_items.len();
    state.push(Val::Num(count as f64));
    Ok(1)
}

fn replicate_link(state: &mut LuaState) -> LuaResult<u32> {
    let index = u32::from_stack(state, 1)? as usize;
    let link = borrow_state(state)?
        .auction_replicate_items
        .get(index)
        .and_then(|row| row.item_link.clone());
    let value = link.map_or(Val::Nil, |link| create_string(state, &link));
    state.push(value);
    Ok(1)
}

fn replicate_time_left(state: &mut LuaState) -> LuaResult<u32> {
    let index = u32::from_stack(state, 1)? as usize;
    let time = borrow_state(state)?
        .auction_replicate_items
        .get(index)
        .map_or(0, |row| row.time_left);
    state.push(Val::Num(f64::from(time)));
    Ok(1)
}

fn replicate_battle_pet(state: &mut LuaState) -> LuaResult<u32> {
    let index = u32::from_stack(state, 1)? as usize;
    let pet = borrow_state(state)?
        .auction_replicate_items
        .get(index)
        .and_then(|row| row.battle_pet);
    let Some((creature, display)) = pet else {
        return Ok(0);
    };
    state.push(Val::Num(f64::from(creature)));
    state.push(Val::Num(f64::from(display)));
    Ok(2)
}

fn item_key(state: &mut LuaState, item: i32, level: i32) -> Val {
    // Same item-key defaults as the existing indexed auction reads.
    create_table_with_fields(
        state,
        &[
            ("itemID", Val::Num(f64::from(item))),
            ("itemLevel", Val::Num(f64::from(level))),
            ("itemSuffix", Val::Num(0.0)),
            ("battlePetSpeciesID", Val::Num(0.0)),
        ],
    )
}

fn owned_row(state: &mut LuaState, row: &OwnedAuction) -> Val {
    let key = item_key(state, row.item_id, row.item_level);
    create_table_with_fields(
        state,
        &[
            ("itemKey", key),
            ("auctionID", Val::Num(f64::from(row.auction_id))),
            ("status", Val::Num(f64::from(row.status))),
            ("quantity", Val::Num(f64::from(row.quantity))),
            ("timeLeft", Val::Num(f64::from(row.time_left))),
            ("timeLeftSeconds", Val::Num(row.time_left_seconds as f64)),
            ("bidAmount", Val::Num(row.bid_amount as f64)),
            ("buyoutAmount", Val::Num(row.buyout_amount as f64)),
        ],
    )
}

fn bid_row(state: &mut LuaState, row: &BidAuction) -> Val {
    let key = item_key(state, row.item_id, row.item_level);
    let bidder = row
        .bidder
        .as_deref()
        .map_or(Val::Nil, |name| create_string(state, name));
    create_table_with_fields(
        state,
        &[
            ("itemKey", key),
            ("auctionID", Val::Num(f64::from(row.auction_id))),
            ("timeLeft", Val::Num(f64::from(row.time_left))),
            ("bidAmount", Val::Num(row.bid_amount as f64)),
            ("buyoutAmount", Val::Num(row.buyout_amount as f64)),
            ("bidder", bidder),
        ],
    )
}

fn owned_auctions(state: &mut LuaState) -> LuaResult<u32> {
    let rows = borrow_state(state)?.auction_owned.clone();
    push_results(state, &rows, owned_row)
}

fn bids(state: &mut LuaState) -> LuaResult<u32> {
    let rows = borrow_state(state)?.auction_bids.clone();
    push_results(state, &rows, bid_row)
}

fn push_results<T>(
    state: &mut LuaState,
    rows: &[T],
    project: fn(&mut LuaState, &T) -> Val,
) -> LuaResult<u32> {
    let result = create_table(state);
    for (index, row) in rows.iter().enumerate() {
        let projected = project(state, row);
        set_table_array(state, result, index as i64 + 1, projected);
    }
    state.push(result);
    Ok(1)
}

#[cfg(test)]
#[test]
fn auction_result_arrays_track_supplied_rows() {
    crate::lua_api::WowLuaEnv::new().unwrap().exec(r#"
        A_Admin.ClearAuctionReplicateItems()
        A_Admin.ClearOwnedAuctions()
        A_Admin.ClearAuctionBids()
        assert(C_AuctionHouse.GetNumReplicateItems() == 0)
        assert(#C_AuctionHouse.GetOwnedAuctions() == 0 and #C_AuctionHouse.GetBids() == 0)
        A_Admin.AddAuctionReplicateItem("Temporal Alloy",134400,17,3,true,80,"Item Level")
        A_Admin.AddAuctionReplicateItem("Second Alloy",134401,6,2,true,70,"Item Level")
        A_Admin.AddOwnedAuction(101,501,70,3,90,150,0,2,200)
        A_Admin.AddOwnedAuction(102,502,80,4,80,180,0,3,300)
        A_Admin.AddAuctionBid(201,601,60,1,123,456,1,100,"Player-1-12345678")
        assert(C_AuctionHouse.GetNumReplicateItems() == 2)
        local owned = C_AuctionHouse.GetOwnedAuctions()
        assert(#owned == 2 and owned[1].auctionID == 101 and owned[2].itemKey.itemID == 502)
        assert(owned[2].quantity == 4 and owned[2].buyoutAmount == 180 and owned[2].timeLeftSeconds == 300)
        local bids = C_AuctionHouse.GetBids()
        assert(#bids == 1 and bids[1].auctionID == 201 and bids[1].itemKey.itemLevel == 60)
        assert(bids[1].bidder == "Player-1-12345678" and bids[1].bidAmount == 123)
        owned[2].quantity = 99; bids[1].bidAmount = 0
        assert(C_AuctionHouse.GetOwnedAuctions()[2].quantity == 4 and C_AuctionHouse.GetBids()[1].bidAmount == 123)
        A_Admin.ClearAuctionBids(); A_Admin.ClearOwnedAuctions(); A_Admin.ClearAuctionReplicateItems()
        assert(C_AuctionHouse.GetNumReplicateItems() == 0 and #C_AuctionHouse.GetBids() == 0 and #C_AuctionHouse.GetOwnedAuctions() == 0)
    "#).unwrap();
}

#[cfg(test)]
#[test]
fn replicate_details_follow_scan_row_order() {
    crate::lua_api::WowLuaEnv::new().unwrap().exec(r#"
        A_Admin.ClearAuctionReplicateItems()
        A_Admin.AddAuctionReplicateItem("First Alloy",134400,17,3,true,80,"Item Level","|Hitem:123|h[First Alloy]|h",2)
        A_Admin.AddAuctionReplicateItem("Second Alloy",134401,6,2,true,70,"Item Level","|Hitem:456|h[Second Alloy]|h",4)
        assert(C_AuctionHouse.GetReplicateItemInfo(0) == "First Alloy")
        assert(C_AuctionHouse.GetReplicateItemLink(0) == "|Hitem:123|h[First Alloy]|h")
        assert(C_AuctionHouse.GetReplicateItemTimeLeft(0) == 2)
        assert(C_AuctionHouse.GetReplicateItemInfo(1) == "Second Alloy")
        assert(C_AuctionHouse.GetReplicateItemLink(1) == "|Hitem:456|h[Second Alloy]|h")
        assert(C_AuctionHouse.GetReplicateItemTimeLeft(1) == 4)
        A_Admin.ClearAuctionReplicateItems()
        assert(C_AuctionHouse.GetReplicateItemLink(0) == nil)
        assert(C_AuctionHouse.GetReplicateItemTimeLeft(0) == 0)
    "#).unwrap();
}

#[cfg(test)]
#[test]
fn replicate_battle_pet_info_follows_scan_rows() {
    crate::lua_api::WowLuaEnv::new()
        .unwrap()
        .exec(
            r#"
        A_Admin.ClearAuctionReplicateItems()
        A_Admin.AddAuctionReplicateItem("First Pet",134400,1,3,true,25,"Pet Level",nil,1,101,501)
        A_Admin.AddAuctionReplicateItem("Second Pet",134401,1,3,true,25,"Pet Level",nil,2,102,502)
        A_Admin.AddAuctionReplicateItem("Plain Item",134402,1,3,true,70,"Item Level")
        local creature,display = C_AuctionHouse.GetReplicateItemBattlePetInfo(0)
        assert(creature == 101 and display == 501)
        creature,display = C_AuctionHouse.GetReplicateItemBattlePetInfo(1)
        assert(creature == 102 and display == 502)
        assert(select('#', C_AuctionHouse.GetReplicateItemBattlePetInfo(2)) == 0)
        A_Admin.ClearAuctionReplicateItems()
        assert(select('#', C_AuctionHouse.GetReplicateItemBattlePetInfo(0)) == 0)
    "#,
        )
        .unwrap();
}
