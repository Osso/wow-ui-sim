//! Modeled non-C quest dialog/popup globals; reward claim intentionally absent.
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string};
use crate::lua_bridge::{FromStack, stack_val};
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};
use sim_base::lua_api::globals::real::usage_errors::plain_usage_error;

pub(crate) use crate::c_api::quest_readiness::{complete_quest, is_quest_completable};

pub fn register_progress_requirement_globals(lua: &mut rilua::Lua) -> crate::Result<()> {
    let functions: &[(&str, fn(&mut LuaState) -> LuaResult<u32>)] = &[
        ("GetQuestMoneyToGet", read_progress_money),
        ("GetNumQuestItems", count_progress_items),
        ("GetNumQuestCurrencies", count_progress_currencies),
        ("GetProgressText", read_progress_text),
        ("GetQuestPortraitTurnIn", read_progress_portrait),
        ("IsQuestItemHidden", read_quest_item_hidden),
    ];
    for (name, function) in functions {
        LuaApiMut::register_function(lua, *name, *function)?;
    }
    Ok(())
}

/// Read by the progress panel and by the complete button of the reward panel.
pub(crate) fn read_progress_money(state: &mut LuaState) -> LuaResult<u32> {
    let money = {
        let sim = borrow_state(state)?;
        crate::c_api::quest_objectives::requirements_for_active_dialog(&sim)
            .map(|requirements| requirements.money)
            .unwrap_or(0)
    };
    state.push(Val::Num(f64::from(money)));
    Ok(1)
}

pub(crate) fn count_progress_items(state: &mut LuaState) -> LuaResult<u32> {
    let count = {
        let sim = borrow_state(state)?;
        crate::c_api::quest_objectives::progress_requirements_for_active_dialog(&sim)
            .map(|requirements| requirements.items.len())
            .unwrap_or(0)
    };
    state.push(Val::Num(count as f64));
    Ok(1)
}

pub(crate) fn count_progress_currencies(state: &mut LuaState) -> LuaResult<u32> {
    let count = {
        let sim = borrow_state(state)?;
        crate::c_api::quest_objectives::progress_requirements_for_active_dialog(&sim)
            .map(|requirements| requirements.currencies.len())
            .unwrap_or(0)
    };
    state.push(Val::Num(count as f64));
    Ok(1)
}

pub(crate) fn read_progress_text(state: &mut LuaState) -> LuaResult<u32> {
    let text = {
        let sim = borrow_state(state)?;
        crate::c_api::quest_objectives::progress_requirements_for_active_dialog(&sim)
            .map(|requirements| requirements.text.clone())
            .unwrap_or_default()
    };
    let text = create_string(state, &text);
    state.push(text);
    Ok(1)
}

pub(crate) fn read_quest_item_hidden(state: &mut LuaState) -> LuaResult<u32> {
    let index = Option::<f64>::from_stack(state, 1)?.unwrap_or(0.0) as usize;
    if index == 0 {
        return Ok(0);
    }
    let hidden = {
        let sim = borrow_state(state)?;
        crate::c_api::quest_objectives::progress_requirements_for_active_dialog(&sim)
            .and_then(|requirements| requirements.items.get(index - 1))
            .map(|item| item.hidden)
    };
    let Some(hidden) = hidden else {
        return Ok(0);
    };
    state.push(Val::Num(if hidden { 1.0 } else { 0.0 }));
    Ok(1)
}

pub(crate) fn read_progress_portrait(state: &mut LuaState) -> LuaResult<u32> {
    let portrait = {
        let sim = borrow_state(state)?;
        crate::c_api::quest_objectives::requirements_for_active_dialog(&sim)
            .map(|value| {
                (
                    value.portrait_display_id,
                    value.portrait_name.clone(),
                    value.portrait_text.clone(),
                )
            })
            .unwrap_or_default()
    };
    let text = create_string(state, &portrait.2);
    let name = create_string(state, &portrait.1);
    state.push(Val::Num(f64::from(portrait.0)));
    state.push(text);
    state.push(name);
    Ok(3)
}

pub(crate) fn add_auto_quest_popup(state: &mut LuaState) -> LuaResult<u32> {
    const USAGE: &str = "Usage: AddAutoQuestPopUp(questID, type)";
    let Val::Num(id) = stack_val(state, 1) else {
        return Err(plain_usage_error(state, USAGE));
    };
    let kind = match stack_val(state, 2) {
        Val::Str(_) => String::from_stack(state, 2)?,
        Val::Num(n) => n.to_string(),
        _ => return Err(plain_usage_error(state, USAGE)),
    };
    if !matches!(kind.as_str(), "OFFER" | "COMPLETE") {
        return Err(rilua::runtime_error(format!(
            "AddAutoQuestPopUp: Unknown pop-up type {kind}"
        )));
    }
    let added = insert_popup(state, id as i32, kind)?;
    state.push(Val::Bool(added));
    Ok(1)
}

