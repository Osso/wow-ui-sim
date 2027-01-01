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

use crate::lua_api::methods::borrow_state;
use crate::lua_api::state::SimState;
use crate::widget::Frame;
use rilua::table_security::wrap_secret;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};

/// The secrecy byte of the build, which is not zero on Retail, PTR and Forever (WM105 §2 and
/// answer 644). The classic clients have no secret auras.
pub const GENERATED_SECRECY_POLICY_ENABLED: bool = cfg!(modern_retail_api);

/// `AddOnRestrictionType` entries the aura gate reads (WM105 §1).
const AURA_RESTRICTION_TYPES: usize = 4;
/// `AddOnRestrictionState.Active` (WM105 §1); `Activating` is 1 and does not match.
const ACTIVE: u8 = 2;

/// WM105 §5: one rule shared by the aura gate, the S8 ContextuallySecret
/// classifier and the accessor publication class.
pub fn aura_secrecy_policy_active(sim: &SimState) -> bool {
    GENERATED_SECRECY_POLICY_ENABLED
        && sim.restricted_actions[..AURA_RESTRICTION_TYPES]
            .iter()
            .any(|&state| state == ACTIVE)
}

pub fn auras_restricted(state: &LuaState) -> LuaResult<bool> {
    let sim = borrow_state(state)?;
    Ok(aura_secrecy_policy_active(&sim))
}

/// `Enum.ScriptObjectAccessRestriction.DenyTaintedAccessWhenAurasAreSecret`.
pub(crate) const DENY_TAINTED_ACCESS_WHEN_AURAS_SECRET: u32 = 1;

/// Whether `frame`'s aura access restriction is in force right now.
pub fn aura_access_restriction_active(sim: &SimState, frame: &Frame) -> bool {
    aura_access_mask_active(sim, frame.access_restrictions)
}

pub fn aura_access_mask_active(sim: &SimState, mask: u32) -> bool {
    mask & DENY_TAINTED_ACCESS_WHEN_AURAS_SECRET != 0 && aura_secrecy_policy_active(sim)
}

/// Native script-object resolution: tainted code cannot reach an object whose
/// aura access restriction is in force, checked only for restricted objects
/// while auras are secret.
/// The text is the client's forbidden-object template, which names no addon
/// (S9 (e)); that this path uses it is best-guess.
#[inline]
pub fn ensure_script_object_accessible(state: &LuaState, id: u64) -> LuaResult<()> {
    let restricted = {
        let sim = borrow_state(state)?;
        aura_secrecy_policy_active(&sim)
            && sim
                .widgets
                .get(id)
                .is_some_and(|frame| aura_access_restriction_active(&sim, frame))
    };
    if !restricted || rilua::api::state_is_secure(state) {
        return Ok(());
    }
    Err(runtime_error(
        "Attempt to access forbidden object from code tainted by an AddOn",
    ))
}

/// `UNIT_AURA` update info while auras are secret. INFERRED: the unit token
/// stays public because it routes `RegisterUnitEvent` delivery.
pub(crate) fn unit_aura_event_payload(state: &mut LuaState, update_info: Val) -> LuaResult<Val> {
    if auras_restricted(state)? {
        return wrap_secret(state, update_info);
    }
    Ok(update_info)
}

/// Build the native full-update `UnitAuraUpdateInfo` from modelled state and
/// apply the live aura-secrecy publication policy.
pub fn full_update_payload(state: &mut LuaState, unit: &str) -> LuaResult<Val> {
    let update_info = crate::lua_api::globals::auras::full_update_info(state, unit);
    unit_aura_event_payload(state, update_info)
}

/// Build the native incremental-removal `UnitAuraUpdateInfo`.
pub fn removal_payload(state: &mut LuaState, instance_ids: &[i32]) -> LuaResult<Val> {
    let update_info = crate::lua_api::globals::auras::removal_info(state, instance_ids);
    unit_aura_event_payload(state, update_info)
}
