//! Character-creation naming: the name checks shared with the Classic create
//! request. Rules: `docs/specs/character-name-validation.md`.

mod availability;
mod validator;

use crate::c_api::helpers::{bad_argument, ensure_namespace, lua_text_bytes};
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::SimState;
use crate::lua_api::methods::{borrow_state, create_string_static, table_set_static};
use crate::lua_bridge::{stack_val, table_set_rust_fn_static};
use rilua::vm::{gc::arena::GcRef, state::LuaState, table::Table};
use rilua::{LuaResult, RustFn, Val};
pub use validator::NameListMatch;
use validator::{Subject, check_name, joined_name};

pub(super) const NAME_VALID: &str = "IsCharacterNameValid";
const NAME_VALID_USAGE: &str =
    "Usage: local valid, reason = C_CharacterCreation.IsCharacterNameValid(name)";
const GUILD_NAME_VALID: &str = "IsGuildNameValid";
const GUILD_NAME_VALID_USAGE: &str =
    "Usage: local valid, reason = C_CharacterCreation.IsGuildNameValid(name)";
const UNIQUE_NAMES: &str = "AreRegionalUniqueNamesEnabled";
const FULL_NAME_VALID: &str = "IsFullNameValid";
const FULL_NAME_VALID_USAGE: &str =
    "Usage: local valid, reason = C_CharacterCreation.IsFullNameValid(name, surname)";

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    // Retail, PTR and the Classic Glue clients publish the validator for Glue screens only.
    if ACTIVE.uses_retail_model() || ACTIVE.has_classic_glue() {
        return Ok(());
    }
    let namespace = ensure_namespace(state, "C_CharacterCreation")?;
    table_set_rust_fn_static(state, namespace, NAME_VALID, is_character_name_valid)?;
    if ACTIVE != ClientProfile::WowForever {
        return Ok(());
    }
    table_set_rust_fn_static(
        state,
        namespace,
        UNIQUE_NAMES,
        regional_unique_names_enabled,
    )
}

/// Global string key that rejects one name part, if any.
pub(super) fn name_rejection(sim: &SimState, name: &[u8]) -> Option<&'static str> {
    check_name(name, Subject::Part, &sim.character_create_name_validation).err()
}

/// PTR has surnames off and checks the name only; Forever checks the name, the
/// surname and then both joined.
fn check_full_name(sim: &SimState, name: &[u8], surname: &[u8]) -> Result<(), &'static str> {
    let listed = &sim.character_create_name_validation;
    let name = check_name(name, Subject::Part, listed)?;
    if ACTIVE != ClientProfile::WowForever {
        return Ok(());
    }
    let surname = check_name(surname, Subject::Part, listed)?;
    let joined = joined_name(name, surname);
    check_name(joined.as_bytes(), Subject::Joined, listed).map(|_| ())
}

/// Glue members of Retail, PTR and Forever.
pub(super) fn update_validation_registration(
    state: &mut LuaState,
    namespace: GcRef<Table>,
    is_glue: bool,
) -> LuaResult<()> {
    for (member, function) in glue_members() {
        if is_glue {
            table_set_rust_fn_static(state, namespace, member, function)?;
        } else {
            table_set_static(state, Val::Table(namespace), member, Val::Nil);
        }
    }
    Ok(())
}

fn glue_members() -> Vec<(&'static str, RustFn)> {
    let mut members: Vec<(&'static str, RustFn)> = Vec::new();
    // Forever keeps the validator on every screen (see `register`).
    if ACTIVE.uses_retail_model() {
        members.push((NAME_VALID, is_character_name_valid));
    }
    if ACTIVE != ClientProfile::Retail {
        members.push((FULL_NAME_VALID, is_full_name_valid));
    }
    if ACTIVE == ClientProfile::Ptr {
        members.push((UNIQUE_NAMES, regional_unique_names_enabled));
    }
    if ACTIVE.shares_retail_12_api() {
        members.push((GUILD_NAME_VALID, is_guild_name_valid));
    }
    members.push((
        availability::MEMBER,
        availability::request_check_name_availability,
    ));
    members
}

/// A required string; numbers convert as in Lua.
fn string_argument(
    state: &LuaState,
    index: i32,
    function: &str,
    usage: &str,
) -> LuaResult<Vec<u8>> {
    lua_text_bytes(state, stack_val(state, index))
        .ok_or_else(|| bad_argument(index, function, usage))
}

pub(super) fn is_character_name_valid(state: &mut LuaState) -> LuaResult<u32> {
    let name = string_argument(state, 1, NAME_VALID, NAME_VALID_USAGE)?;
    let rejection = name_rejection(&*borrow_state(state)?, &name);
    push_validity(state, rejection)
}

fn is_guild_name_valid(state: &mut LuaState) -> LuaResult<u32> {
    let name = string_argument(state, 1, GUILD_NAME_VALID, GUILD_NAME_VALID_USAGE)?;
    let rejection = {
        let sim = borrow_state(state)?;
        check_name(&name, Subject::Guild, &sim.character_create_name_validation).err()
    };
    push_validity(state, rejection)
}

fn is_full_name_valid(state: &mut LuaState) -> LuaResult<u32> {
    let name = string_argument(state, 1, FULL_NAME_VALID, FULL_NAME_VALID_USAGE)?;
    let surname = string_argument(state, 2, FULL_NAME_VALID, FULL_NAME_VALID_USAGE)?;
    let rejection = check_full_name(&*borrow_state(state)?, &name, &surname).err();
    push_validity(state, rejection)
}

fn push_validity(state: &mut LuaState, rejection: Option<&'static str>) -> LuaResult<u32> {
    state.push(Val::Bool(rejection.is_none()));
    let reason = rejection.map_or(Val::Nil, |key| create_string_static(state, key));
    state.push(reason);
    Ok(2)
}

fn regional_unique_names_enabled(state: &mut LuaState) -> LuaResult<u32> {
    let enabled = borrow_state(state)?.player.regional_unique_names_enabled;
    state.push(Val::Bool(enabled));
    Ok(1)
}
