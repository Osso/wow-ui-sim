//! Quest verbs that publish accepted IDs and rich quest snapshots, mutate
//! per-session quest / achievement tracking fields, and queue quest events.
//!
//! Migrates 8 entries off `GLOBAL_NIL_STUBS`:
//!
//! - `ConfirmAcceptQuest()`               — consumes `pending_quest_offer`,
//!                                            publishes rich/lightweight membership,
//!                                            fires `QUEST_ACCEPTED`.
//! - `CloseQuestFrame()`                  — Wrath; `real/quest_giver.rs` otherwise.
//! - `AcknowledgeAutoQuestPopUp(id)`      — silent dismiss. Accepts any arg.
//! - `QuestChoiceFrame_SetActiveChoice(id)` — write `quest_choice_id`.
//! - `QuestMapLogTitleButton_OnClick(id)` — write `selected_quest_log_id`.
//! - `SetAbandonQuest()`                  — snapshot the currently selected
//!                                            quest into `abandon_quest_id`.
//! - `SetTrackedAchievement(id, tracked)` — add/remove achievement id from
//!                                            `tracked_achievements`.
//! - `UntrackAchievement(id)`             — remove id (no-op when absent).
//!
//! Wrath and Classic mark with `SetAbandonQuest`, then commit through `AbandonQuest`.
//! Retail, PTR and Forever retain the immediate `SetAbandonQuest` transition and its
//! `QUEST_REMOVED` notification.
//!
//! Registered from `register_tail_globals` after `missing_surface`.

use crate::c_api::c_quest_log::quest_log_row;
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::event::{Event, EventArg};
use crate::lua_api::frame::methods::methods_hierarchy::reparent_widget;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, extract_frame_id};
use crate::lua_api::sim_substates::QuestLogState;
use crate::lua_api::state::QuestPortraitState;
use crate::lua_bridge::stack_val;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};

fn stack_u32(state: &mut LuaState, index: i32) -> Option<u32> {
    match stack_val(state, index) {
        Val::Num(n) if n >= 0.0 => Some(n as u32),
        _ => None,
    }
}

fn stack_i32(state: &mut LuaState, index: i32) -> Option<i32> {
    match stack_val(state, index) {
        Val::Num(n) => Some(n as i32),
        _ => None,
    }
}

fn stack_bool(state: &mut LuaState, index: i32) -> Option<bool> {
    match stack_val(state, index) {
        Val::Bool(b) => Some(b),
        Val::Nil => None,
        Val::Num(n) => Some(n != 0.0),
        _ => None,
    }
}

/// Consume the selected snapshot and publish rich/lightweight membership before
/// the existing queued QUEST_ACCEPTED. No pending offer remains a silent no-op.
fn confirm_accept_quest(state: &mut LuaState) -> LuaResult<u32> {
    let mut st = borrow_state_mut(state)?;
    let Some(offer) = st.pending_quest_offer.as_ref() else {
        return Ok(0);
    };
    let quest_id = offer.quest_id;
    let id = u32::try_from(quest_id)
        .map_err(|_| rilua::runtime_error("pending quest ID must be nonnegative"))?;
    let offer = st
        .pending_quest_offer
        .take()
        .expect("validated pending offer");
    append_quest_log_entry(&mut st.quest_log, id);
    if !st
        .quest_log_entries
        .entries
        .iter()
        .any(|entry| entry.quest_id == quest_id)
    {
        st.quest_log_entries.entries.push(offer);
    }
    let args = quest_accepted_args(&st.quest_log_entries, quest_id);
    st.events.push(Event {
        name: "QUEST_ACCEPTED".to_string(),
        args,
    });
    #[cfg(classic_client_api)]
    queue_log_change(&mut st.events);
    Ok(0)
}

#[cfg(classic_client_api)]
fn queue_log_change(events: &mut crate::event::EventQueue) {
    events.push(Event {
        name: "UNIT_QUEST_LOG_CHANGED".to_string(),
        args: vec![EventArg::String("player".to_string())],
    });
    events.push_unique("QUEST_LOG_UPDATE");
}

