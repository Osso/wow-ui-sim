//! Unit secret predicates of Retail, PTR and Forever applied to already-pushed returns.
//!
//! - `SecretWhenUnitIdentityRestricted`: returns are secret when any queried
//!   unit's identity is secret (`unit_identity_is_secret`).
//! - `SecretWhenUnitPossessionRestricted`: returns are secret while auras are
//!   secret (WM105 aura policy), except for `player`, `pet` and `vehicle`.
//! - `SecretWhenUnitNameIdentityRestricted`: identity rules, except a player
//!   unit queried during an active PvP match.
//!
//! Secret returns are host-wrapped for every caller, matching `UnitName`.

use crate::lua_api::methods::{borrow_state, table_get, table_set, val_to_string};
use rilua::table_security::{
    wrap_host_secret_bool, wrap_host_secret_number, wrap_host_secret_string,
};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

/// A secret number is plain for a caller that may read secrets.
pub(crate) fn number_for_caller(state: &mut LuaState, value: f64, secret: bool) -> Val {
    if secret && !rilua::table_security::can_access_secrets(state) {
        return wrap_host_secret_number(state, value);
    }
    Val::Num(value)
}

/// `SecretReturns`: the top `count` returns are secret for a caller that may not read secrets. The
/// client gives secrets to secure callers too; a plain value lets the simulator's own code and
/// tests calculate with it (`docs/specs/secret-returns.md`).
pub(crate) fn finish_secret_returns(state: &mut LuaState, count: u32) -> u32 {
    if hides_secrets(state) {
        wrap_returns(state, count);
    }
    count
}

fn hides_secrets(state: &LuaState) -> bool {
    cfg!(unit_secrecy_api) && !rilua::table_security::can_access_secrets(state)
}

/// `SecretWhenUnitHealthMaxRestricted`, for a caller that may not read secrets.
pub(crate) fn finish_health_max(state: &mut LuaState, unit: &str, count: u32) -> LuaResult<u32> {
    if hides_secrets(state) && unit_health_max_is_secret(state, unit)? {
        wrap_returns(state, count);
    }
    Ok(count)
}

/// `SecretWhenUnitPowerRestricted`, for a caller that may not read secrets.
pub(crate) fn finish_power(
    state: &mut LuaState,
    unit: &str,
    power_type: Option<i32>,
    count: u32,
) -> u32 {
    if hides_secrets(state) && unit_power_is_secret(state, unit, power_type) {
        wrap_returns(state, count);
    }
    count
}

/// `SecretWhenUnitPowerMaxRestricted`, for a caller that may not read secrets.
pub(crate) fn finish_power_max(
    state: &mut LuaState,
    unit: &str,
    power_type: Option<i32>,
    count: u32,
) -> LuaResult<u32> {
    if hides_secrets(state) && unit_power_max_is_secret(state, unit, power_type)? {
        wrap_returns(state, count);
    }
    Ok(count)
}

/// Public for a unit of the player whose identity is public.
pub(crate) fn unit_health_max_is_secret(state: &mut LuaState, unit: &str) -> LuaResult<bool> {
    if !super::super::unit_misc::unit_belongs_to_player(&*borrow_state(state)?, unit) {
        return Ok(true);
    }
    super::super::unit_misc::unit_identity_is_secret(state, unit)
}

/// Secret for every unit, also the player, that has a power of this type.
pub(crate) fn unit_power_is_secret(state: &LuaState, unit: &str, power_type: Option<i32>) -> bool {
    crate::lua_api::globals::utility_system_spell::usable_power_type(state, unit, power_type)
        .is_some_and(|power_type| !power_type_is_never_secret(power_type))
}

pub(crate) fn unit_power_max_is_secret(
    state: &mut LuaState,
    unit: &str,
    power_type: Option<i32>,
) -> LuaResult<bool> {
    let power_type = power_type.or_else(|| {
        crate::lua_api::globals::utility_system_spell::usable_power_type(state, unit, None)
    });
    if power_type.is_some_and(power_type_is_never_secret) {
        return Ok(false);
    }
    unit_health_max_is_secret(state, unit)
}

