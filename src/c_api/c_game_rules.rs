//! C_GameRules publication and live Enum.GameRule key resolution.

pub(crate) mod native_enum;
mod queries;
mod register;

pub use register::register_all;

use super::helpers::bad_argument;
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::methods::borrow_state;
use crate::lua_bridge::stack_val;
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;
use rilua::{LuaResult, Val};
use sim_game_rules::GameRuleKey;

const HARDCORE_RULE_ID: i32 = 10;
const SELF_FOUND_ALLOWED_RULE_ID: i32 = 22;
/// `Enum.GameRule.ContentSetAccountKeyBindings`.
const ACCOUNT_KEY_BINDINGS_RULE_ID: i32 = 210;

/// The Retail `Enum.GameRule` has this rule, but the client rejects its id (VERIFIED item 73).
const NO_MULTIBOXING_RULE_ID: i64 = 15;

pub(crate) fn key_from_name(state: &mut LuaState, name: &str) -> GameRuleKey {
    if ACTIVE == ClientProfile::WowForever {
        if let Some(id) = find_rule_id_for_name(state, name) {
            return GameRuleKey::Id(id);
        }
    }
    GameRuleKey::Name(name.to_owned())
}

pub(crate) fn key_from_id(state: &mut LuaState, id: i64) -> Option<GameRuleKey> {
    if ACTIVE == ClientProfile::WowForever {
        let id = i32::try_from(id).ok()?;
        return sim_game_rules::forever_accepts_rule_id(id).then_some(GameRuleKey::Id(id));
    }
    find_rule_name_for_id(state, id).map(GameRuleKey::Name)
}

fn game_rule_table(state: &mut LuaState) -> Option<GcRef<Table>> {
    let enum_key = state.gc.intern_string_static(b"Enum");
    let enum_value = state
        .gc
        .tables
        .get(state.global)?
        .get_str(enum_key, &state.gc.string_arena);
    let Val::Table(enum_table) = enum_value else {
        return None;
    };
    let rules_key = state.gc.intern_string_static(b"GameRule");
    match state
        .gc
        .tables
        .get(enum_table)?
        .get_str(rules_key, &state.gc.string_arena)
    {
        Val::Table(table) => Some(table),
        _ => None,
    }
}

fn find_rule_id_for_name(state: &mut LuaState, name: &str) -> Option<i32> {
    let table = game_rule_table(state)?;
    let mut key = Val::Nil;
    while let Some((next_key, value)) = state
        .gc
        .tables
        .get(table)?
        .next(key, &state.gc.string_arena)
        .ok()?
    {
        if let (Val::Str(name_key), Val::Num(id)) = (next_key, value) {
            let matches = state
                .gc
                .string_arena
                .get(name_key)
                .and_then(|value| std::str::from_utf8(value.data()).ok())
                == Some(name);
            if matches {
                return Some(id as i32);
            }
        }
        key = next_key;
    }
    None
}

fn find_rule_name_for_id(state: &mut LuaState, id: i64) -> Option<String> {
    let table = game_rule_table(state)?;
    let mut key = Val::Nil;
    while let Some((next_key, value)) = state
        .gc
        .tables
        .get(table)?
        .next(key, &state.gc.string_arena)
        .ok()?
    {
        if let (Val::Str(name_key), Val::Num(value)) = (next_key, value) {
            if value as i64 == id {
                return state
                    .gc
                    .string_arena
                    .get(name_key)
                    .and_then(|value| std::str::from_utf8(value.data()).ok())
                    .map(str::to_owned);
            }
        }
        key = next_key;
    }
    None
}

/// Forever stores enum-backed names and IDs by numeric ID. Other profiles
/// retain name-keyed behavior.
pub(crate) fn read_rule_key(state: &mut LuaState) -> Option<GameRuleKey> {
    match stack_val(state, 1) {
        Val::Str(value) => read_rule_text(state, value).map(|name| key_from_name(state, &name)),
        Val::Num(value) => key_from_id(state, value as i64),
        _ => None,
    }
}