/// `QUEST_ACCEPTED` payload: the retail line sends the quest ID, Mists, Era and
/// Anniversary send the log row and the quest ID, and Wrath sends its row.
pub(super) fn quest_accepted_args(log: &QuestLogState, quest_id: i32) -> Vec<EventArg> {
    let values = quest_accepted_values(log, quest_id).into_iter();
    values.map(EventArg::Number).collect()
}

/// The numbers of `quest_accepted_args`, for a caller that dispatches at once.
pub(super) fn quest_accepted_values(log: &QuestLogState, quest_id: i32) -> Vec<f64> {
    let id = f64::from(quest_id);
    let row = quest_log_row(log, quest_id).unwrap_or_default() as f64;
    match ACTIVE {
        ClientProfile::Retail | ClientProfile::Ptr | ClientProfile::WowForever => vec![id],
        ClientProfile::Mists | ClientProfile::Era | ClientProfile::Anniversary => vec![row, id],
        ClientProfile::Wrath => {
            let position = log.entries.iter().position(|row| row.quest_id == quest_id);
            vec![position.map_or(0, |index| index + 1) as f64]
        }
    }
}

pub(crate) fn append_quest_log_entry(quest_log: &mut Vec<u32>, quest_id: u32) {
    if !quest_log.contains(&quest_id) {
        quest_log.push(quest_id);
    }
}

#[cfg(feature = "client-wrath")]
fn accept_quest(state: &mut LuaState) -> LuaResult<u32> {
    let index = {
        let mut sim = borrow_state_mut(state)?;
        if !super::group_queries::unit_exists_in_state(&sim, "player") {
            return Ok(0);
        }
        let Some(offer) = sim.pending_quest_offer.take() else {
            return Ok(0);
        };
        let id = offer.quest_id as u32;
        if sim.quest_log_entries.entries.len() >= crate::c_api::c_quest_log::MAX_QUESTS_CAN_ACCEPT {
            None
        } else {
            append_quest_log_entry(&mut sim.quest_log, id);
            let quest_id = offer.quest_id;
            sim.quest_log_entries.entries.push(offer);
            sim.quest_log_entries.wrath_row_of(quest_id)
        }
    };
    publish_accept_response(state, index)?;
    finish_wrath_quest_dialog(state)?;
    Ok(0)
}

#[cfg(feature = "client-wrath")]
pub(super) fn finish_wrath_quest_dialog(state: &mut LuaState) -> LuaResult<()> {
    {
        let mut sim = borrow_state_mut(state)?;
        sim.end_quest_npc();
        if sim.gossip.giver_guid == 0 {
            return Ok(());
        }
        // Authenticated 12340 order: NPC/inform, interaction, synchronous event.
        sim.gossip.giver_guid = 0;
        sim.gossip.inform_guid = 0;
        sim.gossip.interact_guid = 0;
    }
    super::state_backed_queries::dispatch_event_now(state, "QUEST_FINISHED", &[])
}

#[cfg(feature = "client-wrath")]
fn close_wrath_quest(state: &mut LuaState) -> LuaResult<u32> {
    // CloseQuest retains current quest/phase, sent latch and pending requests.
    finish_wrath_quest_dialog(state)?;
    Ok(0)
}

#[cfg(feature = "client-wrath")]
fn publish_accept_response(state: &mut LuaState, index: Option<usize>) -> LuaResult<()> {
    let Some(index) = index else {
        let text = crate::lua_api::methods::create_string_static(state, "Your quest log is full.");
        return super::state_backed_queries::dispatch_event_now(state, "UI_ERROR_MESSAGE", &[text]);
    };
    // Simulator server-response policy; not a claim that AcceptQuest inserts locally.
    super::state_backed_queries::dispatch_event_now(
        state,
        "QUEST_ACCEPTED",
        &[Val::Num(index as f64)],
    )?;
    notify_quest_log_changed(state)
}

