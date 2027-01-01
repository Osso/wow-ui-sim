//! R88q host-supplied VAS state. No fabricated server records or automatic responses.
use crate::lua_api::WowLuaEnv;
use rilua::Val;
pub use sim_base::c_api::store_glue_model::RestrictedExecution;
pub use sim_base::c_api::store_glue_model::StoreCallbacks;
pub use sim_base::c_api::store_glue_model::StoreGlueState;
pub use sim_base::c_api::store_glue_model::StoreGuid;
pub use sim_base::c_api::store_glue_model::StoreRequest;
pub use sim_base::c_api::store_glue_model::VasPurchaseRecord;
pub use sim_base::c_api::store_glue_model::VasQueueCharacter;
pub use sim_social::c_api::store_glue_model::CompletionInput;

pub fn receive_completion(env: &WowLuaEnv, input: CompletionInput) -> crate::Result<()> {
    if !super::c_store_glue::enabled() {
        return Ok(());
    }
    let notify = {
        let mut sim = env.state().borrow_mut();
        let store = &mut sim.store_glue;
        if input.first != 0 && input.second == 0 && input.first_flag && !input.second_flag {
            store.vas_product_ready = true;
        }
        store.completion_data = input.data;
        store.callbacks.purchase_complete
    };
    if notify {
        env.fire_event_with_args("STORE_VAS_PURCHASE_COMPLETE", &[])?;
    }
    Ok(())
}

pub fn receive_queue_response(
    env: &WowLuaEnv,
    correlation: &[u8],
    value: i32,
) -> crate::Result<()> {
    if !super::c_store_glue::enabled() {
        return Ok(());
    }
    let guid = {
        let sim = env.state().borrow();
        let store = &sim.store_glue;
        if !store.callbacks.queue_status {
            return Ok(());
        }
        store
            .queue_characters
            .iter()
            .find(|row| row.correlation == correlation)
            .map(|row| row.guid.clone())
    };
    let Some(guid) = guid else { return Ok(()) };
    let guid = if guid.is_empty() {
        Val::Nil
    } else {
        env.lua_string(&guid)
    };
    env.fire_event_with_args(
        "VAS_CHARACTER_QUEUE_STATUS_UPDATE",
        &[guid, Val::Num(f64::from(value))],
    )
}

/// VERIFIED R88w.w3: full replacement emits one zero-payload notification.
pub fn receive_bulk(
    env: &WowLuaEnv,
    records: Vec<(StoreGuid, VasPurchaseRecord)>,
) -> crate::Result<()> {
    if !super::c_store_glue::enabled() {
        return Ok(());
    }
    let notify = {
        let mut sim = env.state().borrow_mut();
        sim.store_glue.replace_records(records);
        sim.store_glue.callbacks.state_changed
    };
    if notify {
        env.fire_event_with_args("VAS_CHARACTER_STATE_CHANGED", &[])?;
    }
    Ok(())
}

/// VERIFIED state0/1 clear-first, removal, then state-change notification.
/// VERIFIED R88w.w4: this state0/1 path copies a nonempty, first-nonzero list.
/// R88w.w1/w4: gated zero-payload error notification precedes record search/removal.
pub fn receive_removal(env: &WowLuaEnv, guid: &str, errors: Vec<i32>) -> crate::Result<()> {
    if !super::c_store_glue::enabled() {
        return Ok(());
    }
    let notify = {
        let mut sim = env.state().borrow_mut();
        sim.store_glue.purchase_errors = Vec::new();
        if errors.first().is_some_and(|value| *value != 0) {
            sim.store_glue.purchase_errors = errors;
            sim.store_glue.callbacks.purchase_error
        } else {
            false
        }
    };
    if notify {
        env.fire_event_with_args("STORE_VAS_PURCHASE_ERROR", &[])?;
    }
    remove_purchase_record(env, guid)
}

fn remove_purchase_record(env: &WowLuaEnv, guid: &str) -> crate::Result<()> {
    let notify = {
        let mut sim = env.state().borrow_mut();
        let removed = sim.store_glue.remove_record(guid);
        removed && sim.store_glue.callbacks.state_changed
    };
    if notify {
        env.fire_event_with_args("VAS_CHARACTER_STATE_CHANGED", &[])?;
    }
    Ok(())
}

/// UNKNOWN service-mode predicate supplied explicitly; absent predicate means no update.
pub fn receive_service_update(
    env: &WowLuaEnv,
    guid: StoreGuid,
    record: VasPurchaseRecord,
    permitted: Option<bool>,
) -> crate::Result<()> {
    if !super::c_store_glue::enabled() {
        return Ok(());
    }
    env.state().borrow_mut().store_glue.purchase_errors = Vec::new();
    if permitted != Some(true) || record.state <= 1 {
        return Ok(());
    }
    let notify = {
        let mut sim = env.state().borrow_mut();
        let stored = sim.store_glue.insert_record(guid, record);
        stored && sim.store_glue.callbacks.state_changed
    };
    if notify {
        env.fire_event_with_args("VAS_CHARACTER_STATE_CHANGED", &[])?;
    }
    Ok(())
}
