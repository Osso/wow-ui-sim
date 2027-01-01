use crate::client_profile::ACTIVE;
use crate::event::{Event, EventArg};
use crate::lua_api::state::SimState;
pub use sim_base::c_api::quest_special_item::QuestSpecialItemCacheRecord;
pub use sim_base::c_api::quest_special_item::QuestSpecialItemCacheUpdate;
pub use sim_base::c_api::quest_special_item::QuestSpecialItemCallback;
pub use sim_base::c_api::quest_special_item::QuestSpecialItemObject;
pub use sim_base::c_api::quest_special_item::QuestSpecialItemPendingCallback;
pub use sim_base::c_api::quest_special_item::QuestSpecialItemRequestToken;

const CALLBACK_MODE_READY: u8 = 0;
const CALLBACK_MODE_UNREADY_REMOVAL: u8 = 1;
const CALLBACK_MODE_DESTROYED: u8 = 4;

pub fn process_host_cache_updates(sim: &mut SimState) {
    if !ACTIVE.uses_retail_model() {
        return;
    }
    let updates = std::mem::take(
        &mut sim
            .quest_log_entries
            .quest_special_item_inputs
            .host_cache_updates,
    );
    for update in updates {
        match update {
            QuestSpecialItemCacheUpdate::RecordArrived {
                quest_id,
                record,
                success,
            } => process_record_arrival(sim, quest_id, record, success),
            QuestSpecialItemCacheUpdate::RecordDestroyed { quest_id } => {
                process_record_destruction(sim, quest_id)
            }
        }
    }
}

fn process_record_arrival(
    sim: &mut SimState,
    quest_id: i32,
    record: QuestSpecialItemCacheRecord,
    success: bool,
) {
    let callbacks = {
        let inputs = &mut sim.quest_log_entries.quest_special_item_inputs;
        inputs.not_ready_cache_records.remove(&quest_id);
        inputs.cached_quest_records.insert(quest_id, record);
        inputs
            .pending_callbacks
            .get(&quest_id)
            .cloned()
            .unwrap_or_default()
    };
    invoke_pending_callbacks(sim, quest_id, &callbacks, CALLBACK_MODE_READY, success);
    sim.quest_log_entries
        .quest_special_item_inputs
        .pending_callbacks
        .remove(&quest_id);
}

fn process_record_destruction(sim: &mut SimState, quest_id: i32) {
    let (was_not_ready, callbacks) = {
        let inputs = &sim.quest_log_entries.quest_special_item_inputs;
        (
            inputs.not_ready_cache_records.contains(&quest_id),
            inputs
                .pending_callbacks
                .get(&quest_id)
                .cloned()
                .unwrap_or_default(),
        )
    };
    if was_not_ready {
        invoke_pending_callbacks(
            sim,
            quest_id,
            &callbacks,
            CALLBACK_MODE_UNREADY_REMOVAL,
            false,
        );
    }
    invoke_pending_callbacks(sim, quest_id, &callbacks, CALLBACK_MODE_DESTROYED, false);
    let inputs = &mut sim.quest_log_entries.quest_special_item_inputs;
    inputs.pending_callbacks.remove(&quest_id);
    inputs.not_ready_cache_records.remove(&quest_id);
    inputs.cached_quest_records.remove(&quest_id);
}

fn invoke_pending_callbacks(
    sim: &mut SimState,
    quest_id: i32,
    callbacks: &[QuestSpecialItemPendingCallback],
    mode: u8,
    success: bool,
) {
    for callback in callbacks {
        match callback.callback {
            QuestSpecialItemCallback::QuestRecordData => quest_record_data_callback(
                sim,
                quest_id,
                callback.token,
                &callback.extra_context,
                mode,
                success,
            ),
        }
    }
}

fn quest_record_data_callback(
    sim: &mut SimState,
    quest_id: i32,
    _token: QuestSpecialItemRequestToken,
    _extra_context: &[u8],
    mode: u8,
    success: bool,
) {
    if mode != CALLBACK_MODE_READY || !success {
        return;
    }
    sim.events.push_unique("QUEST_LOG_UPDATE");
    if sim
        .quest_log_entries
        .quest_special_item_inputs
        .autocomplete_notification_quest_ids
        .contains(&quest_id)
    {
        queue_quest_autocomplete(sim, quest_id);
    }
}

fn queue_quest_autocomplete(sim: &mut SimState, quest_id: i32) {
    // INFERRED (R88u.u3): the numeric event payload is the quest key.
    sim.events.push(Event {
        name: "QUEST_AUTOCOMPLETE".to_owned(),
        args: vec![EventArg::Number(f64::from(quest_id))],
    });
}
