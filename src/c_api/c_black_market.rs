//! VERIFIED (R88em): current Black Market listings and hot-item lookup share entries.
//! INFERRED (R88em): supplied-state and bid-result event modeling.

use std::collections::HashSet;

use crate::c_api::helpers::ensure_namespace;
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string};
use crate::lua_bridge::{FromStack, TableBuilder, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};
use serde::Deserialize;

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct BlackMarketItem {
    #[serde(rename = "marketID")]
    market_id: u32,
    #[serde(rename = "itemID")]
    _item_id: u32,
    name: String,
    texture: String,
    quantity: u32,
    item_type: String,
    usable: bool,
    level: u32,
    level_type: String,
    seller_name: String,
    min_bid: u64,
    min_increment: u64,
    curr_bid: u64,
    you_have_high_bid: bool,
    num_bids: u32,
    time_left: i32,
    link: String,
    quality: u32,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct BlackMarketState {
    items: Vec<BlackMarketItem>,
    #[serde(rename = "hotItemMarketID")]
    hot_item_market_id: Option<u32>,
    view_only: bool,
    #[serde(skip)]
    interaction_open: bool,
}

impl BlackMarketState {
    fn hot_item(&self) -> Option<&BlackMarketItem> {
        let market_id = self.hot_item_market_id?;
        self.items.iter().find(|item| item.market_id == market_id)
    }
}

// INFERRED (R88em; native evidence pending): simulator bid-result codes.
const BID_RESULT_SUCCESS: u32 = 0;
const BID_RESULT_BELOW_MINIMUM: u32 = 1;
const BID_RESULT_MARKET_NOT_FOUND: u32 = 2;

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    let namespace = ensure_namespace(state, "C_BlackMarket")?;
    table_set_rust_fn_static(state, namespace, "Close", close)?;
    table_set_rust_fn_static(state, namespace, "RequestItems", request_items)?;
    table_set_rust_fn_static(state, namespace, "ItemPlaceBid", item_place_bid)?;
    table_set_rust_fn_static(state, namespace, "IsViewOnly", is_view_only)?;
    table_set_rust_fn_static(state, namespace, "GetNumItems", get_num_items)?;
    table_set_rust_fn_static(state, namespace, "GetHotItem", get_hot_item)?;
    table_set_rust_fn_static(state, namespace, "GetItemInfoByID", get_item_info_by_id)?;
    table_set_rust_fn_static(
        state,
        namespace,
        "GetItemInfoByIndex",
        get_item_info_by_index,
    )
}

/// The Glue Lua state of Mists has no `C_BlackMarket`. VERIFIED (clean-room answer 341).
#[cfg(feature = "client-mists")]
pub(crate) fn update_screen_registration(state: &mut LuaState) -> LuaResult<()> {
    if borrow_state(state)?.screen_kind.is_glue() {
        return rilua::LuaApiMut::set_global_val(state, "C_BlackMarket", Val::Nil);
    }
    register(state)
}

pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder.set_function("SetBlackMarketState", set_black_market_state)
}

fn set_black_market_state(state: &mut LuaState) -> LuaResult<u32> {
    let json = String::from_stack(state, 1)?;
    let supplied: BlackMarketState = serde_json::from_str(&json).map_err(|_| {
        runtime_error("A_Admin.SetBlackMarketState requires a Black Market JSON object")
    })?;
    validate_state(&supplied)?;
    let reopen = market_panel_needs_reopen(state, &supplied)?;
    if reopen {
        dispatch_market_interaction(state, "PLAYER_INTERACTION_MANAGER_FRAME_HIDE")?;
    }
    publish_market_snapshot(state, supplied, reopen)?;
    Ok(0)
}

fn publish_market_snapshot(
    state: &mut LuaState,
    mut supplied: BlackMarketState,
    reopen: bool,
) -> LuaResult<()> {
    supplied.interaction_open = true;
    borrow_state_mut(state)?.black_market = supplied;
    dispatch_event_now(state, "BLACK_MARKET_OPEN", &[])?;
    if reopen {
        dispatch_market_interaction(state, "PLAYER_INTERACTION_MANAGER_FRAME_SHOW")?;
    }
    dispatch_event_now(state, "BLACK_MARKET_ITEM_UPDATE", &[])
}

