//! Spell aura classification and explicit stat/cooldown output policies.

#[cfg(any(
    feature = "aura-containers",
    feature = "retail-12-0-0",
    feature = "client-wowforever"
))]
use super::ensure_namespace;
#[cfg(feature = "retail-12-0-0")]
#[path = "secrets_queries.rs"]
mod queries;
#[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
use crate::client_profile::{ACTIVE, ClientProfile};
#[cfg(feature = "retail-12-0-5")]
use crate::lua_api::methods::borrow_state;
#[cfg(any(
    feature = "aura-containers",
    feature = "retail-12-0-5",
    feature = "client-wowforever"
))]
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

#[cfg(feature = "aura-containers")]
use sim_data_profile::spell_aura_secrecy as attributes;

#[cfg(feature = "aura-containers")]
pub(crate) const NEVER_SECRET: i32 = 0;
#[cfg(feature = "aura-containers")]
pub(crate) const ALWAYS_SECRET: i32 = 1;
#[cfg(feature = "aura-containers")]
const CONTEXTUALLY_SECRET: i32 = 2;

#[cfg(any(
    feature = "aura-containers",
    feature = "retail-12-0-0",
    feature = "client-wowforever"
))]
pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    let namespace = ensure_namespace(state, "C_Secrets")?;
    #[cfg(feature = "retail-12-0-0")]
    queries::register(state, namespace)?;
    #[cfg(feature = "client-wowforever")]
    register_forever_queries(state, namespace)?;
    let extra: &[(&str, rilua::vm::closure::RustFn)] = &[
        #[cfg(feature = "aura-containers")]
        ("GetSpellAuraSecrecy", get_spell_aura_secrecy),
        #[cfg(feature = "retail-12-0-5")]
        ("ShouldUnitStatsBeSecret", should_unit_stats_be_secret),
        #[cfg(all(
            feature = "retail-12-0-5",
            any(feature = "profile-retail", feature = "client-ptr")
        ))]
        ("ShouldCooldownsBeSecret", should_cooldowns_be_secret),
    ];
    for &(name, query) in extra {
        table_set_rust_fn_static(state, namespace, name, query)?;
    }
    Ok(())
}

#[cfg(feature = "client-wowforever")]
fn register_forever_queries(
    state: &mut LuaState,
    namespace: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
) -> LuaResult<()> {
    // Forever 70707 SecretPredicateAPIDocumentation.lua:11.
    let entries: &[(&str, rilua::vm::closure::RustFn)] = &[
        ("CanCompareUnitTokens", can_compare_unit_tokens),
        (
            "ShouldUnitIdentityBeSecret",
            forever_unit_identity_is_secret,
        ),
        ("ShouldAurasBeSecret", should_auras_be_secret),
        (
            "ShouldUnitSpellCastingBeSecret",
            should_unit_spell_casting_be_secret,
        ),
    ];
    for &(name, query) in entries {
        table_set_rust_fn_static(state, namespace, name, query)?;
    }
    Ok(())
}

#[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
const SHOULD_UNIT_SPELL_CASTING_BE_SECRET_USAGE: &str =
    "Usage: local isSpellCastingSecret = C_Secrets.ShouldUnitSpellCastingBeSecret(unit)";

#[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
fn should_unit_spell_casting_be_secret(state: &mut LuaState) -> LuaResult<u32> {
    let unit = read_spell_casting_unit(state, 1)?;
    if !matches!(
        ACTIVE,
        ClientProfile::Retail | ClientProfile::Ptr | ClientProfile::WowForever
    ) {
        state.push(Val::Bool(false));
        return Ok(1);
    }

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

#[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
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

#[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
fn should_auras_be_secret(state: &mut LuaState) -> LuaResult<u32> {
    let restricted = super::unit_aura_access::auras_restricted(state)?;
    state.push(Val::Bool(restricted));
    Ok(1)
}

#[cfg(all(
    feature = "retail-12-0-5",
    any(feature = "profile-retail", feature = "client-ptr")
))]
fn should_cooldowns_be_secret(state: &mut LuaState) -> LuaResult<u32> {
    let restricted = {
        let sim = borrow_state(state)?;
        super::charge_state::cooldowns_are_restricted(&sim)
    };
    state.push(Val::Bool(restricted));
    Ok(1)
}

#[cfg(feature = "client-wowforever")]
fn forever_unit_identity_is_secret(state: &mut LuaState) -> LuaResult<u32> {
    let value =
        rilua::table_security::unwrap_secret(state, crate::lua_bridge::stack_val(state, 1))?;
    let unit = crate::lua_api::methods::val_to_string(state, value).unwrap_or_default();
    let secret = crate::lua_api::globals::unit_misc::unit_identity_is_secret(state, &unit)?;
    state.push(Val::Bool(secret));
    Ok(1)
}

/// Push only a concrete Rust-computed stat result, never an arbitrary Lua value.
/// Host production preserves caller taint; profiles without this policy stay plain.
pub(crate) fn push_stat_number(state: &mut LuaState, number: f64) -> LuaResult<()> {
    #[cfg(feature = "retail-12-0-5")]
    let restricted = borrow_state(state)?.unit_stats_restricted;
    #[cfg(feature = "retail-12-0-5")]
    let value = if restricted {
        rilua::table_security::wrap_host_secret_number(state, number)
    } else {
        Val::Num(number)
    };
    #[cfg(not(feature = "retail-12-0-5"))]
    let value = Val::Num(number);
    state.push(value);
    Ok(())
}

#[cfg(feature = "retail-12-0-5")]
fn should_unit_stats_be_secret(state: &mut LuaState) -> LuaResult<u32> {
    let restricted = borrow_state(state)?.unit_stats_restricted;
    state.push(Val::Bool(restricted));
    Ok(1)
}

#[cfg(feature = "aura-containers")]
fn get_spell_aura_secrecy(state: &mut LuaState) -> LuaResult<u32> {
    let Some(spell_id) = super::c_spell::numeric_spell_id(state, 1) else {
        state.push(Val::Nil);
        return Ok(1);
    };
    let secrecy = classify_aura_secrecy(spell_id)?;
    state.push(Val::Num(f64::from(secrecy)));
    Ok(1)
}

#[cfg(feature = "aura-containers")]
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

#[cfg(any(feature = "retail-12-0-5", feature = "client-wowforever"))]
fn can_compare_unit_tokens(state: &mut LuaState) -> LuaResult<u32> {
    let read_unit = |position| -> LuaResult<String> {
        let value = rilua::table_security::unwrap_secret(
            state,
            crate::lua_bridge::stack_val(state, position),
        )?;
        Ok(crate::lua_api::methods::val_to_string(state, value).unwrap_or_default())
    };
    let lhs = read_unit(1)?;
    let rhs = read_unit(2)?;
    let permitted = super::unit_comparison::permitted(Some(&lhs), Some(&rhs));
    state.push(Val::Bool(permitted));
    Ok(1)
}