#[cfg(any(feature = "client-wrath", classic_client_api))]
pub(super) fn notify_quest_log_changed(state: &mut LuaState) -> LuaResult<()> {
    let player = crate::lua_api::methods::create_string_static(state, "player");
    super::state_backed_queries::dispatch_event_now(state, "UNIT_QUEST_LOG_CHANGED", &[player])?;
    borrow_state_mut(state)?
        .events
        .push_unique("QUEST_LOG_UPDATE");
    Ok(())
}

/// INFERRED: the current offer uses the supplied flags of its quest record.
fn offer_has_flag(sim: &crate::lua_api::SimState, flag: u32) -> bool {
    let flags = sim.pending_quest_offer.as_ref().and_then(|offer| {
        sim.quest_log_entries
            .abandon_record_flags
            .get(&offer.quest_id)
    });
    flags.is_some_and(|flags| flags & flag != 0)
}

/// `QuestFlagsPVP()` for the offered quest.
// VERIFIED (R88h223, Retail): one Boolean, with a local player and a clear player gate.
// INFERRED: Wrath and Classic use the same predicate.
pub(crate) fn pvp_offer(state: &mut LuaState) -> LuaResult<u32> {
    // VERIFIED (R88h223): bit 13 of the current quest-flags word.
    const QUEST_FLAG_PVP: u32 = 8192;
    let value = {
        let sim = borrow_state(state)?;
        let gate_open = sim.player.present && !sim.player.quest_pvp_gate_blocked;
        gate_open && offer_has_flag(&sim, QUEST_FLAG_PVP)
    };
    state.push(Val::Bool(value));
    Ok(1)
}

/// `QuestGetAutoAccept()` for the offered quest. `FrameXML/QuestFrame.lua:328` hides the Decline
/// button for it.
#[cfg(feature = "client-wrath")]
fn auto_accept_offer(state: &mut LuaState) -> LuaResult<u32> {
    // INFERRED: the auto-accept bit of the quest flags in the open Wrath server projects.
    const QUEST_FLAG_AUTO_ACCEPT: u32 = 0x80000;
    let value = offer_has_flag(&*borrow_state(state)?, QUEST_FLAG_AUTO_ACCEPT);
    state.push(Val::Bool(value));
    Ok(1)
}

/// `CloseQuestFrame()` — clear the pending offer and dialog. `QUEST_FINISHED`
/// is sent at the call, and only when one of them was open.
#[cfg(feature = "client-wrath")]
fn close_quest_frame(state: &mut LuaState) -> LuaResult<u32> {
    let had_dialog = {
        let mut sim = borrow_state_mut(state)?;
        sim.end_quest_npc();
        let offer = sim.pending_quest_offer.take();
        let dialog = sim.quest_log_entries.readiness.dialog.take();
        offer.is_some() || dialog.is_some()
    };
    if had_dialog {
        crate::lua_api::client_events::signal(state, "QUEST_FINISHED", &[])?;
    }
    Ok(0)
}

/// `AcknowledgeAutoQuestPopUp(id)` — silent dismiss. The id is accepted
/// but not recorded; retail just clears the popup.
fn acknowledge_auto_quest_popup(state: &mut LuaState) -> LuaResult<u32> {
    let _ = stack_u32(state, 1);
    Ok(0)
}

/// `QuestChoiceFrame_SetActiveChoice(id)` — write `quest_choice_id`.
fn quest_choice_set_active(state: &mut LuaState) -> LuaResult<u32> {
    let id = stack_u32(state, 1);
    borrow_state_mut(state)?.quest_choice_id = id;
    Ok(0)
}

/// `QuestMapLogTitleButton_OnClick(questId)` — write `selected_quest_log_id`.
fn quest_map_log_title_button_on_click(state: &mut LuaState) -> LuaResult<u32> {
    let id = stack_u32(state, 1);
    let mut sim = borrow_state_mut(state)?;
    #[cfg(not(feature = "client-wrath"))]
    if sim.selected_quest_log_id != id {
        sim.quest_log_entries.readiness.dialog = None;
    }
    sim.selected_quest_log_id = id;
    Ok(0)
}

