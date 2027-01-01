//! `C_TooltipInfo.GetAction` of a resolved action. A macro shows the resolved spell, item or
//! equipment set with `#showtooltip`, else the macro name. On the original clients a plain
//! slot shows its spell or item here too. See `docs/specs/macro-action-showtooltip.md`.

use super::super::TOOLTIP_TYPE_SPELL;
use super::builders::client_color;
use super::builders::empty_tooltip;
use super::builders::push_tooltip_line;
use super::builders::stamp_data_instance;
use super::global_text;
use crate::c_api::action_macros::macro_at_action_slot;
use crate::lua_api::methods::borrow_state;
use crate::lua_api::methods::table_get;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

/// `Enum.TooltipDataType.Macro`.
pub const TOOLTIP_TYPE_MACRO: f64 = 25.0;

pub fn attack_tooltip(state: &mut LuaState) -> LuaResult<Val> {
    let text = global_text(state, "ATTACK")
        .ok_or_else(|| rilua::runtime_error("GetAction requires ATTACK"))?;
    one_line_tooltip(state, TOOLTIP_TYPE_SPELL, &text)
}

pub fn macro_name_tooltip(state: &mut LuaState, slot: u32) -> LuaResult<Val> {
    let name = macro_at_action_slot(&*borrow_state(state)?, slot).map(|entry| entry.name.clone());
    one_line_tooltip(state, TOOLTIP_TYPE_MACRO, &name.unwrap_or_default())
}

/// One line in the highlight color.
fn one_line_tooltip(state: &mut LuaState, data_type: f64, text: &str) -> LuaResult<Val> {
    let highlight = client_color(state, b"HIGHLIGHT_FONT_COLOR")
        .ok_or_else(|| rilua::runtime_error("GetAction requires HIGHLIGHT_FONT_COLOR"))?;
    let saved_top = state.top;
    let tooltip = empty_tooltip(state, data_type);
    state.push(tooltip);
    stamp_data_instance(state, tooltip);
    let lines = table_get(state, tooltip, "lines");
    push_tooltip_line(state, lines, 1, 0.0, text, Some(highlight), false);
    state.top = saved_top;
    Ok(tooltip)
}
