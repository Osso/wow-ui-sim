//! State-backed paragon reputation queries.

use std::collections::HashSet;

use crate::client_profile::ACTIVE;
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, call_function_state, table_get_static, table_set_static,
};
use crate::lua_bridge::stack_val;
use rilua::table_security::{can_access_secrets, is_secret_value, unwrap_secret};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};

/// Mists fixture policy; native account-wide reputation behavior is unknown.
#[cfg(not(any(
    feature = "retail-12-1-5",
    feature = "client-wowforever",
    vanilla_client_api
)))]
pub(crate) fn fixture_account_wide_default() -> bool {
    crate::client_profile::ACTIVE != crate::client_profile::ClientProfile::Mists
}

/// Seeded paragon payload; presence in `SimState.faction_paragon` marks a faction
/// as paragon. Storage level is explicit state, not derived from reputation.
#[derive(Clone, Debug)]
pub struct FactionParagonInfo {
    pub current_value: i32,
    pub threshold: i32,
    pub reward_quest_id: i32,
    pub has_reward_pending: bool,
    pub too_low_level_for_paragon: bool,
    pub paragon_storage_level: i32,
}

fn read_allowed_argument(state: &LuaState, value: Val, usage: &str) -> LuaResult<Val> {
    if is_secret_value(state, value) && !can_access_secrets(state) {
        return Err(runtime_error(format!(
            "{usage}. Secret values are only allowed during untainted execution for this argument."
        )));
    }
    unwrap_secret(state, value)
}