/// `SetAbandonQuest()` — snapshot the currently selected quest as the
/// abandon target and fire `QUEST_REMOVED` to signal intent. The sim does
/// not run a two-step confirm (`AbandonQuest` in retail); the mark is the
/// full commitment.
#[cfg(not(any(feature = "client-wrath", classic_client_api)))]
fn set_abandon_quest(state: &mut LuaState) -> LuaResult<u32> {
    let (removed, id) = {
        let mut st = borrow_state_mut(state)?;
        let Some(id) = st.selected_quest_log_id else {
            return Ok(0);
        };
        let before = st.quest_log.len();
        st.quest_log.retain(|q| *q != id);
        let removed = st.quest_log.len() != before;
        st.quest_log_entries
            .entries
            .retain(|entry| entry.quest_id != id as i32);
        st.quest_log_entries.objective_progress.remove(&(id as i32));
        st.quest_log_entries
            .background_materials
            .remove(&(id as i32));
        st.quest_watch_types.remove(&(id as i32));
        st.quest_log_entries.readiness.remove_quest(id as i32);
        st.abandon_quest_id = Some(id);
        if st
            .pending_quest_offer
            .as_ref()
            .map(|offer| offer.quest_id as u32)
            == Some(id)
        {
            st.pending_quest_offer = None;
        }
        (removed, id)
    };
    if removed {
        borrow_state_mut(state)?.events.push(Event {
            name: "QUEST_REMOVED".to_string(),
            args: quest_removed_args(id),
        });
    }
    Ok(0)
}

/// `QUEST_REMOVED` payload. The retail line adds `wasReplayQuest`; the model
/// has no replay quests.
#[cfg(not(any(feature = "client-wrath", classic_client_api)))]
fn quest_removed_args(quest_id: u32) -> Vec<EventArg> {
    vec![
        EventArg::Number(f64::from(quest_id)),
        EventArg::Boolean(false),
    ]
}

/// Wrath and Classic selection marks an active identity; it does not commit abandonment.
/// Their quest logs call this before the confirmation popup.
#[cfg(any(feature = "client-wrath", classic_client_api))]
fn set_abandon_quest(state: &mut LuaState) -> LuaResult<u32> {
    let mut sim = borrow_state_mut(state)?;
    sim.abandon_quest_id = sim.selected_quest_log_id.filter(|id| {
        sim.quest_log_entries
            .entries
            .iter()
            .any(|row| row.quest_id as u32 == *id)
    });
    Ok(0)
}

/// Model the server removal response, retaining the client's marked identity.
#[cfg(any(feature = "client-wrath", classic_client_api))]
fn abandon_quest(state: &mut LuaState) -> LuaResult<u32> {
    let removed = abandon_marked_quest(&mut *borrow_state_mut(state)?);
    if let Some((quest_id, bags)) = removed {
        if !bags.is_empty() {
            crate::c_api::new_items::publish_bag_receipts(state, bags)?;
        }
        publish_abandonment(state, quest_id)?;
    }
    Ok(0)
}

#[cfg(feature = "client-wrath")]
fn publish_abandonment(state: &mut LuaState, _quest_id: u32) -> LuaResult<()> {
    notify_quest_log_changed(state)
}

/// INFERRED: Classic reports the removed quest, then the changed log.
#[cfg(classic_client_api)]
fn publish_abandonment(state: &mut LuaState, quest_id: u32) -> LuaResult<()> {
    let id = Val::Num(f64::from(quest_id));
    super::state_backed_queries::dispatch_event_now(state, "QUEST_REMOVED", &[id])?;
    notify_quest_log_changed(state)
}

