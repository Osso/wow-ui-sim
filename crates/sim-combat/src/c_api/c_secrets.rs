//! Spell aura classification and explicit stat/cooldown output policies.

#[cfg(modern_retail_api)]
use super::ensure_namespace;
#[cfg(modern_retail_api)]
pub(crate) use sim_base::c_api::c_secrets::ALWAYS_SECRET;
#[cfg(modern_retail_api)]
use sim_base::c_api::c_secrets::CONTEXTUALLY_SECRET;
#[cfg(modern_retail_api)]
pub(crate) use sim_base::c_api::c_secrets::NEVER_SECRET;
#[cfg(modern_retail_api)]
pub(crate) use sim_base::c_api::c_secrets::classify_cast_secrecy;
pub(crate) use sim_base::c_api::c_secrets::push_stat_number;
#[cfg(modern_retail_api)]
use sim_base::c_api::c_secrets::secrecy_level;
#[cfg(modern_retail_api)]
use sim_base::lua_api::globals::real::usage_errors::usage_error;
#[cfg(modern_retail_api)]
#[path = "secrets_queries.rs"]
mod queries;
#[cfg(modern_retail_api)]
use crate::lua_api::methods::borrow_state;
#[cfg(modern_retail_api)]
use crate::lua_bridge::table_set_rust_fn_static;
#[cfg(modern_retail_api)]
use rilua::LuaResult;
#[cfg(modern_retail_api)]
use rilua::Val;
#[cfg(modern_retail_api)]
use rilua::vm::state::LuaState;

#[cfg(modern_retail_api)]
use sim_data_profile::spell_secrecy as attributes;

#[cfg(modern_retail_api)]
pub fn register(state: &mut LuaState) -> LuaResult<()> {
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
    .ok_or_else(|| usage_error(state, position, SHOULD_UNIT_SPELL_CASTING_BE_SECRET_USAGE))
}

#[cfg(modern_retail_api)]
fn should_auras_be_secret(state: &mut LuaState) -> LuaResult<u32> {
    let restricted = super::unit_aura_access::auras_restricted(state)?;
    state.push(Val::Bool(restricted));
    Ok(1)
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
pub(crate) fn classify_cooldown_secrecy(spell_id: u32) -> i32 {
    secrecy_level(
        spell_id,
        attributes::COOLDOWN_ALWAYS_SECRET,
        attributes::COOLDOWN_NEVER_SECRET,
    )
}
