//! Shared character-service promotional-upgrade inputs.

use crate::c_api::helpers::ensure_namespace;
use crate::c_api::helpers::set_table_array;
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::globals::real::stdlib_arguments::coerce_number;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_table, table_set};
use crate::lua_bridge::{stack_val, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaError, LuaResult, RustFn, Val, runtime_error};

/// Host-supplied result of the native qualifying-promotion check.
#[derive(Debug, Default, Clone)]
pub struct SharedCharacterServicesState {
    pub has_free_promotional_upgrade: bool,
    /// Supplied upgrade inventory keyed by boost type (INFERRED from the original Glue consumer).
    pub upgrade_distributions: std::collections::BTreeMap<i32, u32>,
}

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    // Wrath has no such namespace.
    if ACTIVE == ClientProfile::Wrath {
        return Ok(());
    }
    let functions: [(&'static str, RustFn); 9] = [
        ("GetLastSeenCharacterUpgradePopup", last_seen_upgrade),
        ("GetLastSeenExpansionTrialPopup", last_seen_trial),
        ("SetCharacterUpgradePopupSeen", set_seen_upgrade),
        ("SetExpansionTrialPopupSeen", set_seen_trial),
        ("HasFreePromotionalUpgrade", has_free_promotional_upgrade),
        (
            "HasSeenFreePromotionalUpgradePopup",
            has_seen_free_promotional_upgrade_popup,
        ),
        ("SetPromotionalPopupSeen", set_promotional_popup_seen),
        ("IsPurchaseIDPendingUpgrade", is_purchase_id_pending_upgrade),
        ("QueryClassTrialBoostResult", query_class_trial_boost_result),
    ];
    let namespace = ensure_namespace(state, "C_SharedCharacterServices")?;
    for (name, function) in functions {
        table_set_rust_fn_static(state, namespace, name, function)?;
    }
    if ACTIVE.uses_retail_model() {
        table_set_rust_fn_static(
            state,
            namespace,
            "GetUpgradeDistributions",
            get_upgrade_distributions,
        )?;
    }
    Ok(())
}

/// The native function compares its stored shop purchase with that of the last call and does not
/// read its argument. The simulator has no shop purchase, so both are always equal: no result.
fn is_purchase_id_pending_upgrade(_state: &mut LuaState) -> LuaResult<u32> {
    Ok(0)
}

/// The native function sends an empty request. The simulator has no server that answers it.
fn query_class_trial_boost_result(_state: &mut LuaState) -> LuaResult<u32> {
    Ok(0)
}

// INFERRED: CharacterServices.lua:923–936 enumerates keys as boost types;
// Blizzard_ClassTrialSecure.lua:3–4 reads amount. No pinned declaration.
fn get_upgrade_distributions(state: &mut LuaState) -> LuaResult<u32> {
    let distributions = borrow_state(state)?
        .shared_character_services
        .upgrade_distributions
        .clone();
    let result = create_table(state);
    for (boost_type, amount) in distributions {
        let row = create_table(state);
        table_set(state, row, "amount", Val::Num(f64::from(amount)));
        set_table_array(state, result, i64::from(boost_type), row);
    }
    state.push(result);
    Ok(1)
}

fn has_free_promotional_upgrade(state: &mut LuaState) -> LuaResult<u32> {
    let available = borrow_state(state)?
        .shared_character_services
        .has_free_promotional_upgrade;
    state.push(Val::Bool(available));
    Ok(1)
}

fn has_seen_free_promotional_upgrade_popup(state: &mut LuaState) -> LuaResult<u32> {
    let seen = borrow_state(state)?
        .cvars
        .get_bool("seenAsiaCharacterUpgradePopup");
    state.push(Val::Bool(seen));
    Ok(1)
}

fn set_promotional_popup_seen(state: &mut LuaState) -> LuaResult<u32> {
    let Val::Bool(seen) = stack_val(state, 1) else {
        return Err(usage_error("SetPromotionalPopupSeen(seen)"));
    };
    borrow_state_mut(state)?.cvars.set(
        "seenAsiaCharacterUpgradePopup",
        if seen { "1" } else { "0" },
    );
    Ok(0)
}

fn usage_error(usage: &str) -> LuaError {
    runtime_error(format!("Usage: C_SharedCharacterServices.{usage}"))
}

// VERIFIED on Mists, Forever and Retail (answer 345, part 5): expansion IDs in two CVars, without
// a range check. INFERRED on Era and Anniversary.
const UPGRADE_POPUP: &str = "seenCharacterUpgradePopup";
const TRIAL_POPUP: &str = "seenExpansionTrialPopup";

fn read_seen(state: &mut LuaState, key: &str) -> LuaResult<u32> {
    let value = borrow_state(state)?
        .cvars
        .get(key)
        .and_then(|s| s.parse::<i32>().ok())
        .ok_or_else(|| runtime_error("invalid popup expansion CVar"))?;
    state.push(Val::Num(f64::from(value)));
    Ok(1)
}

fn write_seen(state: &mut LuaState, key: &str, usage: &str) -> LuaResult<u32> {
    let expansion = coerce_number(state, stack_val(state, 1)).ok_or_else(|| usage_error(usage))?;
    let expansion = expansion as i32;
    borrow_state_mut(state)?
        .cvars
        .set(key, &expansion.to_string());
    Ok(0)
}

fn last_seen_upgrade(state: &mut LuaState) -> LuaResult<u32> {
    read_seen(state, UPGRADE_POPUP)
}

fn last_seen_trial(state: &mut LuaState) -> LuaResult<u32> {
    read_seen(state, TRIAL_POPUP)
}

fn set_seen_upgrade(state: &mut LuaState) -> LuaResult<u32> {
    write_seen(
        state,
        UPGRADE_POPUP,
        "SetCharacterUpgradePopupSeen(expansionID)",
    )
}

fn set_seen_trial(state: &mut LuaState) -> LuaResult<u32> {
    write_seen(
        state,
        TRIAL_POPUP,
        "SetExpansionTrialPopupSeen(expansionID)",
    )
}
