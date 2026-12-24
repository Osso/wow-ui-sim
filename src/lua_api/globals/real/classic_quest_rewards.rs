//! Reward getters of the stock classic quest frames, over the quest reward state
//! that the Retail quest namespaces read.

use crate::c_api::quest_reward_currencies::read_indexed_currency;
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::methods::{borrow_state, create_string};
use crate::lua_api::state::{QuestLogEntry, QuestRewardCurrency};
use crate::lua_bridge::FromStack;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, RustFn, Val};

const LOG_GLOBALS: &[(&str, RustFn)] = &[
    ("GetNumQuestLogRewardCurrencies", count_log_currencies),
    ("GetQuestLogRewardCurrencyInfo", log_currency_info),
];

/// Only the Mists frames call these: the dialog currency rows, and the values
/// that the reward panel reads before it makes any row. The dialog quest and the
/// quest log quest are both the selected quest.
const MISTS_GLOBALS: &[(&str, RustFn)] = &[
    ("GetNumRewardCurrencies", count_dialog_currencies),
    ("GetQuestCurrencyInfo", dialog_currency_info),
    ("GetQuestCurrencyID", dialog_currency_id),
    ("GetMaxRewardCurrencies", max_reward_currencies),
    ("GetRewardArenaPoints", arena_points),
    ("GetQuestLogRewardArenaPoints", arena_points),
    ("GetRewardTalentPoints", talent_points),
    ("GetQuestLogRewardTalents", talent_points),
];

/// The reward rows that `Wrath/QuestInfo.lua:798` scans. INFERRED: the
/// `MAX_REWARD_CURRENCIES` value of the Cataclysm interface.
const MAX_REWARD_CURRENCIES: f64 = 4.0;

pub(crate) fn register_all(lua: &mut rilua::Lua) -> crate::Result<()> {
    let mists: &[(&str, RustFn)] = match ACTIVE {
        ClientProfile::Mists => MISTS_GLOBALS,
        ClientProfile::Era | ClientProfile::Anniversary => &[],
        _ => return Ok(()),
    };
    for (name, func) in LOG_GLOBALS.iter().chain(mists) {
        LuaApiMut::register_function(lua, name, *func)?;
    }
    Ok(())
}

fn selected_quest(state: &LuaState) -> LuaResult<i32> {
    Ok(borrow_state(state)?.selected_quest_log_id.unwrap_or(0) as i32)
}

/// The `questID` argument, or the selected quest.
fn quest_argument(state: &LuaState, position: i32) -> LuaResult<i32> {
    if let Some(quest_id) = Option::<i32>::from_stack(state, position)? {
        return Ok(quest_id);
    }
    selected_quest(state)
}

fn push_count(state: &mut LuaState, quest_id: i32) -> LuaResult<u32> {
    let count = borrow_state(state)?
        .quest_log_entries
        .entries
        .iter()
        .find(|entry| entry.quest_id == quest_id)
        .map_or(0, |entry| entry.currency_rewards.len());
    state.push(Val::Num(count as f64));
    Ok(1)
}

fn count_log_currencies(state: &mut LuaState) -> LuaResult<u32> {
    let quest_id = quest_argument(state, 1)?;
    push_count(state, quest_id)
}

/// The dialog quest is the selected quest, as for `GetQuestItemInfo`.
fn count_dialog_currencies(state: &mut LuaState) -> LuaResult<u32> {
    let quest_id = selected_quest(state)?;
    push_count(state, quest_id)
}

fn push_name_texture_count(state: &mut LuaState, row: &QuestRewardCurrency) {
    let name = create_string(state, &row.name);
    let texture = create_string(state, &row.texture);
    state.push(name);
    state.push(texture);
    state.push(Val::Num(f64::from(row.total_reward_amount)));
}

/// `name, texture, numItems, currencyID, quality` of `(index, questID)`.
fn log_currency_info(state: &mut LuaState) -> LuaResult<u32> {
    let index = i32::from_stack(state, 1)?;
    let quest_id = quest_argument(state, 2)?;
    let Some((row, _, quality)) = read_indexed_currency(state, quest_id, index, false)? else {
        return Ok(0);
    };
    push_name_texture_count(state, &row);
    state.push(Val::Num(f64::from(row.currency_id)));
    state.push(Val::Num(f64::from(quality)));
    Ok(5)
}

/// The row of the `(type, index)` dialog arguments, with its quality.
fn dialog_row(state: &mut LuaState) -> LuaResult<Option<(QuestRewardCurrency, i32)>> {
    let kind = String::from_stack(state, 1)?;
    let index = i32::from_stack(state, 2)?;
    let quest_id = selected_quest(state)?;
    let choice = match kind.as_str() {
        "reward" => false,
        "choice" => true,
        _ => return Ok(None),
    };
    let row = read_indexed_currency(state, quest_id, index, choice)?;
    Ok(row.map(|(row, _, quality)| (row, quality)))
}

/// `name, texture, numItems, quality`.
fn dialog_currency_info(state: &mut LuaState) -> LuaResult<u32> {
    let Some((row, quality)) = dialog_row(state)? else {
        return Ok(0);
    };
    push_name_texture_count(state, &row);
    state.push(Val::Num(f64::from(quality)));
    Ok(4)
}

fn dialog_currency_id(state: &mut LuaState) -> LuaResult<u32> {
    let Some((row, _)) = dialog_row(state)? else {
        return Ok(0);
    };
    state.push(Val::Num(f64::from(row.currency_id)));
    Ok(1)
}

fn max_reward_currencies(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Num(MAX_REWARD_CURRENCIES));
    Ok(1)
}

/// Pushes one reward value of the selected quest, 0 without one.
fn push_selected_value(state: &mut LuaState, value: fn(&QuestLogEntry) -> u32) -> LuaResult<u32> {
    let quest_id = selected_quest(state)?;
    let found = borrow_state(state)?
        .quest_log_entries
        .entries
        .iter()
        .find(|entry| entry.quest_id == quest_id)
        .map_or(0, value);
    state.push(Val::Num(f64::from(found)));
    Ok(1)
}

fn arena_points(state: &mut LuaState) -> LuaResult<u32> {
    push_selected_value(state, |entry| entry.reward_arena_points)
}

fn talent_points(state: &mut LuaState) -> LuaResult<u32> {
    push_selected_value(state, |entry| entry.reward_talents)
}
