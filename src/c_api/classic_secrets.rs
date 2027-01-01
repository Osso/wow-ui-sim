//! `C_Secrets` of Mists, Era and Anniversary.
//!
//! These clients have the queries, but the secret value system is off on them
//! (docs/specs/classic-secret-policy.md): no restriction makes a value secret, each spell and
//! power type is never secret, and any two unit tokens can be compared.

use super::ensure_namespace;
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

const NEVER_SECRET: f64 = 0.0;

const RESTRICTION_QUERIES: &[&str] = &[
    "HasSecretRestrictions",
    "ShouldActionCooldownBeSecret",
    "ShouldAurasBeSecret",
    "ShouldCooldownsBeSecret",
    "ShouldSpellAuraBeSecret",
    "ShouldSpellCooldownBeSecret",
    "ShouldTotemSlotBeSecret",
    "ShouldTotemSpellBeSecret",
    "ShouldUnitAuraIndexBeSecret",
    "ShouldUnitAuraInstanceBeSecret",
    "ShouldUnitAuraSlotBeSecret",
    "ShouldUnitComparisonBeSecret",
    "ShouldUnitHealthMaxBeSecret",
    "ShouldUnitIdentityBeSecret",
    "ShouldUnitPowerBeSecret",
    "ShouldUnitPowerMaxBeSecret",
    "ShouldUnitSpellCastBeSecret",
    "ShouldUnitSpellCastingBeSecret",
    "ShouldUnitStatsBeSecret",
    "ShouldUnitThreatStateBeSecret",
    "ShouldUnitThreatValuesBeSecret",
];

const SECRECY_QUERIES: &[&str] = &[
    "GetPowerTypeSecrecy",
    "GetSpellAuraSecrecy",
    "GetSpellCastSecrecy",
    "GetSpellCooldownSecrecy",
];

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    let namespace = ensure_namespace(state, "C_Secrets")?;
    for &name in RESTRICTION_QUERIES {
        table_set_rust_fn_static(state, namespace, name, is_restricted)?;
    }
    for &name in SECRECY_QUERIES {
        table_set_rust_fn_static(state, namespace, name, read_secrecy)?;
    }
    table_set_rust_fn_static(
        state,
        namespace,
        "CanCompareUnitTokens",
        can_compare_unit_tokens,
    )
}

fn is_restricted(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Bool(false));
    Ok(1)
}

fn read_secrecy(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Num(NEVER_SECRET));
    Ok(1)
}

fn can_compare_unit_tokens(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Bool(true));
    Ok(1)
}
