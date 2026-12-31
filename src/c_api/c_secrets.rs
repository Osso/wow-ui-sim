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
use sim_data_profile::spell_aura_secrecy as attributes;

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
    let should_be_secret = {
        let sim = crate::lua_api::methods::borrow_state(state)?;
        match crate::lua_api::globals::unit_misc::existing_guid_for_unit(&sim, &unit) {
            None => true,
            Some(unit_guid) => {
                let player_guid =
                    crate::lua_api::globals::unit_misc::existing_guid_for_unit(&sim, "player");
                let belongs_to_player = player_guid.as_deref() == Some(unit_guid.as_str())
                    || sim
                        .player_owned_or_controlled_unit_guids
                        .contains(&unit_guid);
                !belongs_to_player
            }
        }
    };
    state.push(Val::Bool(should_be_secret));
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
    let secrecy = classify_aura_secrecy(spell_id)?;
    state.push(Val::Num(f64::from(secrecy)));
    Ok(1)
}

#[cfg(modern_retail_api)]
pub(crate) fn classify_aura_secrecy(spell_id: u32) -> LuaResult<i32> {
    let flags = attributes::aura_flags(spell_id);
    Ok(if flags & attributes::AURA_ALWAYS_SECRET != 0 {
        ALWAYS_SECRET
    } else if flags & attributes::AURA_NEVER_SECRET != 0 {
        NEVER_SECRET
    } else {
        CONTEXTUALLY_SECRET
    })
}
