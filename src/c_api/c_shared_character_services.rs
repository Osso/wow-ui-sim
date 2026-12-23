//! Shared character-service promotional-upgrade inputs.

use crate::c_api::helpers::ensure_namespace;
use crate::c_api::helpers::set_table_array;
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_table, table_set};
use crate::lua_bridge::{stack_val, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

/// Host-supplied result of the native qualifying-promotion check.
#[derive(Debug, Default, Clone)]
pub struct SharedCharacterServicesState {
    pub has_free_promotional_upgrade: bool,
    /// Supplied upgrade inventory keyed by boost type (INFERRED from the original Glue consumer).
    pub upgrade_distributions: std::collections::BTreeMap<i32, u32>,
}

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    // Forever keeps its temporary default; Wrath's store has no such query.
    // Mists, Era and Anniversary: `StoreFrame_CheckForFree` in Blizzard_StoreUISecure.lua.
    if matches!(ACTIVE, ClientProfile::WowForever | ClientProfile::Wrath) {
        return Ok(());
    }

    let namespace = ensure_namespace(state, "C_SharedCharacterServices")?;
    if ACTIVE == ClientProfile::Retail {
        register_retail(state, namespace)?;
    }
    table_set_rust_fn_static(
        state,
        namespace,
        "HasFreePromotionalUpgrade",
        has_free_promotional_upgrade,
    )?;
    table_set_rust_fn_static(
        state,
        namespace,
        "HasSeenFreePromotionalUpgradePopup",
        has_seen_free_promotional_upgrade_popup,
    )?;
    table_set_rust_fn_static(
        state,
        namespace,
        "SetPromotionalPopupSeen",
        set_promotional_popup_seen,
    )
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
        return Err(rilua::runtime_error("seen must be a boolean"));
    };
    borrow_state_mut(state)?.cvars.set(
        "seenAsiaCharacterUpgradePopup",
        if seen { "1" } else { "0" },
    );
    Ok(0)
}

fn register_retail(
    state: &mut LuaState,
    ns: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
) -> LuaResult<()> {
    for (name, function) in [
        (
            "GetUpgradeDistributions",
            get_upgrade_distributions as rilua::RustFn,
        ),
        ("GetLastSeenCharacterUpgradePopup", last_seen_upgrade),
        ("GetLastSeenExpansionTrialPopup", last_seen_trial),
        ("SetCharacterUpgradePopupSeen", set_seen_upgrade),
        ("SetExpansionTrialPopupSeen", set_seen_trial),
    ] {
        table_set_rust_fn_static(state, ns, name, function)?;
    }
    Ok(())
}

// VERIFIED R88h190 (Retail 70688): numeric expansion IDs and persistent CVar mappings.
const UPGRADE_POPUP: &str = "seenCharacterUpgradePopup";
const TRIAL_POPUP: &str = "seenExpansionTrialPopup";

fn read_seen(state: &mut LuaState, key: &str) -> LuaResult<u32> {
    let value = borrow_state(state)?
        .cvars
        .get(key)
        .and_then(|s| s.parse::<i32>().ok())
        .ok_or_else(|| rilua::runtime_error("invalid popup expansion CVar"))?;
    state.push(Val::Num(f64::from(value)));
    Ok(1)
}

fn write_seen(state: &mut LuaState, key: &str) -> LuaResult<u32> {
    use crate::lua_bridge::FromStack;
    let expansion = i32::from_stack(state, 1)?;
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
    write_seen(state, UPGRADE_POPUP)
}

fn set_seen_trial(state: &mut LuaState) -> LuaResult<u32> {
    write_seen(state, TRIAL_POPUP)
}
