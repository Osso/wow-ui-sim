//! Player chat languages by race. `docs/specs/player-languages.md` states the source of each value.

use crate::lua_api::game_data::RACE_DATA;
use crate::lua_api::methods::{borrow_state, create_string};
use crate::lua_bridge::FromStack;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};

#[derive(Clone, Copy)]
struct Language {
    name: &'static str,
    id: i32,
}

const fn language(name: &'static str, id: i32) -> Language {
    Language { name, id }
}

/// Mists, Retail and PTR `Languages` rows 33 and 14 have other names than the older clients and Forever.
const NEW_NAMES: bool = cfg!(any(feature = "client-mists", feature = "retail-12-1-5"));

const COMMON: Language = language("Common", 7);
const ORCISH: Language = language("Orcish", 1);
const UNDEAD: Language = language(if NEW_NAMES { "Forsaken" } else { "Gutterspeak" }, 33);
const TROLL: Language = language(if NEW_NAMES { "Zandali" } else { "Troll" }, 14);

/// The Forever tables give no second language to a race after Troll.
const fn after_troll(language: Language) -> Option<Language> {
    if cfg!(feature = "client-wowforever") {
        None
    } else {
        Some(language)
    }
}

/// The default and the other language of each `RACE_DATA` row.
const RACE_LANGUAGES: [(Language, Option<Language>); RACE_DATA.len()] = [
    (COMMON, None),
    (ORCISH, None),
    (COMMON, Some(language("Dwarvish", 6))),
    (COMMON, Some(language("Darnassian", 2))),
    (ORCISH, Some(UNDEAD)),
    (ORCISH, Some(language("Taurahe", 3))),
    (COMMON, Some(language("Gnomish", 13))),
    (ORCISH, Some(TROLL)),
    (ORCISH, after_troll(language("Thalassian", 10))),
    (COMMON, after_troll(language("Draenei", 35))),
    (COMMON, None),
    (ORCISH, after_troll(language("Goblin", 40))),
    (language("Pandaren", 42), None),
    (COMMON, after_troll(language("Draconic", 11))),
    (COMMON, after_troll(language("Titan", 9))),
];

fn player_languages(state: &mut LuaState) -> LuaResult<Option<(Language, Option<Language>)>> {
    let race_index = borrow_state(state)?.player.race_index;
    Ok(RACE_LANGUAGES.get(race_index).copied())
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) fn has_racial_language(state: &mut LuaState, id: i32) -> LuaResult<bool> {
    Ok(
        player_languages(state)?.is_some_and(|(default, alternative)| {
            default.id == id || alternative.is_some_and(|language| language.id == id)
        }),
    )
}

fn push_language(state: &mut LuaState, language: Language) {
    let name = create_string(state, language.name);
    state.push(name);
    state.push(Val::Num(language.id as f64));
}

fn get_default_language(state: &mut LuaState) -> LuaResult<u32> {
    if let Some((language, _)) = player_languages(state)? {
        push_language(state, language);
        return Ok(2);
    }
    Ok(0)
}

fn get_alternative_default_language(state: &mut LuaState) -> LuaResult<u32> {
    if let Some((_, Some(language))) = player_languages(state)? {
        push_language(state, language);
        return Ok(2);
    }
    Ok(0)
}

fn get_num_languages(state: &mut LuaState) -> LuaResult<u32> {
    let count = player_languages(state)?
        .map_or(0, |(_, alternative)| 1 + usize::from(alternative.is_some()));
    state.push(Val::Num(count as f64));
    Ok(1)
}

fn get_language_by_index(state: &mut LuaState) -> LuaResult<u32> {
    let index = i32::from_stack(state, 1)?;
    let language = match (player_languages(state)?, index) {
        (Some((language, _)), 1) => Some(language),
        (Some((_, Some(language))), 2) => Some(language),
        _ => None,
    };
    if let Some(language) = language {
        push_language(state, language);
        return Ok(2);
    }
    state.push(Val::Nil);
    state.push(Val::Nil);
    Ok(2)
}

pub fn register_all(lua: &mut rilua::Lua) -> crate::Result<()> {
    LuaApiMut::register_function(lua, "GetDefaultLanguage", get_default_language)?;
    LuaApiMut::register_function(
        lua,
        "GetAlternativeDefaultLanguage",
        get_alternative_default_language,
    )?;
    LuaApiMut::register_function(lua, "GetNumLanguages", get_num_languages)?;
    LuaApiMut::register_function(lua, "GetLanguageByIndex", get_language_by_index)?;
    Ok(())
}
