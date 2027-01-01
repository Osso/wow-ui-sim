//! The tooltip of a trait entry. The stock Lua adds the title, the rank and `Next Rank:`.
//! See `docs/specs/tooltip-spell-composition.md`.

use super::builders::{empty_untyped_tooltip, push_tooltip_line};
use super::spell::set_spell_tooltip_width_hint;
use super::spell::spell_color;
use crate::lua_api::methods::table_get;
use rilua::Val;
use rilua::vm::state::LuaState;

/// One line, also with an empty text, and its tokens are not read (VERIFIED on Retail, clean room answer 401, d).
/// The client sets no type and no ID (VERIFIED, answer 402). INFERRED: both are nil in Lua.
pub fn tooltip_without_spell(state: &mut LuaState, text: &str) -> Val {
    let saved_top = state.top;
    let tooltip = empty_untyped_tooltip(state);
    state.push(tooltip);
    let lines = table_get(state, tooltip, "lines");
    let color = spell_color(state, b"NORMAL_FONT_COLOR", (1.0, 0.82, 0.0));
    push_tooltip_line(state, lines, 1, 0.0, text, Some(color), true);
    set_spell_tooltip_width_hint(state, tooltip);
    state.top = saved_top;
    tooltip
}
