//! The glyph tooltips of Mists. The rows and their colors are INFERRED from the client strings
//! (docs/specs/mists-talents.md).

use super::content::{apply_tooltip_lines, run_script_then_show};
use super::pet_totem::{colored_line, global_text};
use crate::lua_api::tooltip::TooltipLine;
use rilua::LuaResult;
use rilua::vm::state::LuaState;

pub const TEXT: &str = "NORMAL_FONT_COLOR";
pub const TYPE: &str = "GLYPH_COLOR";
pub const HINT: &str = "TRIVIAL_DIFFICULTY_COLOR";

pub fn show_empty(state: &mut LuaState, tooltip_id: u64) -> LuaResult<()> {
    let mut lines = Vec::new();
    add_text(state, &mut lines, "GLYPH_INACTIVE", HINT)?;
    if let Some(text) = global_text(state, "GLYPH_EMPTY_DESC") {
        lines.push(wrapped(colored_line(state, text, TEXT)?));
    }
    apply_tooltip_lines(state, tooltip_id, lines, None, true)?;
    run_script_then_show(state, tooltip_id, None)
}

pub fn show(
    state: &mut LuaState,
    tooltip_id: u64,
    lines: Vec<TooltipLine>,
    spell_id: u32,
) -> LuaResult<()> {
    apply_tooltip_lines(state, tooltip_id, lines, Some(spell_id), true)?;
    run_script_then_show(state, tooltip_id, Some("OnTooltipSetSpell"))
}

pub fn type_text(glyph_type: u32) -> &'static str {
    match glyph_type {
        crate::c_api::mists_glyphs::MAJOR => "MAJOR_GLYPH",
        _ => "MINOR_GLYPH",
    }
}

/// Adds the row of a client string.
pub fn add_text(
    state: &mut LuaState,
    lines: &mut Vec<TooltipLine>,
    name: &str,
    color: &str,
) -> LuaResult<()> {
    if let Some(text) = global_text(state, name) {
        lines.push(colored_line(state, text, color)?);
    }
    Ok(())
}

pub fn wrapped(line: TooltipLine) -> TooltipLine {
    TooltipLine { wrap: true, ..line }
}
