//! Rilua A_Admin handlers — Vault.
//!
//! Extracted from rilua_admin_world.rs per the 750-line file cap and to keep
//! each sub-module focused on a single concern. The parent entry
//! point in admin.rs imports these as pub(super) and weaves
//! them into the A_Admin TableBuilder chain.

use crate::lua_api::methods::borrow_state_mut;
use crate::lua_bridge::FromStack;
use rilua::LuaResult;
use rilua::vm::state::LuaState;

// ── Vault ─────────────────────────────────────────────────────────────────────

pub(super) fn set_vault_activity(state: &mut LuaState) -> LuaResult<u32> {
    let mut activity = read_activity(state)?;
    let mut st = borrow_state_mut(state)?;
    if let Some(existing) = st
        .world
        .great_vault_activities
        .iter_mut()
        .find(|a| a.activity_type == activity.activity_type && a.index == activity.index)
    {
        if activity.id == 0 {
            activity.id = existing.id;
        }
        if activity.activity_tier_id == 0 {
            activity.activity_tier_id = existing.activity_tier_id;
        }
        activity.rewards = std::mem::take(&mut existing.rewards);
        *existing = activity;
    } else {
        st.world.great_vault_activities.push(activity);
    }
    Ok(0)
}

fn read_activity(state: &LuaState) -> LuaResult<crate::lua_api::state::GreatVaultActivity> {
    Ok(crate::lua_api::state::GreatVaultActivity {
        activity_type: i32::from_stack(state, 1)?,
        index: i32::from_stack(state, 2)?,
        threshold: i32::from_stack(state, 3)?,
        progress: i32::from_stack(state, 4)?,
        level: i32::from_stack(state, 5)?,
        activity_tier_id: Option::<u32>::from_stack(state, 6)?.unwrap_or_default(),
        id: Option::<u32>::from_stack(state, 7)?.unwrap_or_default(),
        raid_string: Option::<String>::from_stack(state, 8)?,
        rewards: Vec::new(),
    })
}

pub(super) fn set_vault_rewards(state: &mut LuaState) -> LuaResult<u32> {
    let has = bool::from_stack(state, 1)?;
    let can_claim = Option::<bool>::from_stack(state, 2)?;
    let mut st = borrow_state_mut(state)?;
    st.world.great_vault_has_rewards = has;
    st.world.great_vault_can_claim = can_claim.unwrap_or(has);
    Ok(0)
}

pub(super) fn clear_vault(state: &mut LuaState) -> LuaResult<u32> {
    let mut st = borrow_state_mut(state)?;
    st.world.great_vault_activities.clear();
    st.world.great_vault_has_rewards = false;
    st.world.great_vault_can_claim = false;
    Ok(0)
}
