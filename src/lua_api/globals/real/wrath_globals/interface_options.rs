//! Interface option panels of Wrath: tutorials, language filter and gaming mouse.

use super::{Aliases, Functions, flag, flag_argument};
use crate::event::Event;
use crate::lua_api::globals::missing_surface::tutorial;
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_bridge::stack_val;
use rilua::LuaResult;
use rilua::vm::state::LuaState;

pub(super) const FUNCTIONS: Functions = &[
    ("BNGetMatureLanguageFilter", get_language_filter),
    ("BNSetMatureLanguageFilter", set_language_filter),
    ("CanResetTutorials", can_reset_tutorials),
    ("DetectWowMouse", detect_wow_mouse),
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

/// INFERRED: there is something to reset after a tutorial was triggered.
fn can_reset_tutorials(state: &mut LuaState) -> LuaResult<u32> {
    let seen = !borrow_state(state)?.triggered_tutorials.is_empty();
    state.push(flag(seen));
    Ok(1)
}

/// The simulator has no gaming mouse. The client reports that with an event, and the
/// message box sets the option to off (UIParent.lua:1133, StaticPopup.lua:2696).
fn detect_wow_mouse(state: &mut LuaState) -> LuaResult<u32> {
    borrow_state_mut(state)?.events.push(Event {
        name: "WOW_MOUSE_NOT_FOUND".to_string(),
        args: Vec::new(),
    });
    Ok(0)
}
