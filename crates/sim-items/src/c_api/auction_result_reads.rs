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

pub fn register(state: &mut LuaState) -> LuaResult<()> {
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