/// The ID of the removed quest and the bags that lost its items.
#[cfg(any(feature = "client-wrath", classic_client_api))]
fn abandon_marked_quest(
    sim: &mut crate::lua_api::SimState,
) -> Option<(u32, std::collections::BTreeSet<i32>)> {
    let id = sim.abandon_quest_id?;
    if !sim.quest_log_entries.abandon(id as i32) {
        return None;
    }
    sim.quest_log.retain(|quest| *quest != id);
    sim.quest_watch_types.remove(&(id as i32));
    if sim.selected_quest_log_id == Some(id) {
        sim.selected_quest_log_id = None;
    }
    if sim
        .pending_quest_offer
        .as_ref()
        .map(|offer| offer.quest_id as u32)
        == Some(id)
    {
        sim.pending_quest_offer = None;
    }
    let bags = crate::c_api::c_quest_log::actions::remove_quest_items(sim, id as i32);
    Some((id, bags))
}

/// `SetTrackedAchievement(id, tracked)` — add or remove by id.
fn set_tracked_achievement(state: &mut LuaState) -> LuaResult<u32> {
    let Some(id) = stack_i32(state, 1) else {
        return Ok(0);
    };
    let tracked = stack_bool(state, 2).unwrap_or(true);
    let mut st = borrow_state_mut(state)?;
    if tracked {
        if !st.tracked_achievements.contains(&id) {
            st.tracked_achievements.push(id);
        }
    } else {
        st.tracked_achievements
            .retain(|tracked_id| *tracked_id != id);
    }
    Ok(0)
}

/// `UntrackAchievement(id)` — remove from `tracked_achievements`.
fn untrack_achievement(state: &mut LuaState) -> LuaResult<u32> {
    let Some(id) = stack_i32(state, 1) else {
        return Ok(0);
    };
    borrow_state_mut(state)?
        .tracked_achievements
        .retain(|tracked_id| *tracked_id != id);
    Ok(0)
}

fn stack_string(state: &mut LuaState, index: i32) -> String {
    let Val::Str(s) = stack_val(state, index) else {
        return String::new();
    };
    state
        .gc
        .string_arena
        .get(s)
        .and_then(|lua_str| std::str::from_utf8(lua_str.data()).ok())
        .map(str::to_owned)
        .unwrap_or_default()
}

fn stack_f64(state: &mut LuaState, index: i32) -> f64 {
    match stack_val(state, index) {
        Val::Num(n) => n,
        _ => 0.0,
    }
}

/// `QuestFrame_ShowQuestPortrait(parent, portraitDisplayID,
/// mountPortraitDisplayID, modelSceneID, text, name, x, y, hideModel)`
/// — records the request on `SimState.quest_portrait_state` and
/// reparents the global `QuestModelScene` frame to `parent` so the
/// dialog visually owns the portrait. Tests probe state directly; the
/// 3D model itself is intentionally not rendered.
fn quest_frame_show_quest_portrait(state: &mut LuaState) -> LuaResult<u32> {
    let parent_val = stack_val(state, 1);
    let parent_id = extract_frame_id(state, parent_val);
    let portrait_display_id = stack_i32(state, 2).unwrap_or(0);
    let mount_portrait_display_id = stack_i32(state, 3).unwrap_or(0);
    let model_scene_id = stack_i32(state, 4).unwrap_or(0);
    let text = stack_string(state, 5);
    let name = stack_string(state, 6);
    let x = stack_f64(state, 7);
    let y = stack_f64(state, 8);
    let hide_model = stack_bool(state, 9).unwrap_or(false);

    let mut sim = borrow_state_mut(state)?;
    let model_scene_id_u64 = sim.widgets.get_id_by_name("QuestModelScene");
    sim.quest_portrait_state = Some(QuestPortraitState {
        parent_frame_id: parent_id,
        portrait_display_id,
        mount_portrait_display_id,
        model_scene_id,
        text,
        name,
        x,
        y,
        hide_model,
    });
    if let Some(scene_id) = model_scene_id_u64 {
        reparent_widget(&mut sim.widgets, scene_id, parent_id);
    }
    Ok(0)
}

