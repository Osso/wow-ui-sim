use crate::lua_api::state::{QuestLogEntry, SimState};

pub fn current_entry(sim: &SimState) -> Option<&QuestLogEntry> {
    if let Some(offer) = &sim.pending_quest_offer {
        return Some(offer);
    }
    let (id, _) = sim.quest_log_entries.readiness.dialog?;
    sim.quest_log_entries
        .entries
        .iter()
        .find(|row| row.quest_id == id)
}
