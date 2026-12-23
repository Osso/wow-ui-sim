//! Legacy positional currency API; modern currency state is independent.
//!
//! Wrath gives an extra currency type between count and icon. The TokenUI of Era and
//! Anniversary has no such field and reads four limit fields after the icon.

use super::{CurrencyListState, CurrencyToken};
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string};
use crate::lua_bridge::{FromStack, stack_val, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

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
    }
    Ok(())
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
    let Some((name, expanded, token)) = row else {
        state.push(Val::Nil);
        return Ok(1);
    };
    let header = token.is_none();
    let token = token.unwrap_or(CurrencyToken {
        name,
        ..Default::default()
    });
    let unused = borrow_state(state)?.wrath_currency.is_unused(&token.name);
    Ok(push_list_row(
        state,
        &token,
        header.then_some(expanded),
        unused,
    ))
}

/// `header` is the open state of a header row.
fn push_list_row(
    state: &mut LuaState,
    token: &CurrencyToken,
    header: Option<bool>,
    unused: bool,
) -> u32 {
    let name = create_string(state, &token.name);
    let mut row = vec![
        name,
        Val::Bool(header.is_some()),
        Val::Bool(header.unwrap_or(false)),
        Val::Bool(unused),
        Val::Bool(token.watched),
        Val::Num(f64::from(token.count)),
    ];
    row.extend(type_and_icon(state, token));
    if !IS_WRATH {
        // maxQuantity, maxEarnable, quantityEarned, isTradeable: a supplied token has no cap.
        row.extend([
            Val::Num(0.0),
            Val::Num(0.0),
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
    let icon = create_string(state, &token.icon);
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
        match index {
            1..=3 => watched_tokens(&sim.wrath_currency)
                .nth((index - 1) as usize)
                .cloned(),
            _ => None,
        }
    };
    let Some(token) = token else {
        state.push(Val::Nil);
        return Ok(1);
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
