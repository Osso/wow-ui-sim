//! Local account-currency transfer; native transport timing is unknown (R88h145).

use crate::lua_api::SimState;
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::globals::unit_misc::existing_guid_for_unit;
use crate::lua_api::methods::borrow_state_mut;
use crate::lua_bridge::FromStack;
use rilua::{LuaResult, Val, vm::state::LuaState};

use super::{currency_transfer_cost, currency_transfer_rejection};

// Enum.AccountCurrencyTransferResult, in enum_data/addon_system.rs.
const INVALID_CHARACTER: i32 = 1;
const INSUFFICIENT_CURRENCY: i32 = 3;
const MAX_QUANTITY: i32 = 4;
const INVALID_CURRENCY: i32 = 5;
const SERVER_ERROR: i32 = 7;

struct Transfer {
    currency: i32,
    source: String,
    credit: i32,
}

pub(super) fn request_transfer(state: &mut LuaState) -> LuaResult<u32> {
    let request = Transfer {
        source: String::from_stack(state, 1)?,
        currency: i32::from_stack(state, 2)?,
        credit: i32::from_stack(state, 3)?,
    };
    let result = apply_transfer(&mut *borrow_state_mut(state)?, &request)?;
    match result {
        Ok(balance) => publish_success(state, &request, balance)?,
        Err(reason) => dispatch_event_now(
            state,
            "CURRENCY_TRANSFER_FAILED",
            &[Val::Num(reason.into())],
        )?,
    }
    Ok(0)
}

fn apply_transfer(sim: &mut SimState, request: &Transfer) -> LuaResult<Result<i32, i32>> {
    if let Some(rejection) = currency_transfer_rejection(sim, request.currency)? {
        return Ok(Err(rejection.unwrap_or(SERVER_ERROR)));
    }
    let (source_index, cost, balance) = match plan_transfer(sim, request) {
        Ok(plan) => plan,
        Err(reason) => return Ok(Err(reason)),
    };
    let sources = sim
        .currency_list
        .account_currency_sources
        .get_mut(&request.currency)
        .unwrap();
    sources[source_index].quantity -= cost;
    let currency = sim.currency_info.get_mut(&request.currency).unwrap();
    currency.quantity = balance;
    currency.discovered = true;
    sim.currency_transfer_in_progress = true;
    Ok(Ok(balance))
}

fn plan_transfer(sim: &SimState, request: &Transfer) -> Result<(usize, u64, i32), i32> {
    let source_index = find_source(sim, request)?;
    let source = &sim.currency_list.account_currency_sources[&request.currency][source_index];
    let credit = u32::try_from(request.credit)
        .ok()
        .filter(|&credit| credit > 0)
        .ok_or(INSUFFICIENT_CURRENCY)?;
    let cost = u64::from(currency_transfer_cost(request.currency, credit).ok_or(INVALID_CURRENCY)?);
    if source.quantity < cost {
        return Err(INSUFFICIENT_CURRENCY);
    }
    let currency = sim
        .currency_info
        .get(&request.currency)
        .ok_or(INVALID_CURRENCY)?;
    let balance = currency
        .quantity
        .checked_add(request.credit)
        .ok_or(MAX_QUANTITY)?;
    if currency.max_quantity > 0
        && !currency.use_total_earned_for_max_qty
        && balance > currency.max_quantity
    {
        return Err(MAX_QUANTITY);
    }
    Ok((source_index, cost, balance))
}

fn find_source(sim: &SimState, request: &Transfer) -> Result<usize, i32> {
    if existing_guid_for_unit(sim, "player").as_deref() == Some(&request.source) {
        return Err(INVALID_CHARACTER);
    }
    sim.currency_list
        .account_currency_sources
        .get(&request.currency)
        .and_then(|sources| {
            sources
                .iter()
                .position(|source| source.character_guid == request.source)
        })
        .ok_or(INVALID_CHARACTER)
}

fn publish_success(state: &mut LuaState, request: &Transfer, balance: i32) -> LuaResult<()> {
    let initiated = dispatch_event_now(state, "CURRENCY_TRANSFER_INITIATED", &[]);
    borrow_state_mut(state)?.currency_transfer_in_progress = false;
    initiated?;
    dispatch_event_now(
        state,
        "CURRENCY_DISPLAY_UPDATE",
        &[
            Val::Num(request.currency.into()),
            Val::Num(balance.into()),
            Val::Num(request.credit.into()),
        ],
    )?;
    dispatch_event_now(state, "CURRENCY_TRANSFER_SUCCESS", &[])
}
