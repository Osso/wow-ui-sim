//! Store public eligibility and observed visibility notifications, independent of catalog membership.

use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string};
use crate::lua_bridge::{FromStack, TableBuilder, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
pub use sim_base::c_api::store_public_eligibility::StoreVisibilityObservation;

pub fn register(state: &mut LuaState) -> LuaResult<()> {
    let namespace = super::ensure_namespace(state, "C_StorePublic")?;
    table_set_rust_fn_static(state, namespace, "EventStoreUISetShown", record_visibility)?;
    // Each pinned StorePublicUIDocumentation.lua declares this query:
    // Retail/PTR/Forever:11-24; Mists/Era/Anniversary:11-23. Wrath has no evidence.
    if !matches!(
        ACTIVE,
        ClientProfile::Retail
            | ClientProfile::Ptr
            | ClientProfile::WowForever
            | ClientProfile::Mists
            | ClientProfile::Era
            | ClientProfile::Anniversary
    ) {
        return Ok(());
    }
    table_set_rust_fn_static(
        state,
        namespace,
        "DoesGroupHavePurchaseableProducts",
        query_group_eligibility,
    )?;
    table_set_rust_fn_static(state, namespace, "IsEnabled", is_store_enabled)
}

// Both modern StorePublicUIDocumentation.lua:26–35 and the original inbound
// interface publish this notification when visibility changes. No UI is forced open here.
fn record_visibility(state: &mut LuaState) -> LuaResult<u32> {
    let shown = bool::from_stack(state, 1)?;
    let context_key = Option::<String>::from_stack(state, 2)?;
    borrow_state_mut(state)?.store_visibility = StoreVisibilityObservation { shown, context_key };
    Ok(0)
}

fn get_visibility_observation(state: &mut LuaState) -> LuaResult<u32> {
    let observation = borrow_state(state)?.store_visibility.clone();
    let context = observation
        .context_key
        .as_deref()
        .map(|key| create_string(state, key))
        .unwrap_or(Val::Nil);
    state.push(Val::Bool(observation.shown));
    state.push(context);
    Ok(2)
}

pub fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder.set_function("GetStoreVisibilityObservation", get_visibility_observation)
}

fn is_store_enabled(state: &mut LuaState) -> LuaResult<u32> {
    // INFERRED: the realm of a Classic client has the store on.
    if ACTIVE.is_classic() {
        state.push(Val::Bool(true));
        return Ok(1);
    }
    let enabled = borrow_state(state)?
        .cvars
        .get_server_mirrored_bool("bpayStoreEnable")
        .ok_or_else(|| {
            rilua::runtime_error(
                "missing-input: C_StorePublic.IsEnabled has no supplied bpayStoreEnable value",
            )
        })?;
    state.push(Val::Bool(enabled));
    Ok(1)
}

fn query_group_eligibility(state: &mut LuaState) -> LuaResult<u32> {
    let group_id = i32::from_stack(state, 1)?;
    let observation = borrow_state(state)?
        .store_public_eligibility
        .get(&group_id)
        .copied();
    let eligible = observation.ok_or_else(|| {
        rilua::runtime_error(format!(
            "missing-input: C_StorePublic.DoesGroupHavePurchaseableProducts groupID={group_id} has no supplied eligibility observation"
        ))
    })?;
    state.push(Val::Bool(eligible));
    Ok(1)
}