/// `QuestFrame_HideQuestPortrait()` — clears
/// `SimState.quest_portrait_state` and detaches the global
/// `QuestModelScene` from its parent (matching Blizzard's
/// `SetParent(nil)` step).
fn quest_frame_hide_quest_portrait(state: &mut LuaState) -> LuaResult<u32> {
    let mut sim = borrow_state_mut(state)?;
    sim.quest_portrait_state = None;
    if let Some(scene_id) = sim.widgets.get_id_by_name("QuestModelScene") {
        reparent_widget(&mut sim.widgets, scene_id, None);
    }
    Ok(0)
}

pub fn register_all(lua: &mut rilua::Lua) -> crate::Result<()> {
    register_quest_state_verbs(lua)?;
    register_quest_portrait_verbs(lua)?;
    Ok(())
}

#[cfg(feature = "client-wrath")]
fn register_close_quest(lua: &mut rilua::Lua) -> crate::Result<()> {
    LuaApiMut::register_function(lua, "CloseQuestFrame", close_quest_frame)?;
    LuaApiMut::register_function(lua, "CloseQuest", close_wrath_quest)?;
    Ok(())
}

#[cfg(not(feature = "client-wrath"))]
fn register_close_quest(lua: &mut rilua::Lua) -> crate::Result<()> {
    super::real::quest_giver::register_all(lua)?;
    Ok(())
}

fn register_quest_state_verbs(lua: &mut rilua::Lua) -> crate::Result<()> {
    #[cfg(feature = "client-wrath")]
    LuaApiMut::register_function(lua, "AcceptQuest", accept_quest)?;
    LuaApiMut::register_function(lua, "ConfirmAcceptQuest", confirm_accept_quest)?;
    register_close_quest(lua)?;
    // Retail registers it with its other offer dialog reads.
    #[cfg(any(feature = "client-wrath", classic_client_api))]
    LuaApiMut::register_function(lua, "QuestFlagsPVP", pvp_offer)?;
    #[cfg(feature = "client-wrath")]
    LuaApiMut::register_function(lua, "QuestGetAutoAccept", auto_accept_offer)?;
    LuaApiMut::register_function(
        lua,
        "AcknowledgeAutoQuestPopUp",
        acknowledge_auto_quest_popup,
    )?;
    LuaApiMut::register_function(
        lua,
        "QuestChoiceFrame_SetActiveChoice",
        quest_choice_set_active,
    )?;
    LuaApiMut::register_function(
        lua,
        "QuestMapLogTitleButton_OnClick",
        quest_map_log_title_button_on_click,
    )?;
    LuaApiMut::register_function(lua, "SetAbandonQuest", set_abandon_quest)?;
    #[cfg(any(feature = "client-wrath", classic_client_api))]
    LuaApiMut::register_function(lua, "AbandonQuest", abandon_quest)?;
    LuaApiMut::register_function(lua, "SetTrackedAchievement", set_tracked_achievement)?;
    LuaApiMut::register_function(lua, "UntrackAchievement", untrack_achievement)?;
    Ok(())
}

fn register_quest_portrait_verbs(lua: &mut rilua::Lua) -> crate::Result<()> {
    // Retail and PTR register it with the offer classifications.
    #[cfg(any(feature = "client-wowforever", classic_client_api))]
    LuaApiMut::register_function(
        lua,
        "GetQuestPortraitGiver",
        crate::c_api::c_quest_log::portrait::get_offer_portrait,
    )?;
    #[cfg(classic_client_api)]
    LuaApiMut::register_function(
        lua,
        "GetQuestLogPortraitGiver",
        crate::c_api::c_quest_log::portrait::get_portrait,
    )?;
    #[cfg(modern_retail_api)]
    if crate::client_profile::ACTIVE.shares_retail_12_api() {
        LuaApiMut::register_function(
            lua,
            "QuestLogShouldShowPortrait",
            crate::c_api::c_quest_log::portrait::should_show,
        )?;
    }
    LuaApiMut::register_function(
        lua,
        "QuestFrame_ShowQuestPortrait",
        quest_frame_show_quest_portrait,
    )?;
    LuaApiMut::register_function(
        lua,
        "QuestFrame_HideQuestPortrait",
        quest_frame_hide_quest_portrait,
    )?;
    Ok(())
}
