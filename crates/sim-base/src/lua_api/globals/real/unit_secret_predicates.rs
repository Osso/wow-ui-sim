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
pub fn number_for_caller(state: &mut LuaState, value: f64, secret: bool) -> Val {
    if secret && !rilua::table_security::can_access_secrets(state) {
        return wrap_host_secret_number(state, value);
    }
    Val::Num(value)
}

/// `SecretReturns`: the top `count` returns are secret for a caller that may not read secrets. The
/// client gives secrets to secure callers too; a plain value lets the simulator's own code and
/// tests calculate with it (`docs/specs/secret-returns.md`).
pub fn finish_secret_returns(state: &mut LuaState, count: u32) -> u32 {
    if hides_secrets(state) {
        wrap_returns(state, count);
    }
    count
}

pub fn hides_secrets(state: &LuaState) -> bool {
    cfg!(unit_secrecy_api) && !rilua::table_security::can_access_secrets(state)
}

/// Wrap the top `count` returns when any of `units` has a secret identity.
pub fn finish_identity_restricted(
    state: &mut LuaState,
    units: &[&str],
    count: u32,
) -> LuaResult<u32> {
    if any_identity_secret(state, units)? {
        wrap_returns(state, count);
    }
    Ok(count)
}

/// `UnitName` secrecy: identity rules minus players during an active PvP match.
/// INFERRED: "player" means the resolved GUID is a `Player-` GUID.
pub fn unit_name_identity_restricted(state: &mut LuaState, unit: &str) -> LuaResult<bool> {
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
pub fn wrap_returns(state: &mut LuaState, count: u32) {
    let first = state.top - count as usize;
    for slot in first..state.top {
        hide_result(state, slot);
    }
}

/// A number argument with `AllowedWhenTainted`, and whether it is secret. A result from a secret
/// number must be secret.
#[cfg(not(feature = "client-wrath"))]
pub fn inspect_number_argument(state: &LuaState, value: Val) -> Option<(f64, bool)> {
    if let Val::Num(number) = value {
        return Some((number, false));
    }
    let number = rilua::table_security::inspect_host_secret_number(state, value, Ok).ok()?;
    Some((number, true))
}

/// Make the value in a stack slot secret. Of a color, the result of a curve, the channels are.
pub fn hide_result(state: &mut LuaState, slot: usize) {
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
pub fn secret_copy(state: &mut LuaState, value: Val) -> Val {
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
