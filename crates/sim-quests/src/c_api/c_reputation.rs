use super::number_argument::{NumberKind, read_usage_number};
use crate::client_profile::ACTIVE;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, call_function_state};
use crate::lua_bridge::stack_val;
use rilua::table_security::{can_access_secrets, is_secret_value, unwrap_secret};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};
use sim_base::lua_api::globals::real::usage_errors::usage_error;

fn read_allowed_argument(state: &LuaState, index: i32, usage: &str) -> LuaResult<Val> {
    let value = stack_val(state, index);
    if is_secret_value(state, value) && !can_access_secrets(state) {
        return Err(usage_error(
            state,
            index,
            &format!(
                "{usage}. Secret values are only allowed during untainted execution for this argument."
            ),
        ));
    }
    unwrap_secret(state, value)
}

fn read_required_number(state: &mut LuaState, usage: &str) -> LuaResult<f64> {
    let value = read_allowed_argument(state, 1, usage)?;
    if matches!(value, Val::Nil) {
        return Err(usage_error(state, 1, usage));
    }

    let number = match value {
        Val::Num(number) => Some(number),
        Val::Str(_) => {
            let tonumber = crate::c_api::global_val(state, "tonumber");
            match call_function_state(state, tonumber, &[value])? {
                Val::Num(number) => Some(number),
                _ => None,
            }
        }
        _ => None,
    };
    number.ok_or_else(|| usage_error(state, 1, usage))
}

// VERIFIED (Retail 12.1.5.70688, R88f.A.74): factionID is a required signed-i32
// input; classification reads the Faction row directly and missing rows return false.
pub(crate) fn is_account_wide_reputation(state: &mut LuaState) -> LuaResult<u32> {
    const USAGE: &str =
        "Usage: local isAccountWide = C_Reputation.IsAccountWideReputation(factionID)";
    let id = super::reputation_model::required_id(state, USAGE)?;

    // INFERRED: Era and Anniversary have no account-wide reputation; their model stays empty.
    let is_account_wide = borrow_state(state)?
        .reputation
        .faction(id)
        .is_some_and(|row| row.is_account_wide);
    state.push(Val::Bool(is_account_wide));
    Ok(1)
}

// VERIFIED (R88f.A.80-A.81; R, F Q7 CORRECTED): the API index is one-based. The reader subtracts
// one before the truncation and does not reject 0: 0 is no row here. Writers map that to
// clear-selection, unwatch, or no-op.
pub(super) fn read_faction_sort_index(state: &LuaState, usage: &str) -> LuaResult<Option<i32>> {
    let index = read_usage_number(state, 1, NumberKind::Uint32, usage)?;
    let internal_index = (index - 1.0).trunc();
    if internal_index < 0.0 || internal_index > f64::from(i32::MAX) {
        return Ok(None);
    }
    Ok(Some(internal_index as i32))
}

// INFERRED host input: `is_inactive` records the status marker. Native packet
// submission is not modeled.
pub(crate) fn is_faction_active(state: &mut LuaState) -> LuaResult<u32> {
    const USAGE: &str = "Usage: local isActive = C_Reputation.IsFactionActive(factionSortIndex)";
    let index = read_faction_sort_index(state, USAGE)?;
    let active = host_faction_active(state, index)?;
    state.push(Val::Bool(active));
    Ok(1)
}

// INFERRED fixture input: canSetInactive and isInactive select the modeled
// local status row; native network submission remains unknown.
pub(crate) fn set_faction_active(state: &mut LuaState) -> LuaResult<u32> {
    const USAGE: &str = "Usage: C_Reputation.SetFactionActive(factionSortIndex, setActive)";
    let index = read_faction_sort_index(state, USAGE)?;
    let active_value = read_allowed_argument(state, 2, USAGE)?;
    if matches!(active_value, Val::Nil) {
        return Err(usage_error(state, 2, USAGE));
    }
    let set_active = !matches!(active_value, Val::Bool(false));
    let Some(index) = index else {
        return Ok(0);
    };
    set_host_faction_activity(state, index, set_active)
}

// VERIFIED (R, F) Q6: a missing or non-bool argument raises a Lua error.
// INFERRED (PTR): identical handler.
pub(crate) fn set_legacy_reputations_shown(state: &mut LuaState) -> LuaResult<u32> {
    const USAGE: &str = "Usage: C_Reputation.SetLegacyReputationsShown(showLegacyReputations)";
    let value = read_allowed_argument(state, 1, USAGE)?;
    let Val::Bool(show_legacy) = value else {
        return Err(usage_error(state, 1, USAGE));
    };
    borrow_state_mut(state)?.reputation.show_legacy = show_legacy;
    Ok(0)
}

// VERIFIED (Retail 12.1.5.70688, R88f.A.70): the setter accepts signed-i32
// conversions but stores only ReputationSortType values 0, 1, and 2.
pub(crate) fn set_reputation_sort_type(state: &mut LuaState) -> LuaResult<u32> {
    const USAGE: &str = "Usage: C_Reputation.SetReputationSortType(sortType)";
    let number = read_required_number(state, USAGE)?;
    if number < f64::from(i32::MIN) || number > f64::from(i32::MAX) {
        return Err(runtime_error(format!(
            "integer overflow attempting to store {number:.6}"
        )));
    }
    if !number.is_finite() {
        return Err(usage_error(state, 1, USAGE));
    }

    let sort_type = number as i32;
    if !matches!(sort_type, 0..=2) {
        return Err(usage_error(state, 1, USAGE));
    }

    borrow_state_mut(state)?.reputation.sort_type = sort_type;
    Ok(0)
}

