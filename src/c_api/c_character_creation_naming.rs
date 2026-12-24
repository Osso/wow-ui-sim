//! Character-creation naming policy shared with the local player name queries.

use crate::c_api::helpers::ensure_namespace;
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::SimState;
use crate::lua_api::methods::{borrow_state, create_string_static, table_set_static};
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
use rilua::vm::{gc::arena::GcRef, state::LuaState, table::Table};
use rilua::{LuaResult, Val};

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    if ACTIVE != ClientProfile::WowForever {
        return Ok(());
    }
    let namespace = ensure_namespace(state, "C_CharacterCreation")?;
    table_set_rust_fn_static(
        state,
        namespace,
        "AreRegionalUniqueNamesEnabled",
        regional_unique_names_enabled,
    )
}

// R88h199: zero is accepted, followed by 17 rejection statuses. The UI looks up
// the returned key, not a pre-localized message (Blizzard_CharacterCreate.lua:2119–2126).
const NAME_VALIDATION_REASONS: [Option<&str>; 18] = [
    None,
    Some("CHAR_NAME_FAILURE"),
    Some("CHAR_NAME_NO_NAME"),
    Some("CHAR_NAME_TOO_SHORT"),
    Some("CHAR_NAME_TOO_LONG"),
    Some("CHAR_NAME_INVALID_CHARACTER"),
    Some("CHAR_NAME_MIXED_LANGUAGES"),
    Some("CHAR_NAME_PROFANE"),
    Some("CHAR_NAME_RESERVED"),
    Some("CHAR_NAME_INVALID_APOSTROPHE"),
    Some("CHAR_NAME_MULTIPLE_APOSTROPHES"),
    Some("CHAR_NAME_THREE_CONSECUTIVE"),
    Some("CHAR_NAME_INVALID_SPACE"),
    Some("CHAR_NAME_CONSECUTIVE_SPACES"),
    Some("CHAR_NAME_RUSSIAN_CONSECUTIVE_SILENT_CHARACTERS"),
    Some("CHAR_NAME_RUSSIAN_SILENT_CHARACTER_AT_BEGINNING_OR_END"),
    Some("CHAR_NAME_DECLENSION_DOESNT_MATCH_BASE_NAME"),
    Some("CHAR_NAME_SPACES_DISALLOWED"),
];

/// Global string key of the host's rejection status for `name`, if any.
pub(super) fn name_rejection(sim: &SimState, name: &str) -> Option<&'static str> {
    let status = sim
        .character_create_name_validation
        .get(name)
        .copied()
        .unwrap_or_default();
    NAME_VALIDATION_REASONS
        .get(status as usize)
        .copied()
        .unwrap_or(Some("CHAR_NAME_FAILURE"))
}

pub(super) fn update_validation_registration(
    state: &mut LuaState,
    namespace: GcRef<Table>,
    is_glue: bool,
) -> LuaResult<()> {
    if !ACTIVE.uses_retail_model() {
        return Ok(());
    }
    const MEMBER: &str = "IsCharacterNameValid";
    if is_glue {
        table_set_rust_fn_static(state, namespace, MEMBER, validate_character_name)?;
    } else {
        table_set_static(state, Val::Table(namespace), MEMBER, Val::Nil);
    }
    Ok(())
}

fn validate_character_name(state: &mut LuaState) -> LuaResult<u32> {
    let name = String::from_stack(state, 1).map_err(|_| {
        super::helpers::bad_argument(
            1,
            "IsCharacterNameValid",
            "Usage: local valid, reason = C_CharacterCreation.IsCharacterNameValid(name)",
        )
    })?;
    let reason = name_rejection(&*borrow_state(state)?, &name);
    state.push(Val::Bool(reason.is_none()));
    let reason = reason.map_or(Val::Nil, |key| create_string_static(state, key));
    state.push(reason);
    Ok(2)
}

fn regional_unique_names_enabled(state: &mut LuaState) -> LuaResult<u32> {
    let enabled = borrow_state(state)?.player.regional_unique_names_enabled;
    state.push(Val::Bool(enabled));
    Ok(1)
}