fn market_panel_needs_reopen(state: &LuaState, supplied: &BlackMarketState) -> LuaResult<bool> {
    let sim = borrow_state(state)?;
    let market = &sim.black_market;
    if !market.interaction_open {
        return Ok(false);
    }
    let lost_featured_item = market.hot_item().is_some() && supplied.hot_item().is_none();
    let mode_changed =
        cfg!(feature = "client-wowforever") && market.view_only != supplied.view_only;
    if !lost_featured_item && !mode_changed {
        return Ok(false);
    }
    Ok(sim
        .widgets
        .get_id_by_name("BlackMarketFrame")
        .is_some_and(|id| sim.widgets.is_ancestor_visible(id)))
}

// INFERRED: restart the visible interaction through its registered NPC lifecycle.
// The stock panel clears its featured card and reads view-only mode on show.
fn dispatch_market_interaction(state: &mut LuaState, event: &str) -> LuaResult<()> {
    let interaction = crate::lua_api::globals::enum_data::PLAYER_INTERACTION_TYPE
        .1
        .iter()
        .position(|name| *name == "BlackMarketAuctioneer")
        .expect("Black Market interaction enum is present");
    dispatch_event_now(state, event, &[Val::Num(interaction as f64)])
}

fn validate_state(supplied: &BlackMarketState) -> LuaResult<()> {
    let mut market_ids = HashSet::new();
    for item in &supplied.items {
        if !market_ids.insert(item.market_id) {
            return Err(runtime_error(
                "A_Admin.SetBlackMarketState requires unique listing marketIDs",
            ));
        }
    }
    Ok(())
}

fn close(state: &mut LuaState) -> LuaResult<u32> {
    borrow_state_mut(state)?.black_market.interaction_open = false;
    dispatch_event_now(state, "BLACK_MARKET_CLOSE", &[])?;
    Ok(0)
}

fn request_items(state: &mut LuaState) -> LuaResult<u32> {
    let interaction_open = borrow_state(state)?.black_market.interaction_open;
    if interaction_open {
        dispatch_event_now(state, "BLACK_MARKET_ITEM_UPDATE", &[])?;
    }
    Ok(0)
}

fn item_place_bid(state: &mut LuaState) -> LuaResult<u32> {
    if !accepts_bid_requests(&borrow_state(state)?.black_market) {
        return Ok(0);
    }
    let market_id = u32::from_stack(state, 1)?;
    let bid = u64::try_from(i64::from_stack(state, 2)?)
        .map_err(|_| runtime_error("C_BlackMarket.ItemPlaceBid requires a nonnegative bid"))?;
    let result_code = {
        let mut sim = borrow_state_mut(state)?;
        // INFERRED: reject bids that exceed the current wallet locally.
        // The native insufficient-funds result code is unknown.
        if bid > sim.player.money.max(0) as u64 {
            return Ok(0);
        }
        place_bid(&mut sim.black_market, market_id, bid)
    };
    if let Some(code) = result_code {
        dispatch_event_now(
            state,
            "BLACK_MARKET_BID_RESULT",
            &[Val::Num(market_id as f64), Val::Num(code as f64)],
        )?;
    }
    Ok(0)
}

fn accepts_bid_requests(market: &BlackMarketState) -> bool {
    market.interaction_open && !(cfg!(feature = "client-wowforever") && market.view_only)
}

