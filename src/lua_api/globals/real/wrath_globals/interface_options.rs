//! Interface option panels of Wrath: tutorials, language filter, languages and limits.

use super::{Aliases, Functions, flag, flag_argument};
use crate::client_profile::SIMULATOR_LOCALE;
use crate::lua_api::globals::missing_surface::tutorial;
use crate::lua_api::methods::{borrow_state, create_string};
use crate::lua_bridge::stack_val;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

pub(super) const FUNCTIONS: Functions = &[
    ("BNGetMaxPlayersInConversation", conversation_limit),
    ("BNGetMatureLanguageFilter", get_language_filter),
    ("BNSetMatureLanguageFilter", set_language_filter),
    ("CanResetTutorials", tutorial::can_reset_tutorials),
    ("GetExistingLocales", installed_languages),
    ("FlagTutorial", tutorial::flag_tutorial),
    ("IsTutorialFlagged", tutorial::is_tutorial_flagged),
    ("ResetTutorials", tutorial::reset_tutorials),
];

pub(super) const ALIASES: Aliases = &[];

const LANGUAGE_FILTER: &str = "profanityFilter";

/// INFERRED: a Battle.net conversation has up to 10 players.
fn conversation_limit(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Num(10.0));
    Ok(1)
}

/// The client has one language, so the language menu stays hidden
/// (`InterfaceOptionsPanels.lua:1754`).
fn installed_languages(state: &mut LuaState) -> LuaResult<u32> {
    let locale = create_string(state, SIMULATOR_LOCALE);
    state.push(locale);
    Ok(1)
}

/// The Battle.net setting and the CVar have one value; the panel copies one to the other
/// (InterfaceOptionsPanels.lua:866-873).
fn get_language_filter(state: &mut LuaState) -> LuaResult<u32> {
    let value = borrow_state(state)?.cvars.get(LANGUAGE_FILTER);
    state.push(flag(value.is_some_and(|value| value == "1")));
    Ok(1)
}

fn set_language_filter(state: &mut LuaState) -> LuaResult<u32> {
    let enabled = flag_argument(state, stack_val(state, 1));
    let value = if enabled { "1" } else { "0" };
    borrow_state(state)?.cvars.set(LANGUAGE_FILTER, value);
    Ok(0)
}
