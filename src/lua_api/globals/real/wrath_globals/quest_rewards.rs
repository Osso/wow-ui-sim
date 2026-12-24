//! Wrath quest reward reads: the selected quest-log row and the open quest dialog.

use super::flag;
use super::quest_log::{push_number, push_text, selected_quest};
use crate::c_api::quest_objectives::required_item;
use crate::lua_api::globals::real::wrath_quest_dialog::current_entry;
use crate::lua_api::methods::borrow_state;
use crate::lua_api::state::{QuestLogEntry, QuestRewardItem};
use crate::lua_bridge::FromStack;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

fn read_selected<T>(
    state: &LuaState,
    read: impl FnOnce(&QuestLogEntry) -> Option<T>,
) -> LuaResult<Option<T>> {
    Ok(selected_quest(&*borrow_state(state)?).and_then(read))
}

fn read_dialog<T>(
    state: &LuaState,
    read: impl FnOnce(&QuestLogEntry) -> Option<T>,
) -> LuaResult<Option<T>> {
    Ok(current_entry(&*borrow_state(state)?).and_then(read))
}

/// `("choice" | "reward", index)` as the Wrath reward buttons pass them.
fn item_at_arguments(state: &LuaState, entry: &QuestLogEntry) -> Option<QuestRewardItem> {
    let kind = String::from_stack(state, 1).ok()?;
    let index = i32::from_stack(state, 2).ok()?;
    let index = usize::try_from(index).ok()?;
    entry.reward_row(&kind, index).cloned()
}

fn push_link(state: &mut LuaState, item: Option<QuestRewardItem>) -> LuaResult<u32> {
    push_item_link(state, item.and_then(|item| item.item_id))
}

fn push_item_link(state: &mut LuaState, item_id: Option<u32>) -> LuaResult<u32> {
    let link = {
        let sim = borrow_state(state)?;
        item_id.and_then(|id| crate::c_api::item_spell::item_link_for_id(&sim, id))
    };
    let Some(link) = link else { return Ok(0) };
    push_text(state, &link);
    Ok(1)
}

pub(super) fn get_quest_log_item_link(state: &mut LuaState) -> LuaResult<u32> {
    let item = read_selected(state, |entry| item_at_arguments(state, entry))?;
    push_link(state, item)
}

pub(super) fn get_quest_item_link(state: &mut LuaState) -> LuaResult<u32> {
    if String::from_stack(state, 1)? == "required" {
        return get_required_item_link(state);
    }
    let item = read_dialog(state, |entry| item_at_arguments(state, entry))?;
    push_link(state, item)
}

fn get_required_item_link(state: &mut LuaState) -> LuaResult<u32> {
    let index = i32::from_stack(state, 2)?;
    let index = usize::try_from(index).unwrap_or(0);
    let item_id = required_item(&*borrow_state(state)?, index).and_then(|item| item.item_id);
    push_item_link(state, item_id)
}

pub(super) fn get_num_quest_log_choices(state: &mut LuaState) -> LuaResult<u32> {
    let count = read_selected(state, |entry| Some(entry.reward_choices.len()))?;
    push_number(state, count.unwrap_or(0) as f64)
}

/// name, texture, count, quality, isUsable.
pub(super) fn get_quest_log_choice_info(state: &mut LuaState) -> LuaResult<u32> {
    let index = i32::from_stack(state, 1)?;
    let index = (index as usize).wrapping_sub(1);
    let item = read_selected(state, |entry| entry.reward_choices.get(index).cloned())?;
    let Some(item) = item else { return Ok(0) };
    push_text(state, &item.name);
    push_text(state, &item.texture);
    state.push(Val::Num(f64::from(item.count)));
    state.push(Val::Num(f64::from(item.quality)));
    state.push(flag(item.is_usable));
    Ok(5)
}

pub(super) fn get_quest_log_reward_money(state: &mut LuaState) -> LuaResult<u32> {
    let money = read_selected(state, |entry| Some(entry.wrath.reward_money))?;
    push_number(state, f64::from(money.unwrap_or(0)))
}

pub(super) fn get_reward_money(state: &mut LuaState) -> LuaResult<u32> {
    let money = read_dialog(state, |entry| Some(entry.wrath.reward_money))?;
    push_number(state, f64::from(money.unwrap_or(0)))
}