fn place_bid(market: &mut BlackMarketState, market_id: u32, bid: u64) -> Option<u32> {
    let Some(item) = market
        .items
        .iter_mut()
        .find(|item| item.market_id == market_id)
    else {
        return Some(BID_RESULT_MARKET_NOT_FOUND);
    };
    if item.time_left <= 0 {
        // INFERRED (R88em): expired listings use the existing not-found result code.
        return Some(BID_RESULT_MARKET_NOT_FOUND);
    }
    // INFERRED (R88h230): reject an already-leading bid without assuming a native result code.
    if cfg!(feature = "client-wowforever") && item.you_have_high_bid {
        return None;
    }
    if bid < minimum_accepted_bid(item) {
        return Some(BID_RESULT_BELOW_MINIMUM);
    }
    apply_bid(item, bid);
    Some(BID_RESULT_SUCCESS)
}

fn minimum_accepted_bid(item: &BlackMarketItem) -> u64 {
    item.min_bid
        .max(item.curr_bid.saturating_add(item.min_increment))
}

fn apply_bid(item: &mut BlackMarketItem, bid: u64) {
    item.curr_bid = bid;
    item.you_have_high_bid = true;
    item.num_bids += 1;
}

fn is_view_only(state: &mut LuaState) -> LuaResult<u32> {
    let view_only = {
        let market = &borrow_state(state)?.black_market;
        if !market.interaction_open {
            return Ok(0);
        }
        market.view_only
    };
    state.push(Val::Bool(view_only));
    Ok(1)
}

fn get_num_items(state: &mut LuaState) -> LuaResult<u32> {
    let item_count = {
        let market = &borrow_state(state)?.black_market;
        if !market.interaction_open {
            return Ok(0);
        }
        market.items.len()
    };
    state.push(Val::Num(item_count as f64));
    Ok(1)
}

fn get_hot_item(state: &mut LuaState) -> LuaResult<u32> {
    let item = {
        let sim = borrow_state(state)?;
        let market = &sim.black_market;
        if !market.interaction_open {
            return Ok(0);
        }
        market.hot_item().cloned()
    };
    let Some(item) = item else { return Ok(0) };
    push_item_info(state, &item);
    Ok(17)
}

fn get_item_info_by_id(state: &mut LuaState) -> LuaResult<u32> {
    let market_id = u32::from_stack(state, 1)?;
    let item = {
        let sim = borrow_state(state)?;
        let market = &sim.black_market;
        if !market.interaction_open {
            return Ok(0);
        }
        market
            .items
            .iter()
            .find(|item| item.market_id == market_id)
            .cloned()
    };
    push_optional_item_info(state, item)
}

fn get_item_info_by_index(state: &mut LuaState) -> LuaResult<u32> {
    let index = u32::from_stack(state, 1)?;
    let item = {
        let sim = borrow_state(state)?;
        let market = &sim.black_market;
        if !market.interaction_open {
            return Ok(0);
        }
        index
            .checked_sub(1)
            .and_then(|index| market.items.get(index as usize))
            .cloned()
    };
    push_optional_item_info(state, item)
}

fn push_optional_item_info(state: &mut LuaState, item: Option<BlackMarketItem>) -> LuaResult<u32> {
    let Some(item) = item else { return Ok(0) };
    push_item_info(state, &item);
    Ok(17)
}

fn push_item_info(state: &mut LuaState, item: &BlackMarketItem) {
    push_string(state, &item.name);
    push_string(state, &item.texture);
    state.push(Val::Num(item.quantity as f64));
    push_string(state, &item.item_type);
    state.push(Val::Bool(item.usable));
    state.push(Val::Num(item.level as f64));
    push_string(state, &item.level_type);
    push_string(state, &item.seller_name);
    state.push(Val::Num(item.min_bid as f64));
    state.push(Val::Num(item.min_increment as f64));
    state.push(Val::Num(item.curr_bid as f64));
    state.push(Val::Bool(item.you_have_high_bid));
    state.push(Val::Num(item.num_bids as f64));
    state.push(Val::Num(item.time_left as f64));
    push_string(state, &item.link);
    state.push(Val::Num(item.market_id as f64));
    state.push(Val::Num(item.quality as f64));
}

fn push_string(state: &mut LuaState, text: &str) {
    let value = create_string(state, text);
    state.push(value);
}
