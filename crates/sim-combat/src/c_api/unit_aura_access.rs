//! Retail 12.1.0 aura-secret context.
//!
//! WM105 defines the gate in this order: an execution context, a recorded taint
//! source (a null source permits), the generated-secrecy-policy flag, and any
//! of restriction entries 0..3 (`Combat`, `Encounter`, `ChallengeMode`,
//! `PvPMatch`) exactly `Active`. `Map` and `Chat` are never read, and the gate
//! addresses the same six-entry array as `GetAddOnRestrictionState`.
//!
//! - `RequiresUnitAuraAccess` APIs raise
//!   `<ApiName>(): <aura report> Lua Taint: <source>` for a denied caller.
//! - Restricted AuraData uses the bounded WM61 S3 per-field publication policy.
//! - Spell-keyed (`RequiresNonSecretAura`) APIs stay callable; auras flagged
//!   never-secret by `C_Secrets.GetSpellAuraSecrecy` return plain data.
//! - `UNIT_AURA` update payloads are secret-wrapped while auras are secret.
//! - Script objects carrying `DenyTaintedAccessWhenAurasAreSecret` (Blizzard
//!   applies it to AuraButtons after `initializeFrame`, deferred to
//!   PLAYER_ENTERING_WORLD before login) are forbidden to tainted callers only
//!   while auras are secret; they become accessible again when auras do not.

use crate::lua_api::methods::table_get;
use crate::lua_api::methods::table_set;
use rilua::table_security::wrap_secret;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};
pub(crate) use sim_base::c_api::unit_aura_access::GENERATED_SECRECY_POLICY_ENABLED;
pub(crate) use sim_base::c_api::unit_aura_access::aura_secrecy_policy_active;
pub(crate) use sim_base::c_api::unit_aura_access::auras_restricted;
pub(crate) use sim_base::c_api::unit_aura_access::ensure_script_object_accessible;
#[cfg(feature = "client-wowforever")]
pub(crate) use sim_base::c_api::unit_aura_access::removal_payload;

/// Enforce `RequiresUnitAuraAccess` before argument parsing or lookup.
///
/// WM105: the accessor raises `<ApiName>(): <aura report> Lua Taint: <source>`.
/// The report is `Auras cannot be accessed when secret while tainted by
/// '<source>'`; the wrapper appends `Lua Taint: <source>` (or `No Lua Taint`
/// when no source is recorded, which permits and therefore never reaches here).
/// The suffix separator is best-guess, native UNKNOWN.
pub fn require_unit_aura_access(state: &LuaState, api_name: &str) -> LuaResult<()> {
    if !auras_restricted(state)? {
        return Ok(());
    }
    let Some(origin) = rilua::api::stack_taint_origin(state) else {
        return Ok(());
    };
    Err(runtime_error(format!(
        "{api_name}(): Auras cannot be accessed when secret while tainted by '{origin}' Lua Taint: {origin}"
    )))
}

/// Apply WM61 S3 field publication while preserving the outer table value.
pub(crate) fn finish_aura_data(state: &mut LuaState, aura_data: Val) -> LuaResult<Val> {
    if !GENERATED_SECRECY_POLICY_ENABLED || matches!(aura_data, Val::Nil) {
        return Ok(aura_data);
    }
    let secret = match table_get(state, aura_data, "spellId") {
        Val::Num(spell_id) => spell_keyed_aura_is_secret(state, spell_id as i32)?,
        _ => auras_restricted(state)?,
    };
    if !secret {
        return Ok(aura_data);
    }
    state.push(aura_data);
    let result = mark_aura_fields(state, aura_data);
    state.pop();
    result?;
    Ok(aura_data)
}

fn mark_aura_fields(state: &mut LuaState, aura_data: Val) -> LuaResult<()> {
    for field in [
        "auraInstanceID",
        "spellId",
        "icon",
        "applications",
        "name",
        "duration",
        "expirationTime",
        "sourceUnit",
        "dispelName",
        "isHelpful",
        "isHarmful",
        "points",
    ] {
        let value = table_get(state, aura_data, field);
        if !matches!(value, Val::Nil) {
            let secret = wrap_secret(state, value)?;
            table_set(state, aura_data, field, secret);
        }
    }
    Ok(())
}

/// `RequiresNonSecretAura`: never-secret spells stay plain for every caller.
/// INFERRED: other auras return nil to tainted callers and secret AuraData to
/// secure callers while auras are secret.
pub(crate) fn finish_spell_keyed_aura_data(
    state: &mut LuaState,
    spell_id: i32,
    aura_data: Val,
) -> LuaResult<Val> {
    if !spell_keyed_aura_is_secret(state, spell_id)? {
        return Ok(aura_data);
    }
    if !rilua::api::state_is_secure(state) {
        return Ok(Val::Nil);
    }
    finish_aura_data(state, aura_data)
}

/// WM61 S8 pre-lookup gate for the ID-based spell queries.
pub(crate) fn reject_spell_keyed_lookup(state: &LuaState, spell_id: u32) -> LuaResult<bool> {
    Ok(auras_restricted(state)?
        && !rilua::api::state_is_secure(state)
        && spell_keyed_aura_is_secret(state, spell_id as i32)?)
}

/// WM105 §5: the S8 `ContextuallySecret` outcome reads the same policy flag and
/// the same four restriction entries as the aura gate. `AlwaysSecret` is secret
/// for every caller; `NeverSecret` stays public.
#[cfg(modern_retail_api)]
pub(crate) fn spell_keyed_aura_is_secret(state: &LuaState, spell_id: i32) -> LuaResult<bool> {
    let Ok(spell_id) = u32::try_from(spell_id) else {
        return Ok(false);
    };
    Ok(match super::c_secrets::classify_aura_secrecy(spell_id) {
        super::c_secrets::NEVER_SECRET => false,
        super::c_secrets::ALWAYS_SECRET => true,
        _ => auras_restricted(state)?,
    })
}

#[cfg(not(modern_retail_api))]
pub(crate) fn spell_keyed_aura_is_secret(_state: &LuaState, _spell_id: i32) -> LuaResult<bool> {
    Ok(false)
}