fn insert_popup(state: &LuaState, id: i32, kind: String) -> LuaResult<bool> {
    if id == 0 {
        return Ok(false);
    }
    let mut sim = borrow_state_mut(state)?;
    let log = &mut sim.quest_log_entries;
    let active = log.entries.iter().any(|entry| entry.quest_id == id);
    let popups = &mut log.readiness.popups;
    // UNKNOWN native duplicate policy; retain the existing simulator policy.
    if !active || popups.iter().any(|(quest_id, _)| *quest_id == id) {
        return Ok(false);
    }
    popups.push((id, kind));
    Ok(true)
}

pub(crate) fn get_num_auto_quest_popups(state: &mut LuaState) -> LuaResult<u32> {
    let count = borrow_state(state)?
        .quest_log_entries
        .readiness
        .popups
        .len();
    state.push(Val::Num(count as f64));
    Ok(1)
}

pub(crate) fn get_auto_quest_popup(state: &mut LuaState) -> LuaResult<u32> {
    const READ_LIMIT: usize = 175;
    let index = f64::from_stack(state, 1)? as usize;
    if !(1..=READ_LIMIT).contains(&index) {
        return Ok(0);
    }
    let popup = borrow_state(state)?
        .quest_log_entries
        .readiness
        .popups
        .get(index - 1)
        .cloned();
    let Some((id, kind)) = popup else {
        return Ok(0);
    };
    let kind = match kind.as_str() {
        "OFFER" | "COMPLETE" => create_string(state, &kind),
        _ => Val::Nil,
    };
    state.push(Val::Num(f64::from(id)));
    state.push(kind);
    Ok(2)
}

pub(crate) fn remove_auto_quest_popup(state: &mut LuaState) -> LuaResult<u32> {
    let mut sim = borrow_state_mut(state)?;
    let id = match stack_val(state, 1) {
        Val::Num(n) => Some(n as i32),
        _ => sim
            .selected_quest_log_id
            .and_then(|id| i32::try_from(id).ok()),
    };
    if let Some(id) = id {
        sim.quest_log_entries
            .readiness
            .popups
            .retain(|(quest_id, _)| *quest_id != id);
    }
    Ok(0)
}

pub(crate) fn set_quest_readiness(state: &mut LuaState) -> LuaResult<u32> {
    let id = i32::from_stack(state, 1)?;
    let ready = bool::from_stack(state, 2)?;
    let auto_complete = bool::from_stack(state, 3)?;
    let notification = {
        let mut sim = borrow_state_mut(state)?;
        crate::c_api::quest_readiness::commit_supplied_readiness(&mut sim, id, ready, auto_complete)
    };
    if let Some(autocomplete) = notification {
        crate::lua_api::globals::state_backed_queries::dispatch_event_now(
            state,
            "QUEST_LOG_UPDATE",
            &[],
        )?;
        crate::c_api::quest_readiness::notify_readiness(state, id, autocomplete)?;
    }
    state.push(Val::Bool(notification.is_some()));
    Ok(1)
}

// Retail SplashFrame.lua:84 and Blizzard_AutoQuestPopUpTracker.lua:67.
// INFERRED: display a supplied quest offer using the existing quest-dialog state.
#[cfg(modern_retail_api)]
pub(crate) fn show_quest_offer(state: &mut LuaState) -> LuaResult<u32> {
    let quest_id = u32::from_stack(state, 1)?;
    let Ok(id) = i32::try_from(quest_id) else {
        return Ok(0);
    };
    {
        let mut sim = borrow_state_mut(state)?;
        let offer = sim
            .quest_log_entries
            .entries
            .iter()
            .find(|entry| entry.quest_id == id)
            .cloned();
        let Some(offer) = offer else { return Ok(0) };
        sim.quest_log_entries.readiness.dialog = None;
        sim.pending_quest_offer = Some(offer);
        sim.selected_quest_log_id = Some(quest_id);
    }
    crate::lua_api::globals::state_backed_queries::dispatch_event_now(state, "QUEST_DETAIL", &[])?;
    Ok(0)
}
