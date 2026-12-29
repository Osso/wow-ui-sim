//! `C_WowTokenPublic` — commerce + market-price probe surface backed by
//! `SimState.wow_token`. Replaces the runtime Lua stub that returned
//! hardcoded zeros.
//!
//! Methods:
//! - `GetCommerceSystemStatus()` → `(commerceEnabled, pollSeconds, balanceEnabled)`
//! - `UpdateTokenCount()` → no-op refresh hook
//! - `GetCurrentMarketPrice()` → `(price, price)` (retail returns the
//!   guaranteed price twice — once as "current", once as the
//!   internally-cached value)
//! - `GetGuaranteedPrice()` → `price`
//! - `BuyToken()` → fires `TOKEN_BUY_RESULT(Success)` and increments
//!   the player's owned-token count
//! - `UpdateListedAuctionableTokens()` → no-op (live client refreshes
//!   the listing list; sim returns whatever was seeded)
//! - `UpdateMarketPrice()` → fires `TOKEN_MARKET_PRICE_UPDATED(Success)`
//! - `IsAuctionableWowToken(itemID)` → `true` for the canonical token
//!   item id (122270), `false` otherwise and for nil
//! - `IsConsumableWowToken(item)` → `true` for item 122284 only

use crate::c_api::ensure_namespace;
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::globals::real::stdlib_arguments::coerce_number;
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_bridge::{FromStack, stack_val, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

/// Canonical WoW Token item id. `IsAuctionableWowToken` returns true
/// only for this id; everything else is treated as a non-token.
const WOW_TOKEN_ITEM_ID: i32 = 122270;

/// The token in the bag of its buyer. VERIFIED on Mists, Retail and Forever (answer 345,
/// part 7b); INFERRED on the other clients.
const CONSUMABLE_TOKEN_ITEM_ID: f64 = 122_284.0;

/// `LE_TOKEN_RESULT_SUCCESS`. INFERRED for the two events of this file: the stock
/// handlers compare `TOKEN_BUY_RESULT` with this constant and take any other value as an error.
pub(crate) const TOKEN_RESULT_SUCCESS: f64 = 1.0;

type WowTokenPublicMethod = fn(&mut LuaState) -> LuaResult<u32>;

const WOW_TOKEN_PUBLIC_METHODS: &[(&str, WowTokenPublicMethod)] = &[
    (
        "GetCommerceSystemStatus",
        c_wow_token_public_get_commerce_system_status,
    ),
    ("UpdateTokenCount", c_wow_token_public_update_token_count),
    (
        "GetCurrentMarketPrice",
        c_wow_token_public_get_current_market_price,
    ),
    (
        "GetGuaranteedPrice",
        c_wow_token_public_get_guaranteed_price,
    ),
    ("BuyToken", c_wow_token_public_buy_token),
    (
        "UpdateListedAuctionableTokens",
        c_wow_token_public_update_listed_auctionable_tokens,
    ),
    (
        "GetNumListedAuctionableTokens",
        c_wow_token_public_get_num_listed_auctionable_tokens,
    ),
    (
        "GetListedAuctionableTokenInfo",
        c_wow_token_public_get_listed_auctionable_token_info,
    ),
    ("UpdateMarketPrice", c_wow_token_public_update_market_price),
    (
        "IsAuctionableWowToken",
        c_wow_token_public_is_auctionable_wow_token,
    ),
];

/// A number or a numeric string; all else, a link or a name too, is no token.
fn is_consumable_token(state: &mut LuaState) -> LuaResult<u32> {
    let item = coerce_number(state, stack_val(state, 1));
    state.push(Val::Bool(item == Some(CONSUMABLE_TOKEN_ITEM_ID)));
    Ok(1)
}

pub fn register_c_wow_token_public(state: &mut LuaState) -> LuaResult<()> {
    let table_ref = ensure_namespace(state, "C_WowTokenPublic")?;
    for &(name, func) in WOW_TOKEN_PUBLIC_METHODS {
        table_set_rust_fn_static(state, table_ref, name, func)?;
    }
    // wowless lists no such name for Wrath.
    if ACTIVE != ClientProfile::Wrath {
        table_set_rust_fn_static(
            state,
            table_ref,
            "IsConsumableWowToken",
            is_consumable_token,
        )?;
    }
    Ok(())
}

fn c_wow_token_public_get_commerce_system_status(state: &mut LuaState) -> LuaResult<u32> {
    let token = borrow_state(state)?.wow_token.clone();
    state.push(Val::Bool(token.commerce_enabled));
    state.push(Val::Num(token.poll_seconds as f64));
    state.push(Val::Bool(token.balance_enabled));
    Ok(3)
}

fn c_wow_token_public_update_token_count(_state: &mut LuaState) -> LuaResult<u32> {
    Ok(0)
}

fn c_wow_token_public_get_current_market_price(state: &mut LuaState) -> LuaResult<u32> {
    let price = borrow_state(state)?.wow_token.current_market_price as f64;
    state.push(Val::Num(price));
    state.push(Val::Num(price));
    Ok(2)
}

fn c_wow_token_public_get_guaranteed_price(state: &mut LuaState) -> LuaResult<u32> {
    let price = borrow_state(state)?.wow_token.guaranteed_price as f64;
    state.push(Val::Num(price));
    Ok(1)
}

fn c_wow_token_public_buy_token(state: &mut LuaState) -> LuaResult<u32> {
    {
        let mut sim = borrow_state_mut(state)?;
        sim.wow_token.owned_token_count += 1;
    }
    dispatch_event_now(state, "TOKEN_BUY_RESULT", &[Val::Num(TOKEN_RESULT_SUCCESS)])?;
    Ok(0)
}

fn c_wow_token_public_update_listed_auctionable_tokens(_state: &mut LuaState) -> LuaResult<u32> {
    Ok(0)
}

fn c_wow_token_public_get_num_listed_auctionable_tokens(state: &mut LuaState) -> LuaResult<u32> {
    let count = borrow_state(state)?.wow_token.listed_auctionable.len() as f64;
    state.push(Val::Num(count));
    Ok(1)
}

fn c_wow_token_public_get_listed_auctionable_token_info(state: &mut LuaState) -> LuaResult<u32> {
    let index = i32::from_stack(state, 1)?;
    if index < 1 {
        return Ok(0);
    }
    let token = borrow_state(state)?
        .wow_token
        .listed_auctionable
        .get((index - 1) as usize)
        .cloned();
    let Some(token) = token else { return Ok(0) };
    state.push(Val::Num(token.auction_id as f64));
    state.push(Val::Num(token.price as f64));
    Ok(2)
}

fn c_wow_token_public_update_market_price(state: &mut LuaState) -> LuaResult<u32> {
    dispatch_event_now(
        state,
        "TOKEN_MARKET_PRICE_UPDATED",
        &[Val::Num(TOKEN_RESULT_SUCCESS)],
    )?;
    Ok(0)
}

fn c_wow_token_public_is_auctionable_wow_token(state: &mut LuaState) -> LuaResult<u32> {
    // The Classic sell slot passes the nil item of an empty slot
    // (`Blizzard_AuctionUI/Classic/Blizzard_AuctionUI.lua:1887-1888`).
    let item_id = Option::<i32>::from_stack(state, 1)?;
    state.push(Val::Bool(item_id == Some(WOW_TOKEN_ITEM_ID)));
    Ok(1)
}
