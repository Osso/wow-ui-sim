use crate::lua_api::SimState;
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_bridge::FromStack;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
pub use sim_base::c_api::quest_readiness::QuestDialogPhase;
pub(crate) use sim_base::c_api::quest_readiness::has_active_npc_quest;
pub(crate) use sim_base::c_api::quest_readiness::has_reward_dialog_context;
pub(crate) use sim_base::c_api::quest_readiness::is_ready;

pub(crate) fn ready_for_turn_in(state: &mut LuaState) -> LuaResult<u32> {
    let quest_id = Option::<i32>::from_stack(state, 1)?.unwrap_or(0);
    let ready = {
        let sim = borrow_state(state)?;
        is_ready(&sim, quest_id)
    };
    state.push(Val::Bool(ready));
    Ok(1)
}

/// Called inside QL-1's mutation scope, before its first notification.
/// Returns whether an opted-in first-ready notification was committed.
pub(crate) fn commit_objective_readiness(sim: &mut SimState, quest_id: i32) -> bool {
    let complete = sim
        .quest_log_entries
        .objective_progress
        .get(&quest_id)
        .filter(|progress| !progress.objectives.is_empty())
        .map(|progress| {
            progress
                .objectives
                .iter()
                .all(|row| row.finished || row.optional)
        });
    if let Some(complete) = complete {
        if let Some(entry) = sim
            .quest_log_entries
            .entries
            .iter_mut()
            .find(|entry| entry.quest_id == quest_id)
        {
            entry.is_complete = complete && !entry.is_failed;
        }
    }
    sync_gossip_readiness(sim, quest_id);
    commit_autocomplete_notification(sim, quest_id)
}

pub(crate) fn sync_gossip_readiness(sim: &mut SimState, quest_id: i32) {
    let ready = is_ready(sim, quest_id);
    for row in &mut sim.gossip.active_quests {
        if i32::try_from(row.quest_id).ok() == Some(quest_id) {
            row.is_complete = Some(ready);
        }
    }
}

fn commit_autocomplete_notification(sim: &mut SimState, quest_id: i32) -> bool {
    let opted_in = sim
        .quest_log_entries
        .readiness
        .auto_complete
        .contains(&quest_id);
    if !opted_in || !is_ready(sim, quest_id) {
        return false;
    }
    sim.quest_log_entries.readiness.notified.insert(quest_id)
}

pub(crate) fn commit_supplied_readiness(
    sim: &mut SimState,
    quest_id: i32,
    complete: bool,
    auto_complete: bool,
) -> Option<bool> {
    let entry = sim
        .quest_log_entries
        .entries
        .iter_mut()
        .find(|entry| entry.quest_id == quest_id && !entry.is_failed)?;
    let was_opted_in = sim
        .quest_log_entries
        .readiness
        .auto_complete
        .contains(&quest_id);
    if entry.is_complete == complete && was_opted_in == auto_complete {
        return None;
    }
    entry.is_complete = complete;
    if auto_complete {
        sim.quest_log_entries
            .readiness
            .auto_complete
            .insert(quest_id);
    } else {
        sim.quest_log_entries
            .readiness
            .auto_complete
            .remove(&quest_id);
    }
    sync_gossip_readiness(sim, quest_id);
    Some(commit_autocomplete_notification(sim, quest_id))
}

pub(crate) fn notify_readiness(
    state: &mut LuaState,
    quest_id: i32,
    autocomplete: bool,
) -> LuaResult<()> {
    let refresh_progress = {
        let sim = borrow_state(state)?;
        sim.quest_log_entries.readiness.dialog == Some((quest_id, QuestDialogPhase::Progress))
            && sim.selected_quest_log_id == u32::try_from(quest_id).ok()
            && has_active_npc_quest(&sim, quest_id)
    };
    if refresh_progress {
        dispatch_event_now(state, "QUEST_PROGRESS", &[])?;
    }
    if autocomplete {
        dispatch_event_now(
            state,
            "QUEST_AUTOCOMPLETE",
            &[Val::Num(f64::from(quest_id))],
        )?;
    }
    Ok(())
}

