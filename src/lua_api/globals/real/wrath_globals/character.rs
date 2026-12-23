//! Character pane, spellbook, options, macros and achievements.

use super::{Aliases, Functions, flag, flag_argument};
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string};
use crate::lua_bridge::stack_val;
use rilua::LuaResult;
use rilua::vm::state::LuaState;

pub(super) const FUNCTIONS: Functions = &[
    ("ShowCloak", show_cloak),
    ("ShowHelm", show_helm),
    ("ShowingCloak", showing_cloak),
    ("ShowingHelm", showing_helm),
];

pub(super) const ALIASES: Aliases = &[];

fn showing_cloak(state: &mut LuaState) -> LuaResult<u32> {
    let shown = borrow_state(state)?.plain_global_inputs.showing_cloak;
    state.push(flag(shown));
    Ok(1)
}

fn showing_helm(state: &mut LuaState) -> LuaResult<u32> {
    let shown = borrow_state(state)?.plain_global_inputs.showing_helm;
    state.push(flag(shown));
    Ok(1)
}

fn show_cloak(state: &mut LuaState) -> LuaResult<u32> {
    let shown = flag_argument(state, stack_val(state, 1));
    borrow_state_mut(state)?.plain_global_inputs.showing_cloak = shown;
    notify_player_flags(state)
}

fn show_helm(state: &mut LuaState) -> LuaResult<u32> {
    let shown = flag_argument(state, stack_val(state, 1));
    borrow_state_mut(state)?.plain_global_inputs.showing_helm = shown;
    notify_player_flags(state)
}

/// The option check boxes read the state again on this event (`InterfaceOptionsPanels.xml:601`).
fn notify_player_flags(state: &mut LuaState) -> LuaResult<u32> {
    let unit = create_string(state, "player");
    dispatch_event_now(state, "PLAYER_FLAGS_CHANGED", &[unit])?;
    Ok(0)
}
