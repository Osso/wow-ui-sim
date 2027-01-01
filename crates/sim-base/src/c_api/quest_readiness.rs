//! QL-2 authored readiness/dialog state. No reward grants or native timing claims.
use std::collections::HashSet;

use crate::lua_api::SimState;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QuestDialogPhase {
    Progress,
    Rewards,
}

#[derive(Debug, Clone, Default)]
pub struct QuestReadinessState {
    pub auto_complete: HashSet<i32>,
    pub notified: HashSet<i32>,
    pub dialog: Option<(i32, QuestDialogPhase)>,
    /// Supplied Wrath active-player context; fixtures explicitly set presence.
    pub active_player_present: bool,
    /// Wrath response latch; SetState resets it, CloseQuest preserves it.
    pub response_sent: bool,
    /// Concrete supplied next quest ID; zero means no continuation.
    pub next_quest_id: i32,
    /// Supplied simulator response policy: acceptance completes a cache-hit callback inline.
    /// False does not specify when a native cache-miss callback will complete.
    pub completion_callback_cache_hit: bool,
    /// CompleteQuest request awaiting simulator-supplied offer data.
    pub reward_requested: Option<i32>,
    /// GetQuestReward request awaiting simulator acceptance, not a receipt.
    pub pending_reward_choice: Option<(i32, usize)>,
    pub popups: Vec<(i32, String)>,
}

impl QuestReadinessState {
    pub fn remove_quest(&mut self, quest_id: i32) {
        self.auto_complete.remove(&quest_id);
        self.notified.remove(&quest_id);
        self.popups.retain(|(id, _)| *id != quest_id);
        if self.dialog.is_some_and(|(id, _)| id == quest_id) {
            self.dialog = None;
        }
    }
}

pub fn is_ready(sim: &SimState, quest_id: i32) -> bool {
    sim.quest_log_entries
        .entries
        .iter()
        .any(|entry| entry.quest_id == quest_id && entry.is_complete && !entry.is_failed)
}

pub fn has_reward_dialog_context(sim: &SimState, quest_id: i32) -> bool {
    if has_active_npc_quest(sim, quest_id) {
        return true;
    }
    cfg!(modern_retail_api)
        && sim.quest_log_entries.readiness.dialog == Some((quest_id, QuestDialogPhase::Rewards))
        && sim
            .quest_log_entries
            .readiness
            .auto_complete
            .contains(&quest_id)
        && is_ready(sim, quest_id)
}

pub fn has_active_npc_quest(sim: &SimState, quest_id: i32) -> bool {
    sim.gossip.active
        && sim
            .gossip
            .active_quests
            .iter()
            .any(|row| i32::try_from(row.quest_id).ok() == Some(quest_id))
        && sim
            .quest_log_entries
            .entries
            .iter()
            .any(|entry| entry.quest_id == quest_id)
}