pub(crate) fn select_active_dialog(state: &mut LuaState, quest_id: u32) -> LuaResult<u32> {
    let Ok(id) = i32::try_from(quest_id) else {
        return Ok(0);
    };
    let event = {
        let mut sim = borrow_state_mut(state)?;
        if !has_active_npc_quest(&sim, id) {
            return Ok(0);
        }
        let phase = if is_ready(&sim, id) {
            QuestDialogPhase::Rewards
        } else {
            QuestDialogPhase::Progress
        };
        sim.selected_quest_log_id = Some(quest_id);
        sim.quest_log_entries.readiness.dialog = Some((id, phase));
        sim.open_quest_npc();
        if phase == QuestDialogPhase::Rewards {
            "QUEST_COMPLETE"
        } else {
            "QUEST_PROGRESS"
        }
    };
    dispatch_event_now(state, event, &[])?;
    Ok(0)
}

// INFERRED: a ready, opted-in quest can open its reward dialog without an NPC.
#[cfg(modern_retail_api)]
pub(crate) fn show_remote_completion(state: &mut LuaState) -> LuaResult<u32> {
    let quest_id = i32::from_stack(state, 1)?;
    {
        let mut sim = borrow_state_mut(state)?;
        if !is_ready(&sim, quest_id)
            || !sim
                .quest_log_entries
                .readiness
                .auto_complete
                .contains(&quest_id)
        {
            return Ok(0);
        }
        sim.selected_quest_log_id = u32::try_from(quest_id).ok();
        sim.quest_log_entries.readiness.dialog = Some((quest_id, QuestDialogPhase::Rewards));
        sim.pending_quest_offer = None;
    }
    dispatch_event_now(state, "QUEST_COMPLETE", &[])?;
    Ok(0)
}

/// The quest of the open NPC dialog, while it is the selected quest.
pub fn active_dialog_quest_id(state: &LuaState) -> LuaResult<Option<i32>> {
    let sim = borrow_state(state)?;
    let Some((quest_id, _)) = sim.quest_log_entries.readiness.dialog else {
        return Ok(None);
    };
    let selected = sim
        .selected_quest_log_id
        .and_then(|id| i32::try_from(id).ok());
    Ok(
        (selected == Some(quest_id) && has_reward_dialog_context(&sim, quest_id))
            .then_some(quest_id),
    )
}

/// The quest whose rows the dialog getters and links read: the selected quest for its fixed
/// rewards, the quest of the open reward dialog for its choices.
pub(crate) fn dialog_row_quest_id(state: &LuaState, selector: &str) -> LuaResult<Option<i32>> {
    match selector {
        "reward" => Ok(borrow_state(state)?
            .selected_quest_log_id
            .and_then(|id| i32::try_from(id).ok())),
        "choice" => active_dialog_quest_id(state),
        _ => Ok(None),
    }
}

pub(crate) fn is_quest_completable(state: &mut LuaState) -> LuaResult<u32> {
    let completable = {
        let sim = borrow_state(state)?;
        sim.quest_log_entries
            .readiness
            .dialog
            .is_some_and(|(id, _)| {
                sim.selected_quest_log_id == u32::try_from(id).ok()
                    && has_reward_dialog_context(&sim, id)
                    && is_ready(&sim, id)
            })
    };
    state.push(Val::Bool(completable));
    Ok(1)
}

pub(crate) fn complete_quest(state: &mut LuaState) -> LuaResult<u32> {
    {
        let mut sim = borrow_state_mut(state)?;
        let Some((id, QuestDialogPhase::Progress)) = sim.quest_log_entries.readiness.dialog else {
            return Ok(0);
        };
        let selected = sim.selected_quest_log_id == u32::try_from(id).ok();
        if !selected || !has_active_npc_quest(&sim, id) || !is_ready(&sim, id) {
            return Ok(0);
        }
        sim.quest_log_entries.readiness.dialog = Some((id, QuestDialogPhase::Rewards));
    }
    dispatch_event_now(state, "QUEST_COMPLETE", &[])?;
    Ok(0)
}