fn legacy_query_id(state: &mut LuaState) -> Option<i64> {
    match stack_val(state, 1) {
        Val::Num(id) => Some(i64::from(id as i32)),
        _ => None,
    }
}

#[cfg(modern_retail_api)]
fn query_id(state: &mut LuaState, usage: &str) -> LuaResult<Option<i64>> {
    if ACTIVE.shares_retail_12_api() {
        let id = super::reputation_model::required_id(state, usage)?;
        return Ok((id != 0).then_some(i64::from(id)));
    }
    Ok(legacy_query_id(state))
}

#[cfg(not(modern_retail_api))]
fn query_id(state: &mut LuaState) -> LuaResult<Option<i64>> {
    Ok(legacy_query_id(state))
}

pub(crate) fn is_faction_paragon(state: &mut LuaState) -> LuaResult<u32> {
    #[cfg(modern_retail_api)]
    let id = query_id(state, "Usage: C_Reputation.IsFactionParagon(factionID)")?;
    #[cfg(not(modern_retail_api))]
    let id = query_id(state)?;
    let found = {
        let sim = borrow_state(state)?;
        id.is_some_and(|id| {
            sim.faction_paragon.contains_key(&id)
                || (ACTIVE.shares_retail_12_api() && sim.reputation.paragon.catalog.contains(&id))
        })
    };
    state.push(Val::Bool(found));
    Ok(1)
}

pub(crate) fn is_faction_paragon_for_current_player(state: &mut LuaState) -> LuaResult<u32> {
    #[cfg(modern_retail_api)]
    let id = query_id(
        state,
        "Usage: C_Reputation.IsFactionParagonForCurrentPlayer(factionID)",
    )?;
    #[cfg(not(modern_retail_api))]
    let id = query_id(state)?;
    let qualified = {
        let sim = borrow_state(state)?;
        if ACTIVE.shares_retail_12_api() {
            id.is_some_and(|id| sim.reputation.paragon.qualified.contains(&id))
        } else {
            id.and_then(|id| sim.faction_paragon.get(&id))
                .is_some_and(|info| !info.too_low_level_for_paragon)
        }
    };
    state.push(Val::Bool(qualified));
    Ok(1)
}

pub(crate) fn is_major_faction(state: &mut LuaState) -> LuaResult<u32> {
    #[cfg(modern_retail_api)]
    let id = query_id(state, "Usage: C_Reputation.IsMajorFaction(factionID)")?;
    #[cfg(not(modern_retail_api))]
    let id = query_id(state)?;
    let major = {
        let sim = borrow_state(state)?;
        id.is_some_and(|id| sim.major_factions.contains_key(&id))
    };
    state.push(Val::Bool(major));
    Ok(1)
}

pub(crate) fn get_faction_paragon_info(state: &mut LuaState) -> LuaResult<u32> {
    #[cfg(modern_retail_api)]
    let id = query_id(
        state,
        "Usage: C_Reputation.GetFactionParagonInfo(factionID)",
    )?;
    #[cfg(not(modern_retail_api))]
    let id = query_id(state)?;
    let Some(id) = id else {
        return Ok(0);
    };
    let Some(info) = borrow_state(state)?.faction_paragon.get(&id).cloned() else {
        return Ok(0);
    };
    state.push(Val::Num(info.current_value as f64));
    state.push(Val::Num(info.threshold as f64));
    state.push(Val::Num(info.reward_quest_id as f64));
    state.push(Val::Bool(info.has_reward_pending));
    state.push(Val::Bool(info.too_low_level_for_paragon));
    if ACTIVE.shares_retail_12_api() {
        state.push(Val::Num(info.paragon_storage_level as f64));
        Ok(6)
    } else {
        Ok(5)
    }
}

fn host_faction_active(state: &LuaState, index: Option<i32>) -> LuaResult<bool> {
    let sim = borrow_state(state)?;
    let model = &sim.reputation;
    Ok(index
        .and_then(|index| model.position(index))
        .map(|i| &model.factions[i])
        .is_none_or(|row| !row.reputation_index.is_some_and(|i| i <= 999) || !row.is_inactive))
}

fn set_host_faction_activity(state: &mut LuaState, index: i32, active: bool) -> LuaResult<u32> {
    let changed = {
        let mut sim = borrow_state_mut(state)?;
        let model = &mut sim.reputation;
        if let Some(i) = model.position(index) {
            let row = &mut model.factions[i];
            if row.faction_id != 0
                && row.can_set_inactive
                && row.reputation_index.is_some_and(|i| i <= 999)
                && row.is_inactive == active
            {
                row.is_inactive = !active;
                true
            } else {
                false
            }
        } else {
            false
        }
    };
    super::reputation_model::notify_faction_change(state, changed);
    Ok(0)
}
