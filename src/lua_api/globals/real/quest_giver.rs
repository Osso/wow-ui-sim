//! The open quest giver of every client but Wrath: `CloseQuest`, `DeclineQuest` and the
//! simulated server answer to a decline (docs/specs/quest-giver-close.md).

use crate::c_api::c_player_interaction_manager::{QUEST_GIVER_INTERACTION, fire_frame_hide};
use crate::lua_api::SimState;
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult};

/// The quest of the open offer or dialog panel.
pub(crate) fn open_quest_id(sim: &SimState) -> Option<i32> {
    let offered = sim.pending_quest_offer.as_ref().map(|offer| offer.quest_id);
    offered.or_else(|| sim.quest_log_entries.readiness.dialog.map(|(id, _)| id))
}

/// An offer or dialog panel, or the greeting, which only has the interaction.
pub(crate) fn is_open(sim: &SimState) -> bool {
    open_quest_id(sim).is_some()
        || sim.quest_npc.is_some()
        || sim
            .active_player_interactions
            .contains(&QUEST_GIVER_INTERACTION)
}

/// Drops the quest giver's panels and interaction.
fn forget(sim: &mut SimState) {
    sim.pending_quest_offer = None;
    sim.quest_log_entries.readiness.dialog = None;
    sim.gossip.pending_decline = None;
    sim.end_interaction(QUEST_GIVER_INTERACTION);
}

/// Clears the quest giver and the `questnpc` unit. Callers then [`announce`] the close.
pub(crate) fn clear(sim: &mut SimState) {
    forget(sim);
    sim.end_quest_giver();
}

/// The close events, sent after the state is clear: a `CloseQuest` from the stock
/// `OnHide` finds nothing open. Native dispatch multiplicity is UNKNOWN; send each once.
pub(crate) fn announce(state: &mut LuaState) -> LuaResult<()> {
    dispatch_event_now(state, "QUEST_FINISHED", &[])?;
    fire_frame_hide(state, QUEST_GIVER_INTERACTION);
    Ok(())
}

/// Closes an open quest giver, for `CloseQuest` and for a player who walks away.
pub(crate) fn close(state: &mut LuaState) -> LuaResult<()> {
    if !is_open(&*borrow_state(state)?) {
        return Ok(());
    }
    clear(&mut *borrow_state_mut(state)?);
    announce(state)
}

fn close_quest(state: &mut LuaState) -> LuaResult<u32> {
    close(state)?;
    Ok(0)
}

/// Returns true for an auto-launched quest, which closes at once. Any other quest
/// leaves a request that waits for [`answer_decline`].
fn submit_decline(sim: &mut SimState) -> bool {
    if sim.gossip.pending_decline.is_some() {
        return false;
    }
    let Some(quest_id) = open_quest_id(sim) else {
        return false;
    };
    if sim.quest_log_entries.auto_launched.contains(&quest_id) {
        return true;
    }
    sim.gossip.pending_decline = Some(quest_id);
    false
}

fn decline_quest(state: &mut LuaState) -> LuaResult<u32> {
    let closes_now = submit_decline(&mut *borrow_state_mut(state)?);
    if closes_now {
        close(state)?;
    }
    Ok(0)
}

fn has_other_quest(sim: &SimState, declined: i32) -> bool {
    let gossip = &sim.gossip;
    let mut rows = gossip.active_quests.iter().chain(&gossip.available_quests);
    gossip.active && rows.any(|row| i32::try_from(row.quest_id).ok() != Some(declined))
}

/// Simulator policy, not native evidence: the server reaction to a decline is UNKNOWN.
/// Returns the event of the answer: the greeting again, or nothing left but the close.
fn take_decline_answer(sim: &mut SimState) -> Option<bool> {
    let declined = sim.gossip.pending_decline.take()?;
    if open_quest_id(sim) != Some(declined) {
        return None;
    }
    let greets = has_other_quest(sim, declined);
    if greets {
        forget(sim);
        sim.open_interaction(QUEST_GIVER_INTERACTION);
        sim.open_quest_npc();
    } else {
        clear(sim);
    }
    Some(greets)
}

/// Delivers the answer to a pending decline. Runs at the start of a tick.
pub(crate) fn answer_decline(state: &mut LuaState) -> LuaResult<()> {
    let answer = take_decline_answer(&mut *borrow_state_mut(state)?);
    match answer {
        Some(true) => dispatch_event_now(state, "QUEST_GREETING", &[]),
        Some(false) => announce(state),
        None => Ok(()),
    }
}

pub(crate) fn register_all(lua: &mut rilua::Lua) -> LuaResult<()> {
    LuaApiMut::register_function(lua, "CloseQuest", close_quest)?;
    LuaApiMut::register_function(lua, "CloseQuestFrame", close_quest)?;
    LuaApiMut::register_function(lua, "DeclineQuest", decline_quest)
}
