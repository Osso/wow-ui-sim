//! Money, XP, title and completion text of a quest reward, supplied through `A_Admin`.
//! A value belongs to the quest ID, so it also covers an offer that is not in the log.

use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string};
use crate::lua_api::state::{QuestRewardValues, SimState};
use crate::lua_bridge::{FromStack, TableBuilder};
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val, runtime_error};

pub(crate) fn register_all(lua: &mut rilua::Lua) -> LuaResult<()> {
    for (name, handler) in [
        (
            "GetQuestLogRewardMoney",
            log_money as fn(&mut LuaState) -> LuaResult<u32>,
        ),
        ("GetQuestLogRewardXP", log_xp),
        ("GetQuestLogRewardTitle", log_title),
        ("GetRewardMoney", dialog_money),
        ("GetRewardXP", dialog_xp),
        ("GetRewardTitle", dialog_title),
        ("GetRewardText", dialog_text),
    ] {
        LuaApiMut::register_function(lua, name, handler)?;
    }
    Ok(())
}

pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder
        .set_function("SetQuestRewardMoney", supply_money)?
        .set_function("SetQuestRewardXP", supply_xp)?
        .set_function("SetQuestRewardTitle", supply_title)?
        .set_function("SetQuestRewardText", supply_text)
}

fn values_of(sim: &SimState, quest: Option<i32>) -> QuestRewardValues {
    quest
        .and_then(|id| sim.quest_log_entries.reward_values.get(&id).cloned())
        .unwrap_or_default()
}

fn selected_quest(sim: &SimState) -> Option<i32> {
    sim.selected_quest_log_id
        .and_then(|id| i32::try_from(id).ok())
}

/// The quest of the `GetQuestLog*` readers: the optional quest ID, else the selection.
fn log_values(state: &LuaState) -> LuaResult<QuestRewardValues> {
    let supplied = Option::<i32>::from_stack(state, 1)?;
    let sim = borrow_state(state)?;
    Ok(values_of(&sim, supplied.or_else(|| selected_quest(&sim))))
}

/// The quest of the NPC window: its offer, else its open dialog, else the selection.
fn dialog_values(state: &LuaState) -> LuaResult<QuestRewardValues> {
    let sim = borrow_state(state)?;
    let offer = sim.pending_quest_offer.as_ref().map(|offer| offer.quest_id);
    let dialog = sim.quest_log_entries.readiness.dialog.map(|(id, _)| id);
    let quest = offer.or(dialog).or_else(|| selected_quest(&sim));
    Ok(values_of(&sim, quest))
}

fn push_number(state: &mut LuaState, value: u32) -> LuaResult<u32> {
    state.push(Val::Num(f64::from(value)));
    Ok(1)
}

/// Total and base XP.
fn log_xp(state: &mut LuaState) -> LuaResult<u32> {
    let (total, base) = log_values(state)?.xp;
    state.push(Val::Num(f64::from(total)));
    state.push(Val::Num(f64::from(base)));
    Ok(2)
}

fn push_title(state: &mut LuaState, title: Option<String>) -> LuaResult<u32> {
    let value = title.map_or(Val::Nil, |title| create_string(state, &title));
    state.push(value);
    Ok(1)
}

fn log_money(state: &mut LuaState) -> LuaResult<u32> {
    let money = log_values(state)?.money;
    push_number(state, money)
}

fn log_title(state: &mut LuaState) -> LuaResult<u32> {
    let title = log_values(state)?.title;
    push_title(state, title)
}

fn dialog_money(state: &mut LuaState) -> LuaResult<u32> {
    let money = dialog_values(state)?.money;
    push_number(state, money)
}

fn dialog_xp(state: &mut LuaState) -> LuaResult<u32> {
    let (total, _) = dialog_values(state)?.xp;
    push_number(state, total)
}

fn dialog_title(state: &mut LuaState) -> LuaResult<u32> {
    let title = dialog_values(state)?.title;
    push_title(state, title)
}

fn dialog_text(state: &mut LuaState) -> LuaResult<u32> {
    let text = dialog_values(state)?.text;
    let text = create_string(state, &text);
    state.push(text);
    Ok(1)
}

/// Every setter takes the quest ID first.
fn update(state: &mut LuaState, change: impl FnOnce(&mut QuestRewardValues)) -> LuaResult<u32> {
    let quest = i32::from_stack(state, 1)?;
    if quest <= 0 {
        return Err(runtime_error("expected a positive quest ID"));
    }
    let mut sim = borrow_state_mut(state)?;
    let values = &mut sim.quest_log_entries.reward_values;
    change(values.entry(quest).or_default());
    Ok(0)
}

fn supply_money(state: &mut LuaState) -> LuaResult<u32> {
    let money = u32::from_stack(state, 2)?;
    update(state, |values| values.money = money)
}

fn supply_xp(state: &mut LuaState) -> LuaResult<u32> {
    let xp = (u32::from_stack(state, 2)?, u32::from_stack(state, 3)?);
    update(state, |values| values.xp = xp)
}

/// `nil` removes the title.
fn supply_title(state: &mut LuaState) -> LuaResult<u32> {
    let title = Option::<String>::from_stack(state, 2)?;
    update(state, |values| values.title = title)
}

fn supply_text(state: &mut LuaState) -> LuaResult<u32> {
    let text = String::from_stack(state, 2)?;
    update(state, |values| values.text = text)
}
