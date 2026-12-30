//! Legacy positional currency API; modern currency state is independent.
//!
//! Wrath gives an extra currency type between count and icon. The TokenUI of Era and
//! Anniversary has no such field and reads four limit fields after the icon.
//!
//! INFERRED from Mists 5.5.4 (clean room request 104): a header has 5 results, an index
//! outside the list has no values, and an empty backpack slot has one nil per field.

use super::{CurrencyListState, CurrencyToken};
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string};
use crate::lua_bridge::{FromStack, stack_val, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

/// `extraCurrencyType` of the 3.3.5 list, and the most points a character can own.
/// INFERRED: 75000 and 10000 are the limits that players of 3.3.5 report.
const ARENA_POINTS: (i32, u32) = (1, 10_000);
const HONOR_POINTS: (i32, u32) = (2, 75_000);

const IS_WRATH: bool = matches!(ACTIVE, ClientProfile::Wrath);

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    if !matches!(
        ACTIVE,
        ClientProfile::Wrath | ClientProfile::Era | ClientProfile::Anniversary
    ) {
        return Ok(());
    }
    let methods: &[(&str, rilua::RustFn)] = &[
        ("GetCurrencyListSize", list_size),
        ("GetCurrencyListInfo", list_info),
        ("ExpandCurrencyList", expand),
        ("SetCurrencyBackpack", watch),
        ("SetCurrencyUnused", set_unused),
        ("GetBackpackCurrencyInfo", backpack_info),
    ];
    for &(name, function) in methods {
        table_set_rust_fn_static(state, state.global, name, function)?;
    }
    // Era and Anniversary define it in Blizzard_TokenUI.lua.
    if IS_WRATH {
        table_set_rust_fn_static(state, state.global, "GetNumWatchedTokens", watched_count)?;
        table_set_rust_fn_static(state, state.global, "GetHonorCurrency", honor_points)?;
        table_set_rust_fn_static(state, state.global, "GetArenaCurrency", arena_points)?;
    }
    Ok(())
}

fn honor_points(state: &mut LuaState) -> LuaResult<u32> {
    push_points(state, HONOR_POINTS)
}

fn arena_points(state: &mut LuaState) -> LuaResult<u32> {
    push_points(state, ARENA_POINTS)
}

/// `amount, maximum`: the stock `StaticPopup.lua` reads both for a refund.
fn push_points(state: &mut LuaState, (kind, maximum): (i32, u32)) -> LuaResult<u32> {
    let amount = borrow_state(state)?
        .wrath_currency
        .categories
        .iter()
        .flat_map(|category| &category.currencies)
        .find(|token| token.extra_currency_type == kind)
        .map_or(0, |token| token.count);
    state.push(Val::Num(f64::from(amount)));
    state.push(Val::Num(f64::from(maximum)));
    Ok(2)
}

fn list_size(state: &mut LuaState) -> LuaResult<u32> {
    let size = borrow_state(state)?.wrath_currency.displayed_rows().count();
    state.push(Val::Num(size as f64));
    Ok(1)
}

fn list_info(state: &mut LuaState) -> LuaResult<u32> {
    let index = i32::from_stack(state, 1)?;
    let row = {
        let sim = borrow_state(state)?;
        sim.wrath_currency
            .displayed_row(index)
            .map(|(category, token)| {
                let category = &sim.wrath_currency.categories[category];
                (
                    category.name.clone(),
                    category.expanded,
                    token.map(|i| category.currencies[i].clone()),
                )
            })
    };
    let Some((header, expanded, token)) = row else {
        return Ok(0);
    };
    let Some(token) = token else {
        return Ok(push_header_row(state, &header, expanded));
    };
    let unused = borrow_state(state)?.wrath_currency.is_unused(&token.name);
    Ok(push_token_row(state, &token, unused))
}

/// `name, isHeader, isExpanded, isUnused, isWatched`.
fn push_header_row(state: &mut LuaState, name: &str, expanded: bool) -> u32 {
    let name = create_string(state, name);
    let row = [
        name,
        Val::Bool(true),
        Val::Bool(expanded),
        Val::Bool(false),
        Val::Bool(false),
    ];
    push_all(state, &row)
}