pub(super) fn read_required_number(state: &mut LuaState, usage: &str) -> LuaResult<f64> {
    let value = read_allowed_argument(state, stack_val(state, 1), usage)?;
    if matches!(value, Val::Nil) {
        return Err(runtime_error(usage));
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
    number.ok_or_else(|| runtime_error(usage))
}

fn integer_table_value(state: &LuaState, table: Val, index: i32) -> Val {
    let Val::Table(table_ref) = table else {
        return Val::Nil;
    };
    state
        .gc
        .tables
        .get(table_ref)
        .map(|table| table.get_int(i64::from(index)))
        .unwrap_or(Val::Nil)
}

fn is_account_wide_reputation_in_rows(state: &mut LuaState, rows: Val, faction_id: i32) -> bool {
    let mut index = 1;
    loop {
        let row = integer_table_value(state, rows, index);
        if row == Val::Nil {
            return false;
        }
        let is_header = matches!(table_get_static(state, row, "isHeader"), Val::Bool(true));
        let row_id = table_get_static(state, row, "factionID");
        if !is_header && row_id == Val::Num(f64::from(faction_id)) {
            return matches!(
                table_get_static(state, row, "isAccountWide"),
                Val::Bool(true)
            );
        }
        index += 1;
    }
}

// VERIFIED (Retail 12.1.5.70688, R88f.A.74): factionID is a required signed-i32
// input; classification reads the Faction row directly and missing rows return false.
pub(crate) fn is_account_wide_reputation(state: &mut LuaState) -> LuaResult<u32> {
    const USAGE: &str =
        "Usage: local isAccountWide = C_Reputation.IsAccountWideReputation(factionID)";
    let number = read_required_number(state, USAGE)?;
    if number < f64::from(i32::MIN) || number > f64::from(i32::MAX) {
        return Err(runtime_error(format!(
            "outside of expected range {} to {}",
            i32::MIN,
            i32::MAX
        )));
    }
    if !number.is_finite() {
        return Err(runtime_error(USAGE));
    }

    let is_account_wide = if super::reputation_model::active() {
        borrow_state(state)?
            .reputation
            .faction(number as i32)
            .is_some_and(|row| row.is_account_wide)
    } else if cfg!(vanilla_client_api) {
        // INFERRED: the Vanilla clients have no account-wide reputation.
        false
    } else {
        let root = table_get_static(state, Val::Table(state.global), "__wow_reputation_state");
        let rows = table_get_static(state, root, "factions");
        is_account_wide_reputation_in_rows(state, rows, number as i32)
    };
    state.push(Val::Bool(is_account_wide));
    Ok(1)
}

// VERIFIED (R88f.A.80-A.81): the API index is one-based; native subtracts one
// before signed-integer truncation. The seeded Lua list remains one-based.
pub(super) fn read_faction_sort_index(state: &mut LuaState, usage: &str) -> LuaResult<Option<i32>> {
    let index = read_required_number(state, usage)?;
    if index < 0.0 || index > f64::from(u32::MAX) {
        return Err(runtime_error(format!(
            "outside of expected range 0 to {}",
            u32::MAX
        )));
    }
    if !index.is_finite() {
        return Err(runtime_error(usage));
    }

    let internal_index = (index - 1.0).trunc();
    if internal_index < 0.0 || internal_index > f64::from(i32::MAX) {
        return Ok(None);
    }
    Ok(Some(internal_index as i32))
}

// VERIFIED (R, F) Q7 CORRECTED: Lua 0 is not rejected; the reader
// subtracts 1 unconditionally, so 0 becomes an out-of-range sentinel
// (None here). Writers map that to clear-selection, unwatch, or no-op.
// Errors remain for absent, non-numeric, negative, >u32::MAX, non-finite,
// and secret values. Getters keep the permissive reader above.
pub(super) fn read_faction_sort_index_writer(
    state: &mut LuaState,
    usage: &str,
) -> LuaResult<Option<i32>> {
    let index = read_required_number(state, usage)?;
    if index < 0.0 || index > f64::from(u32::MAX) {
        return Err(runtime_error(format!(
            "outside of expected range 0 to {}",
            u32::MAX
        )));
    }
    if !index.is_finite() {
        return Err(runtime_error(usage));
    }
    let internal_index = (index - 1.0).trunc();
    if internal_index < 0.0 || internal_index > f64::from(i32::MAX) {
        return Ok(None);
    }
    Ok(Some(internal_index as i32))
}

fn reputation_faction_at_index(state: &mut LuaState, index: i32) -> Val {
    let Some(row_index) = index.checked_add(1) else {
        return Val::Nil;
    };
    let global = Val::Table(state.global);
    let reputation_state = table_get_static(state, global, "__wow_reputation_state");
    let rows = table_get_static(state, reputation_state, "factions");
    integer_table_value(state, rows, row_index)
}

// INFERRED (R88f.A.80-A.81): reputationIndex is the scenario row's
// representation of the adjacent-build ReputationIndex field.
fn has_valid_activity_reputation_index(state: &mut LuaState, row: Val) -> bool {
    let Val::Num(index) = table_get_static(state, row, "reputationIndex") else {
        return false;
    };
    index.is_finite() && index.fract() == 0.0 && (0.0..=999.0).contains(&index)
}

// INFERRED fixture input: isInactive records the status marker. Native refresh
// and packet submission are not modeled in this seeded-state surface.
pub(crate) fn is_faction_active(state: &mut LuaState) -> LuaResult<u32> {
    const USAGE: &str = "Usage: local isActive = C_Reputation.IsFactionActive(factionSortIndex)";
    let index = read_faction_sort_index(state, USAGE)?;
    if super::reputation_model::active() {
        let active = host_faction_active(state, index)?;
        state.push(Val::Bool(active));
        return Ok(1);
    }
    let row = index
        .map(|index| reputation_faction_at_index(state, index))
        .unwrap_or(Val::Nil);
    let active = if row == Val::Nil || !has_valid_activity_reputation_index(state, row) {
        true
    } else {
        !matches!(table_get_static(state, row, "isInactive"), Val::Bool(true))
    };
    state.push(Val::Bool(active));
    Ok(1)
}

// INFERRED fixture input: canSetInactive and isInactive select the modeled
// local status row; native network submission remains unknown.
pub(crate) fn set_faction_active(state: &mut LuaState) -> LuaResult<u32> {
    const USAGE: &str = "Usage: C_Reputation.SetFactionActive(factionSortIndex, setActive)";
    let index = read_faction_sort_index(state, USAGE)?;
    let active_value = read_allowed_argument(state, stack_val(state, 2), USAGE)?;
    if matches!(active_value, Val::Nil) {
        return Err(runtime_error(USAGE));
    }
    let set_active = !matches!(active_value, Val::Bool(false));
    let Some(index) = index else {
        return Ok(0);
    };
    if super::reputation_model::active() {
        return set_host_faction_activity(state, index, set_active);
    }
    set_legacy_faction_activity(state, index, set_active)
}

fn set_legacy_faction_activity(
    state: &mut LuaState,
    index: i32,
    set_active: bool,
) -> LuaResult<u32> {
    let row = reputation_faction_at_index(state, index);
    let faction_id = table_get_static(state, row, "factionID");
    let can_set_inactive = matches!(
        table_get_static(state, row, "canSetInactive"),
        Val::Bool(true)
    );
    if row == Val::Nil
        || !matches!(faction_id, Val::Num(id) if id != 0.0)
        || !can_set_inactive
        || !has_valid_activity_reputation_index(state, row)
    {
        return Ok(0);
    }
    table_set_static(state, row, "isInactive", Val::Bool(!set_active));
    Ok(0)
}

// VERIFIED (R, F) Q6: a missing or non-bool argument raises a Lua error.
// INFERRED (PTR): identical handler. Other profiles keep the seeded
// truthiness behavior.
pub(crate) fn set_legacy_reputations_shown(state: &mut LuaState) -> LuaResult<u32> {
    const USAGE: &str = "Usage: C_Reputation.SetLegacyReputationsShown(showLegacyReputations)";
    let value = read_allowed_argument(state, stack_val(state, 1), USAGE)?;
    if matches!(value, Val::Nil) {
        return Err(runtime_error(USAGE));
    }

    let show_legacy = match value {
        Val::Bool(show) => show,
        _ if super::reputation_model::active() => return Err(runtime_error(USAGE)),
        _ => true,
    };
    if super::reputation_model::active() {
        borrow_state_mut(state)?.reputation.show_legacy = show_legacy;
        return Ok(0);
    }
    let global = Val::Table(state.global);
    let reputation_state = table_get_static(state, global, "__wow_reputation_state");
    table_set_static(
        state,
        reputation_state,
        "showLegacy",
        Val::Bool(show_legacy),
    );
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
        return Err(runtime_error(USAGE));
    }

    let sort_type = number as i32;
    if !matches!(sort_type, 0..=2) {
        return Err(runtime_error(USAGE));
    }

    if super::reputation_model::active() {
        borrow_state_mut(state)?.reputation.sort_type = sort_type;
        return Ok(0);
    }
    set_legacy_sort_type(state, sort_type);
    Ok(0)
}

fn set_legacy_sort_type(state: &mut LuaState, sort_type: i32) {
    let global = Val::Table(state.global);
    let reputation_state = table_get_static(state, global, "__wow_reputation_state");
    table_set_static(
        state,
        reputation_state,
        "sortType",
        Val::Num(f64::from(sort_type)),
    );
}

/// INFERRED: IDs with a supplied reward already identify paragon factions.
/// A catalog record may also exist without player reward data. Qualification
/// is the observed result of the player progress check, not a reward flag.
#[derive(Debug, Default)]
pub struct ParagonState {
    pub catalog: HashSet<i64>,
    pub qualified: HashSet<i64>,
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
