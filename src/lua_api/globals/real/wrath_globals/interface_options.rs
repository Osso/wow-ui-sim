//! Interface option panels of Wrath: tutorials, language filter.

use super::{Aliases, Functions, flag, flag_argument};
use crate::lua_api::globals::missing_surface::tutorial;
use crate::lua_api::methods::borrow_state;
use crate::lua_bridge::stack_val;
use rilua::LuaResult;
use rilua::vm::state::LuaState;

pub(super) const FUNCTIONS: Functions = &[
    ("BNGetMatureLanguageFilter", get_language_filter),
    ("BNSetMatureLanguageFilter", set_language_filter),
    ("CanResetTutorials", tutorial::can_reset_tutorials),
    ("FlagTutorial", tutorial::flag_tutorial),
    ("IsTutorialFlagged", tutorial::is_tutorial_flagged),
    ("ResetTutorials", tutorial::reset_tutorials),
];

pub(super) const ALIASES: Aliases = &[];

const LANGUAGE_FILTER: &str = "profanityFilter";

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
