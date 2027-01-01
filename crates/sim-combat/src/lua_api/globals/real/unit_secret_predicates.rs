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

use crate::lua_api::methods::borrow_state;
use rilua::LuaResult;
use rilua::vm::state::LuaState;
pub(crate) use sim_base::lua_api::globals::real::unit_secret_predicates::finish_identity_restricted;
pub(crate) use sim_base::lua_api::globals::real::unit_secret_predicates::finish_secret_returns;
pub(crate) use sim_base::lua_api::globals::real::unit_secret_predicates::hide_result;
use sim_base::lua_api::globals::real::unit_secret_predicates::hides_secrets;
pub(crate) use sim_base::lua_api::globals::real::unit_secret_predicates::secret_copy;
use sim_base::lua_api::globals::real::unit_secret_predicates::wrap_returns;

/// `SecretWhenUnitHealthMaxRestricted`, for a caller that may not read secrets.
pub(crate) fn finish_health_max(state: &mut LuaState, unit: &str, count: u32) -> LuaResult<u32> {
    if hides_secrets(state) && unit_health_max_is_secret(state, unit)? {
        wrap_returns(state, count);
    }
    Ok(count)
}

/// `SecretWhenUnitPowerRestricted`, for a caller that may not read secrets.
pub fn finish_power(state: &mut LuaState, unit: &str, power_type: Option<i32>, count: u32) -> u32 {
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

/// Wrap the top `count` returns while the WM105 aura policy is active, except for units
/// under the player's direct control.
pub fn finish_possession_restricted(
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
