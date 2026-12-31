//! The glyph tooltips of Mists. The rows and their colors are INFERRED from the client strings
//! (docs/specs/mists-talents.md).

use super::content::{apply_tooltip_lines, run_script_then_show};
use super::merchant_loot::row_argument;
use super::pet_totem::{colored_line, global_text};
use crate::c_api::mists_glyphs::{Glyph, Socket, glyph_by_id};
use crate::lua_api::globals::missing_surface::tooltip_info::spell_description_text;
use crate::lua_api::methods::{borrow_state, frame_id_from_stack};
use crate::lua_api::tooltip::TooltipLine;
use crate::lua_bridge::table_set_rust_fn;
use rilua::LuaResult;
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;

const TEXT: &str = "NORMAL_FONT_COLOR";
const TYPE: &str = "GLYPH_COLOR";
const HINT: &str = "TRIVIAL_DIFFICULTY_COLOR";

pub(super) fn register(state: &mut LuaState, metatable: GcRef<Table>) -> LuaResult<()> {
    table_set_rust_fn(state, metatable, "SetGlyph", set_glyph)?;
    table_set_rust_fn(state, metatable, "SetGlyphByID", set_glyph_by_id)
}

/// `SetGlyphByID(glyphID)`
fn set_glyph_by_id(state: &mut LuaState) -> LuaResult<u32> {
    let tooltip_id = frame_id_from_stack(state, 1)?;
    let glyph_id = row_argument(state, 2)?;
    match u32::try_from(glyph_id).ok().and_then(glyph_by_id) {
        Some(glyph) => {
            let lines = glyph_lines(state, glyph)?;
            show(state, tooltip_id, lines, glyph.spell_id)?;
        }
        None => show_empty(state, tooltip_id)?,
    }
    Ok(0)
}

/// `SetGlyph(socket, talentGroup)`: the glyph in the socket. A closed socket has no row of its own.
fn set_glyph(state: &mut LuaState) -> LuaResult<u32> {
    let tooltip_id = frame_id_from_stack(state, 1)?;
    let Some(socket) = Socket::from_number(row_argument(state, 2)? as f64) else {
        return Ok(0);
    };
    let glyph = socket.glyph(&*borrow_state(state)?);
    match glyph {
        Some(glyph) => {
            let mut lines = glyph_lines(state, glyph)?;
            add_text(state, &mut lines, "GLYPH_SLOT_REMOVE_TOOLTIP", HINT)?;
            show(state, tooltip_id, lines, glyph.spell_id)?;
        }
        None => show_empty(state, tooltip_id)?,
    }
    Ok(0)
}

fn show_empty(state: &mut LuaState, tooltip_id: u64) -> LuaResult<()> {
    let mut lines = Vec::new();
    add_text(state, &mut lines, "GLYPH_INACTIVE", HINT)?;
    if let Some(text) = global_text(state, "GLYPH_EMPTY_DESC") {
        lines.push(wrapped(colored_line(state, text, TEXT)?));
    }
    apply_tooltip_lines(state, tooltip_id, lines, None, true)?;
    run_script_then_show(state, tooltip_id, None)
}

fn show(
    state: &mut LuaState,
    tooltip_id: u64,
    lines: Vec<TooltipLine>,
    spell_id: u32,
) -> LuaResult<()> {
    apply_tooltip_lines(state, tooltip_id, lines, Some(spell_id), true)?;
    run_script_then_show(state, tooltip_id, Some("OnTooltipSetSpell"))
}

fn glyph_lines(state: &mut LuaState, glyph: &Glyph) -> LuaResult<Vec<TooltipLine>> {
    let mut lines = vec![colored_line(state, glyph.name().to_owned(), TEXT)?];
    add_text(state, &mut lines, type_text(glyph.glyph_type), TYPE)?;
    let description = spell_description_text(state, glyph.spell_id);
    if !description.is_empty() {
        lines.push(wrapped(colored_line(state, description, TEXT)?));
    }
    Ok(lines)
}

fn type_text(glyph_type: u32) -> &'static str {
    match glyph_type {
        crate::c_api::mists_glyphs::MAJOR => "MAJOR_GLYPH",
        _ => "MINOR_GLYPH",
    }
}

/// Adds the row of a client string.
fn add_text(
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

fn wrapped(line: TooltipLine) -> TooltipLine {
    TooltipLine { wrap: true, ..line }
}
