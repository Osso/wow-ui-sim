//! Supplied guild bank item and money transaction history.
use crate::lua_api::globals::admin_interactions::player_interaction_type;
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string, table_get_static};
use crate::lua_bridge::{FromStack, TableBuilder};
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, RustFn, Val, runtime_error};
use std::collections::BTreeMap;

#[derive(Debug, Default, serde::Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct GuildBankLogs {
    items: BTreeMap<u32, Vec<ItemTransaction>>,
    money: Vec<MoneyTransaction>,
}

#[derive(Clone, Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct ItemTransaction {
    action: String,
    name: Option<String>,
    item_link: String,
    count: u32,
    source_tab: Option<u32>,
    destination_tab: Option<u32>,
    elapsed: [u32; 4],
}

#[derive(Clone, Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct MoneyTransaction {
    action: String,
    name: Option<String>,
    amount: u64,
    elapsed: [u32; 4],
}

const QUERIES: &[(&str, RustFn)] = &[
    ("GetNumGuildBankTransactions", item_count),
    ("GetGuildBankTransaction", item_transaction),
    ("GetNumGuildBankMoneyTransactions", money_count),
    ("GetGuildBankMoneyTransaction", money_transaction),
    ("QueryGuildBankLog", query_log),
    ("QueryGuildBankText", query_text),
];

pub(crate) fn register_all(lua: &mut rilua::Lua) -> LuaResult<()> {
    for &(name, handler) in QUERIES {
        LuaApiMut::register_function(lua, name, handler)?;
    }
    Ok(())
}

pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder.set_function("SetGuildBankLogs", supply)
}

fn supply(state: &mut LuaState) -> LuaResult<u32> {
    let json = String::from_stack(state, 1)?;
    let logs: GuildBankLogs = serde_json::from_str(&json)
        .map_err(|error| runtime_error(format!("invalid guild bank history: {error}")))?;
    borrow_state_mut(state)?.guild_bank_logs = logs;
    Ok(0)
}

fn item_count(state: &mut LuaState) -> LuaResult<u32> {
    let tab = u32::from_stack(state, 1)?;
    let count = borrow_state(state)?
        .guild_bank_logs
        .items
        .get(&tab)
        .map_or(0, Vec::len);
    state.push(Val::Num(count as f64));
    Ok(1)
}

fn money_count(state: &mut LuaState) -> LuaResult<u32> {
    let count = borrow_state(state)?.guild_bank_logs.money.len();
    state.push(Val::Num(count as f64));
    Ok(1)
}

fn read_index(state: &LuaState, arg: i32) -> LuaResult<Option<usize>> {
    let index = u32::from_stack(state, arg)?;
    Ok(index.checked_sub(1).map(|index| index as usize))
}

fn item_transaction(state: &mut LuaState) -> LuaResult<u32> {
    let tab = u32::from_stack(state, 1)?;
    let Some(index) = read_index(state, 2)? else {
        return Ok(0);
    };
    let row = borrow_state(state)?
        .guild_bank_logs
        .items
        .get(&tab)
        .and_then(|rows| rows.get(index))
        .cloned();
    let Some(row) = row else { return Ok(0) };
    push_text(state, Some(&row.action));
    push_text(state, row.name.as_deref());
    push_text(state, Some(&row.item_link));
    state.push(Val::Num(f64::from(row.count)));
    for tab in [row.source_tab, row.destination_tab] {
        state.push(tab.map_or(Val::Nil, |value| Val::Num(f64::from(value))));
    }
    push_elapsed(state, row.elapsed);
    Ok(10)
}

fn money_transaction(state: &mut LuaState) -> LuaResult<u32> {
    let Some(index) = read_index(state, 1)? else {
        return Ok(0);
    };
    let row = borrow_state(state)?
        .guild_bank_logs
        .money
        .get(index)
        .cloned();
    let Some(row) = row else { return Ok(0) };
    push_text(state, Some(&row.action));
    push_text(state, row.name.as_deref());
    state.push(Val::Num(row.amount as f64));
    push_elapsed(state, row.elapsed);
    Ok(7)
}

fn push_text(state: &mut LuaState, value: Option<&str>) {
    let value = value.map_or(Val::Nil, |text| create_string(state, text));
    state.push(value);
}

fn push_elapsed(state: &mut LuaState, elapsed: [u32; 4]) {
    for value in elapsed {
        state.push(Val::Num(f64::from(value)));
    }
}

fn viewable_tab(state: &LuaState, tab: u32) -> LuaResult<bool> {
    let sim = borrow_state(state)?;
    let row = tab
        .checked_sub(1)
        .and_then(|index| sim.guild_bank_tabs.get(index as usize));
    Ok(guild_bank_open(&sim) && row.is_some_and(|row| row.is_viewable))
}

fn guild_bank_open(sim: &crate::lua_api::SimState) -> bool {
    let banker = player_interaction_type("GuildBanker");
    sim.active_player_interactions.contains(&banker)
}

fn query_log(state: &mut LuaState) -> LuaResult<u32> {
    let tab = u32::from_stack(state, 1)?;
    let max_tabs = table_get_static(state, Val::Table(state.global), "MAX_GUILDBANK_TABS");
    let money_tab = matches!(max_tabs, Val::Num(max) if f64::from(tab) == max + 1.0);
    let open = guild_bank_open(&*borrow_state(state)?);
    if (money_tab && open) || viewable_tab(state, tab)? {
        dispatch_event_now(state, "GUILDBANKLOG_UPDATE", &[])?;
    }
    Ok(0)
}

fn query_text(state: &mut LuaState) -> LuaResult<u32> {
    let tab = u32::from_stack(state, 1)?;
    if viewable_tab(state, tab)? {
        dispatch_event_now(state, "GUILDBANK_UPDATE_TEXT", &[Val::Num(f64::from(tab))])?;
    }
    Ok(0)
}
