//! Player chat languages by race. `docs/specs/player-languages.md` states the source of each value.

use crate::lua_api::game_data::RACE_DATA;
use crate::lua_api::methods::{borrow_state, create_string};
use crate::lua_bridge::stack_val;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};
use sim_base::lua_api::globals::real::usage_errors::plain_usage_error;

use super::stdlib_arguments::coerce_number;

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
const PANDAREN: Language = language("Pandaren", 42);
const TROLL: Language = language(if NEW_NAMES { "Zandali" } else { "Troll" }, 14);

/// The base language of the race record and the languages that the race knows.
type RaceLanguages = (Language, &'static [Language]);

/// Forever has its own rows for the races after Troll.
const fn by_client(other: RaceLanguages, forever: RaceLanguages) -> RaceLanguages {
    if cfg!(feature = "client-wowforever") {
        forever
    } else {
        other
    }
}

/// One row for each `RACE_DATA` row. Known languages are in ascending ID order.
const RACE_LANGUAGES: [RaceLanguages; RACE_DATA.len()] = [
    (COMMON, &[COMMON]),
    (ORCISH, &[ORCISH]),
    (COMMON, &[language("Dwarvish", 6), COMMON]),
    (COMMON, &[language("Darnassian", 2), COMMON]),
    (ORCISH, &[ORCISH, UNDEAD]),
    (ORCISH, &[ORCISH, language("Taurahe", 3)]),
    (COMMON, &[COMMON, language("Gnomish", 13)]),
    (ORCISH, &[ORCISH, TROLL]),
    by_client(
        (ORCISH, &[ORCISH, language("Thalassian", 10)]),
        (ORCISH, &[ORCISH]),
    ),
    by_client(
        (COMMON, &[COMMON, language("Draenei", 35)]),
        (COMMON, &[COMMON]),
    ),
    (COMMON, &[COMMON]),
    by_client(
        (ORCISH, &[ORCISH, language("Goblin", 40)]),
        (COMMON, &[ORCISH]),
    ),
    by_client((PANDAREN, &[PANDAREN]), (PANDAREN, &[])),
    by_client(
        (COMMON, &[COMMON, language("Draconic", 11)]),
        (COMMON, &[COMMON]),
    ),
    by_client(
        (COMMON, &[COMMON, language("Titan", 9)]),
        (COMMON, &[COMMON]),
    ),
];

fn race_languages(state: &LuaState) -> LuaResult<Option<RaceLanguages>> {
    let race_index = borrow_state(state)?.player.race_index;
    Ok(RACE_LANGUAGES.get(race_index).copied())
}

/// The languages of `GetNumLanguages` and `GetLanguageByIndex`.
fn known_languages(state: &LuaState) -> LuaResult<&'static [Language]> {
    Ok(race_languages(state)?.map_or(&[], |(_, known)| known))
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub fn has_racial_language(state: &mut LuaState, id: i32) -> LuaResult<bool> {
    Ok(known_languages(state)?
        .iter()
        .any(|language| language.id == id))
}

fn push_language(state: &mut LuaState, language: Language) {
    let name = create_string(state, language.name);
    state.push(name);
    state.push(Val::Num(language.id as f64));
}

/// Reads only the race of the player: no argument has an effect.
fn get_default_language(state: &mut LuaState) -> LuaResult<u32> {
    let Some((base, _)) = race_languages(state)? else {
        return Ok(0);
    };
    push_language(state, base);
    Ok(2)
}

fn get_num_languages(state: &mut LuaState) -> LuaResult<u32> {
    let count = known_languages(state)?.len();
    state.push(Val::Num(count as f64));
    Ok(1)
}

fn get_language_by_index(state: &mut LuaState) -> LuaResult<u32> {
    let index = coerce_number(state, stack_val(state, 1))
        .ok_or_else(|| plain_usage_error(state, "Usage: GetLanguageByIndex(index)"))?
        as i64;
    let known = known_languages(state)?;
    let row = usize::try_from(index.saturating_sub(1)).ok();
    let Some(language) = row.and_then(|row| known.get(row)) else {
        return Ok(0);
    };
    push_language(state, *language);
    Ok(2)
}

pub fn register_all(lua: &mut rilua::Lua) -> crate::Result<()> {
    LuaApiMut::register_function(lua, "GetDefaultLanguage", get_default_language)?;
    // Without the language swap of an aura the result is the default language.
    #[cfg(not(feature = "client-wrath"))]
    LuaApiMut::register_function(lua, "GetAlternativeDefaultLanguage", get_default_language)?;
    LuaApiMut::register_function(lua, "GetNumLanguages", get_num_languages)?;
    LuaApiMut::register_function(lua, "GetLanguageByIndex", get_language_by_index)?;
    Ok(())
}