/// The rows of the client table `PowerType` with flag 0x10000 (Retail 70688, PTR 70668, Forever
/// 70707): `NEVER_SECRET` in `PowerTypeFlags.dbdf` of WoWDBDefs, and the client reads this bit for
/// the same class. No row of the three builds has `ALWAYS_SECRET`, 0x8000.
pub(crate) fn power_type_is_never_secret(power_type: i32) -> bool {
    const COMBO_POINTS: i32 = 4;
    // Runes, soul shards, holy power, chi, arcane charges, essence.
    const RETAIL_RESOURCES: [i32; 6] = [5, 7, 9, 12, 16, 19];
    power_type == COMBO_POINTS
        || (!cfg!(feature = "client-wowforever") && RETAIL_RESOURCES.contains(&power_type))
}

/// Wrap the top `count` returns when any of `units` has a secret identity.
pub(crate) fn finish_identity_restricted(
    state: &mut LuaState,
    units: &[&str],
    count: u32,
) -> LuaResult<u32> {
    if any_identity_secret(state, units)? {
        wrap_returns(state, count);
    }
    Ok(count)
}

/// Wrap the top `count` returns while the WM105 aura policy is active, except for units
/// under the player's direct control.
pub(crate) fn finish_possession_restricted(
    state: &mut LuaState,
    unit: &str,
    count: u32,
) -> LuaResult<u32> {
    let controlled = matches!(unit, "player" | "pet" | "vehicle");
    let policy_active = {
        let sim = borrow_state(state)?;
        crate::c_api::unit_aura_access::aura_secrecy_policy_active(&sim)
    };
    if !controlled && policy_active {
        wrap_returns(state, count);
    }
    Ok(count)
}

/// `UnitName` secrecy: identity rules minus players during an active PvP match.
/// INFERRED: "player" means the resolved GUID is a `Player-` GUID.
pub(crate) fn unit_name_identity_restricted(state: &mut LuaState, unit: &str) -> LuaResult<bool> {
    let secret = super::super::unit_misc::unit_identity_is_secret(state, unit)?;
    if !secret {
        return Ok(false);
    }
    let sim = borrow_state(state)?;
    let player_in_pvp = sim.pvp_match_active
        && super::super::unit_misc::existing_guid_for_unit(&sim, unit)
            .is_some_and(|guid| guid.starts_with("Player-"));
    Ok(!player_in_pvp)
}

fn any_identity_secret(state: &mut LuaState, units: &[&str]) -> LuaResult<bool> {
    for unit in units {
        if super::super::unit_misc::unit_identity_is_secret(state, unit)? {
            return Ok(true);
        }
    }
    Ok(false)
}

/// Replace each stack slot in place so every wrapper stays rooted.
fn wrap_returns(state: &mut LuaState, count: u32) {
    let first = state.top - count as usize;
    for slot in first..state.top {
        hide_result(state, slot);
    }
}

/// A number argument with `AllowedWhenTainted`, and whether it is secret. A result from a secret
/// number must be secret.
#[cfg(not(feature = "client-wrath"))]
pub(crate) fn inspect_number_argument(state: &LuaState, value: Val) -> Option<(f64, bool)> {
    if let Val::Num(number) = value {
        return Some((number, false));
    }
    let number = rilua::table_security::inspect_host_secret_number(state, value, Ok).ok()?;
    Some((number, true))
}

/// Make the value in a stack slot secret. Of a color, the result of a curve, the channels are.
pub(crate) fn hide_result(state: &mut LuaState, slot: usize) {
    let value = state.stack[slot];
    if !matches!(value, Val::Table(_)) {
        state.stack[slot] = secret_copy(state, value);
        return;
    }
    for channel in ["r", "g", "b", "a"] {
        let number = table_get(state, value, channel);
        let hidden = secret_copy(state, number);
        table_set(state, value, channel, hidden);
    }
}

/// Absent values (`nil`) stay absent; `MayReturnNothing` APIs keep their arity.
pub(crate) fn secret_copy(state: &mut LuaState, value: Val) -> Val {
    match value {
        Val::Bool(flag) => wrap_host_secret_bool(state, flag),
        Val::Num(number) => wrap_host_secret_number(state, number),
        Val::Str(_) => {
            let text = val_to_string(state, value).unwrap_or_default();
            wrap_host_secret_string(state, &text)
        }
        other => other,
    }
}