/// The rule id of argument 1. Numeric strings convert and fractions truncate. Every other
/// value, and an id that the client does not know, raises on argument 1: VERIFIED on Forever
/// (item 73, addendum) and PTR (item 78 B, also the text), INFERRED on Retail.
pub(super) fn read_rule_id(
    state: &mut LuaState,
    function: &str,
    usage: &str,
) -> LuaResult<GameRuleKey> {
    let value = stack_val(state, 1);
    #[cfg(feature = "retail-12-1-0")]
    let value = rilua::table_security::unwrap_secret(state, value)?;
    let number = match value {
        Val::Num(number) => Some(number),
        Val::Str(text) => {
            read_rule_text(state, text).and_then(|text| text.trim().parse::<f64>().ok())
        }
        _ => None,
    }
    .ok_or_else(|| bad_argument(1, function, usage))?;
    if !(f64::from(i32::MIN)..=f64::from(i32::MAX)).contains(&number) {
        return Err(rilua::runtime_error(format!(
            "integer overflow attempting to store {number:.6}"
        )));
    }
    let id = number.trunc() as i64;
    let rejected = ACTIVE.uses_retail_model() && id == NO_MULTIBOXING_RULE_ID;
    key_from_id(state, id)
        .filter(|_| !rejected)
        .ok_or_else(|| bad_argument(1, function, usage))
}

pub(crate) fn read_rule_text(
    state: &LuaState,
    value: GcRef<rilua::vm::string::LuaString>,
) -> Option<String> {
    state
        .gc
        .string_arena
        .get(value)
        .and_then(|lua_str| std::str::from_utf8(lua_str.data()).ok())
        .map(str::to_owned)
}

/// VERIFIED (R88ej): Forever 70707 reads rule ID 10; zero and NaN are inactive.
fn is_hardcore_active(state: &mut LuaState) -> LuaResult<u32> {
    let active = read_numeric_rule_active(state, HARDCORE_RULE_ID)?;
    state.push(Val::Bool(active));
    Ok(1)
}

/// VERIFIED (R88ej): Forever 70707 reads rule ID 22; zero and NaN are inactive.
fn is_self_found_allowed(state: &mut LuaState) -> LuaResult<u32> {
    let active = read_numeric_rule_active(state, SELF_FOUND_ALLOWED_RULE_ID)?;
    state.push(Val::Bool(active));
    Ok(1)
}

/// INFERRED from the rule name; Retail and PTR document the query as one Boolean.
fn is_account_key_bindings_enabled(state: &mut LuaState) -> LuaResult<u32> {
    let active = read_numeric_rule_active(state, ACCOUNT_KEY_BINDINGS_RULE_ID)?;
    state.push(Val::Bool(active));
    Ok(1)
}

pub(crate) fn read_numeric_rule_active(state: &mut LuaState, rule_id: i32) -> LuaResult<bool> {
    let Some(key) = key_from_id(state, i64::from(rule_id)) else {
        return Ok(false);
    };
    Ok(borrow_state(state)?.game_rules.rule_is_active(&key))
}

/// Whether game rule 10 is active. VERIFIED (keepmodels86 answer:4,
/// Retail): `IsReincarnating` gates its public result on rule 10.
/// The rule is read through `key_from_id` so the name-keyed storage
/// used outside Forever resolves too. Forever: UNKNOWN (answer:4) —
/// callers must not borrow this helper as Forever proof.
pub(crate) fn rule_10_active(state: &mut LuaState) -> LuaResult<bool> {
    // Check both the resolved key (`key_from_id`: Name outside
    // Forever) and the raw Id key (the admin ID writer stores Id
    // rows on every profile; `IsHardcoreActive` reads Id only).
    let resolved = key_from_id(state, i64::from(HARDCORE_RULE_ID));
    Ok(borrow_state(state)?
        .game_rules
        .numeric_rule_is_active_by_id(HARDCORE_RULE_ID, resolved.as_ref()))
}
