//! Retail token confirmations. The host supplies account observations and quotes.

use super::{TokenAuctionDecision, TokenAuctionSide};
use crate::c_api::{global_val, register_namespace_function_from_r88y};
use crate::lua_api::globals::security::{secure_env_table, set_secure_env_key_state};
use crate::lua_api::methods::{borrow_state, borrow_state_mut, table_get};
use crate::lua_bridge::FromStack;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

// Retail 70688 publication CSV, rows 4740–4754. The 70783 generated docs
// omit this namespace; Blizzard_WowTokenUI.lua supplies the call shapes.
const MEMBERS: &[(&str, rilua::RustFn)] = &[
    ("CancelRedeem", cancel_redemption),
    ("ConfirmBuyToken", confirm_buy),
    ("ConfirmSellToken", confirm_sell),
    ("GetGameTimeRedemptionInfo", game_time_redemption_info),
    ("GetPriceLockDuration", price_lock_duration),
    ("GetTokenCount", owned_token_count),
    ("GetValidRedemptionTypes", super::valid_redemption_types),
    ("IsRedemptionStillValid", redemption_is_valid),
    ("RedeemToken", request_redemption),
    ("RedeemTokenConfirm", submit_redemption),
    ("WillKickFromWorld", redemption_logs_out),
];

pub(super) fn models_member(name: &str) -> bool {
    MEMBERS.iter().any(|&(member, _)| member == name)
}

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    publish_legacy_constants(state)?;
    for &(name, function) in MEMBERS {
        register_namespace_function_from_r88y(state, "C_WowTokenSecure", name, function)?;
    }
    Ok(())
}

fn publish_legacy_constants(state: &mut LuaState) -> LuaResult<()> {
    // The pinned secure token dialogs use these aliases. Copy the existing
    // values before EnvironmentCleanup removes the public redemption aliases.
    for name in [
        "LE_TOKEN_REDEEM_TYPE_GAME_TIME",
        "LE_TOKEN_REDEEM_TYPE_BALANCE",
        "LE_TOKEN_RESULT_SUCCESS",
        "LE_TOKEN_RESULT_ERROR_OTHER",
    ] {
        let value = global_val(state, name);
        set_secure_env_key_state(state, name, value)?;
    }
    Ok(())
}

fn cancel_redemption(state: &mut LuaState) -> LuaResult<u32> {
    borrow_state_mut(state)?.wow_token.secure.pending_redemption = None;
    Ok(0)
}

fn confirm_buy(state: &mut LuaState) -> LuaResult<u32> {
    record_auction_decision(state, TokenAuctionSide::Buy)
}

fn confirm_sell(state: &mut LuaState) -> LuaResult<u32> {
    record_auction_decision(state, TokenAuctionSide::Sell)
}

// Record the answer to the quote; the account outcome is a separate server observation.
fn record_auction_decision(state: &mut LuaState, side: TokenAuctionSide) -> LuaResult<u32> {
    let accepted = bool::from_stack(state, 1)?;
    let mut sim = borrow_state_mut(state)?;
    let token = &mut sim.wow_token.secure;
    if let Some(quote) = token.auction_quote.filter(|quote| quote.side == side) {
        token.auction_quote = None;
        token.auction_decision = Some(TokenAuctionDecision { quote, accepted });
    }
    Ok(0)
}

fn game_time_redemption_info(state: &mut LuaState) -> LuaResult<u32> {
    let (subscribed, minutes) = {
        let sim = borrow_state(state)?;
        let token = &sim.wow_token.secure;
        (token.subscribed, token.game_time_minutes)
    };
    state.push(Val::Bool(subscribed));
    state.push(Val::Num(f64::from(minutes)));
    Ok(2)
}

fn price_lock_duration(state: &mut LuaState) -> LuaResult<u32> {
    let seconds = borrow_state(state)?
        .wow_token
        .secure
        .auction_quote
        .map_or(0, |quote| quote.seconds_remaining);
    state.push(Val::Num(f64::from(seconds)));
    Ok(1)
}

fn owned_token_count(state: &mut LuaState) -> LuaResult<u32> {
    let count = borrow_state(state)?.wow_token.owned_token_count;
    state.push(Val::Num(f64::from(count)));
    Ok(1)
}

fn redemption_is_valid(state: &mut LuaState) -> LuaResult<u32> {
    let available = {
        let sim = borrow_state(state)?;
        sim.wow_token.owned_token_count > 0 && sim.wow_token.secure.pending_redemption.is_some()
    };
    state.push(Val::Bool(available));
    Ok(1)
}

fn request_redemption(state: &mut LuaState) -> LuaResult<u32> {
    let kind = i32::from_stack(state, 1)?;
    if !is_supported_redemption(state, kind)? {
        return Ok(0);
    }
    let mut sim = borrow_state_mut(state)?;
    if sim.wow_token.owned_token_count > 0 {
        sim.wow_token.secure.pending_redemption = Some(kind);
    }
    Ok(0)
}

fn is_supported_redemption(state: &mut LuaState, kind: i32) -> LuaResult<bool> {
    let secure = Val::Table(secure_env_table(state)?);
    let supported = [
        "LE_TOKEN_REDEEM_TYPE_GAME_TIME",
        "LE_TOKEN_REDEEM_TYPE_BALANCE",
    ]
    .iter()
    .map(|name| table_get(state, secure, name))
    .any(|value| matches!(value, Val::Num(id) if id == f64::from(kind)));
    Ok(supported)
}

fn submit_redemption(state: &mut LuaState) -> LuaResult<u32> {
    let kind = i32::from_stack(state, 1)?;
    let mut sim = borrow_state_mut(state)?;
    let token = &mut sim.wow_token;
    if token.owned_token_count > 0 && token.secure.pending_redemption == Some(kind) {
        token.secure.pending_redemption = None;
        token.secure.submitted_redemption = Some(kind);
    }
    Ok(0)
}

fn redemption_logs_out(state: &mut LuaState) -> LuaResult<u32> {
    let logs_out = borrow_state(state)?.wow_token.secure.redemption_logs_out;
    state.push(Val::Bool(logs_out));
    Ok(1)
}