fn push_token_row(state: &mut LuaState, token: &CurrencyToken, unused: bool) -> u32 {
    let name = create_string(state, &token.name);
    let mut row = vec![
        name,
        Val::Bool(false),
        Val::Bool(false),
        Val::Bool(unused),
        Val::Bool(token.watched),
        Val::Num(f64::from(token.count)),
    ];
    row.extend(type_and_icon(state, token));
    if !IS_WRATH {
        // Maximum, hasWeeklyMaximum, earnedThisWeek, isTradeable: a supplied token has no cap.
        row.extend([
            Val::Num(0.0),
            Val::Bool(false),
            Val::Num(0.0),
            Val::Bool(false),
        ]);
    }
    row.push(item_id(token));
    push_all(state, &row)
}

/// The extra currency type (only on Wrath) and the icon.
fn type_and_icon(state: &mut LuaState, token: &CurrencyToken) -> impl Iterator<Item = Val> {
    let extra_type = IS_WRATH.then(|| Val::Num(f64::from(token.extra_currency_type)));
    let icon = if token.icon.is_empty() {
        Val::Nil
    } else {
        create_string(state, &token.icon)
    };
    extra_type.into_iter().chain([icon])
}

fn item_id(token: &CurrencyToken) -> Val {
    token.item_id.map_or(Val::Nil, |id| Val::Num(f64::from(id)))
}

fn push_all(state: &mut LuaState, values: &[Val]) -> u32 {
    for &value in values {
        state.push(value);
    }
    values.len() as u32
}

fn expand(state: &mut LuaState) -> LuaResult<u32> {
    let index = i32::from_stack(state, 1)?;
    let expanded = numeric_flag(state);
    let mut sim = borrow_state_mut(state)?;
    if let Some((category, None)) = sim.wrath_currency.displayed_row(index) {
        sim.wrath_currency.categories[category].expanded = expanded;
    }
    Ok(0)
}

fn watch(state: &mut LuaState) -> LuaResult<u32> {
    let index = i32::from_stack(state, 1)?;
    let watched = numeric_flag(state);
    let mut sim = borrow_state_mut(state)?;
    if let Some((category, Some(token))) = sim.wrath_currency.displayed_row(index) {
        sim.wrath_currency.categories[category].currencies[token].watched = watched;
    }
    Ok(0)
}

fn set_unused(state: &mut LuaState) -> LuaResult<u32> {
    let index = i32::from_stack(state, 1)?;
    let unused = numeric_flag(state);
    borrow_state_mut(state)?
        .wrath_currency
        .set_unused(index, unused);
    Ok(0)
}

fn numeric_flag(state: &LuaState) -> bool {
    matches!(stack_val(state, 2), Val::Num(value) if value != 0.0)
}

fn backpack_info(state: &mut LuaState) -> LuaResult<u32> {
    let index = i32::from_stack(state, 1)?;
    let token = {
        let sim = borrow_state(state)?;
        usize::try_from(i64::from(index) - 1)
            .ok()
            .and_then(|offset| watched_tokens(&sim.wrath_currency).nth(offset))
            .cloned()
    };
    let Some(token) = token else {
        let fields = if IS_WRATH { 5 } else { 4 };
        return Ok(push_all(state, &vec![Val::Nil; fields]));
    };
    let name = create_string(state, &token.name);
    let mut row = vec![name, Val::Num(f64::from(token.count))];
    row.extend(type_and_icon(state, &token));
    row.push(item_id(&token));
    Ok(push_all(state, &row))
}

fn watched_tokens(list: &CurrencyListState) -> impl Iterator<Item = &CurrencyToken> {
    list.categories
        .iter()
        .flat_map(|category| &category.currencies)
        .filter(|token| token.watched)
}

fn watched_count(state: &mut LuaState) -> LuaResult<u32> {
    let count = watched_tokens(&borrow_state(state)?.wrath_currency).count();
    state.push(Val::Num(count as f64));
    Ok(1)
}
