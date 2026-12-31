//! Spell aura classification and explicit stat/cooldown output policies.

#[cfg(modern_retail_api)]
use super::ensure_namespace;
#[cfg(modern_retail_api)]
#[path = "secrets_queries.rs"]
mod queries;
#[cfg(modern_retail_api)]
use crate::lua_api::methods::borrow_state;
#[cfg(modern_retail_api)]
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

#[cfg(modern_retail_api)]
use sim_data_profile::spell_secrecy as attributes;

#[cfg(modern_retail_api)]
pub(crate) const NEVER_SECRET: i32 = 0;
#[cfg(modern_retail_api)]
pub(crate) const ALWAYS_SECRET: i32 = 1;
#[cfg(modern_retail_api)]
const CONTEXTUALLY_SECRET: i32 = 2;

#[cfg(modern_retail_api)]
pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    let namespace = ensure_namespace(state, "C_Secrets")?;
    queries::register(state, namespace)?;
    table_set_rust_fn_static(
        state,
        namespace,
        "GetSpellAuraSecrecy",
        get_spell_aura_secrecy,
    )
}

#[cfg(modern_retail_api)]
const SHOULD_UNIT_SPELL_CASTING_BE_SECRET_USAGE: &str =
    "Usage: local isSpellCastingSecret = C_Secrets.ShouldUnitSpellCastingBeSecret(unit)";

#[cfg(modern_retail_api)]
fn should_unit_spell_casting_be_secret(state: &mut LuaState) -> LuaResult<u32> {
    let unit = read_spell_casting_unit(state, 1)?;
    let own =
        crate::lua_api::globals::unit_misc::unit_belongs_to_player(&*borrow_state(state)?, &unit);
    state.push(Val::Bool(!own));
    Ok(1)
}

#[cfg(modern_retail_api)]
fn read_spell_casting_unit(state: &LuaState, position: i32) -> LuaResult<String> {
    let value =
        rilua::table_security::unwrap_secret(state, crate::lua_bridge::stack_val(state, position))?;
    match value {
        Val::Str(_) => crate::lua_api::methods::val_to_string(state, value),
        Val::Num(_) => Some(value.to_string()),
        _ => None,
    }
    .ok_or_else(|| rilua::runtime_error(SHOULD_UNIT_SPELL_CASTING_BE_SECRET_USAGE))
}

#[cfg(modern_retail_api)]
fn should_auras_be_secret(state: &mut LuaState) -> LuaResult<u32> {
    let restricted = super::unit_aura_access::auras_restricted(state)?;
    state.push(Val::Bool(restricted));
    Ok(1)
}

/// Push only a concrete Rust-computed stat result, never an arbitrary Lua value.
/// Host production preserves caller taint; profiles without this policy stay plain.
pub(crate) fn push_stat_number(state: &mut LuaState, number: f64) -> LuaResult<()> {
    #[cfg(modern_retail_api)]
    let restricted = borrow_state(state)?.unit_stats_restricted;
    #[cfg(modern_retail_api)]
    let value = if restricted {
        rilua::table_security::wrap_host_secret_number(state, number)
    } else {
        Val::Num(number)
    };
    #[cfg(not(modern_retail_api))]
    let value = Val::Num(number);
    state.push(value);
    Ok(())
}

#[cfg(modern_retail_api)]
fn should_unit_stats_be_secret(state: &mut LuaState) -> LuaResult<u32> {
    let restricted = borrow_state(state)?.unit_stats_restricted;
    state.push(Val::Bool(restricted));
    Ok(1)
}

#[cfg(modern_retail_api)]
fn get_spell_aura_secrecy(state: &mut LuaState) -> LuaResult<u32> {
    let Some(spell_id) = super::c_spell::resolve_spell_argument(state, 1) else {
        state.push(Val::Nil);
        return Ok(1);
    };
    let secrecy = classify_aura_secrecy(spell_id);
    state.push(Val::Num(f64::from(secrecy)));
    Ok(1)
}

#[cfg(modern_retail_api)]
pub(crate) fn classify_aura_secrecy(spell_id: u32) -> i32 {
    secrecy_level(
        spell_id,
        attributes::AURA_ALWAYS_SECRET,
        attributes::AURA_NEVER_SECRET,
    )
}

#[cfg(modern_retail_api)]
pub(crate) fn classify_cast_secrecy(spell_id: u32) -> i32 {
    secrecy_level(
        spell_id,
        attributes::CAST_ALWAYS_SECRET,
        attributes::CAST_NEVER_SECRET,
    )
}

#[cfg(modern_retail_api)]
pub(crate) fn classify_cooldown_secrecy(spell_id: u32) -> i32 {
    secrecy_level(
        spell_id,
        attributes::COOLDOWN_ALWAYS_SECRET,
        attributes::COOLDOWN_NEVER_SECRET,
    )
}

#[cfg(modern_retail_api)]
fn secrecy_level(spell_id: u32, always: u32, never: u32) -> i32 {
    let table = attributes::SPELL_SECRECY_FLAGS;
    let flags = table
        .binary_search_by_key(&spell_id, |&(id, _)| id)
        .map_or(0, |index| table[index].1);
    if flags & always != 0 {
        ALWAYS_SECRET
    } else if flags & never != 0 {
        NEVER_SECRET
    } else {
        CONTEXTUALLY_SECRET
    }
}
