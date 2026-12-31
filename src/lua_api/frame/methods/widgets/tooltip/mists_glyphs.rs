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

const TITLE: &str = "HIGHLIGHT_FONT_COLOR";
const TEXT: &str = "NORMAL_FONT_COLOR";
const TYPE: &str = "LIGHTBLUE_FONT_COLOR";
const HINT: &str = "GREEN_FONT_COLOR";
const LOCKED: &str = "RED_FONT_COLOR";

pub(super) fn register(state: &mut LuaState, metatable: GcRef<Table>) -> LuaResult<()> {
    table_set_rust_fn(state, metatable, "SetGlyph", set_glyph)?;
    table_set_rust_fn(state, metatable, "SetGlyphByID", set_glyph_by_id)
}

/// `SetGlyphByID(glyphID)`
fn set_glyph_by_id(state: &mut LuaState) -> LuaResult<u32> {
    let tooltip_id = frame_id_from_stack(state, 1)?;
    let glyph_id = row_argument(state, 2)?;
    if let Some(glyph) = u32::try_from(glyph_id).ok().and_then(glyph_by_id) {
        let lines = glyph_lines(state, glyph)?;
        show(state, tooltip_id, lines, glyph.spell_id)?;
    }
    Ok(0)
}

/// `SetGlyph(socket, talentGroup)`: the glyph in the socket, or the state of the socket.
fn set_glyph(state: &mut LuaState) -> LuaResult<u32> {
    let tooltip_id = frame_id_from_stack(state, 1)?;
    let Some(socket) = Socket::from_number(row_argument(state, 2)? as f64) else {
        return Ok(0);
    };
    let (is_enabled, glyph) = {
        let sim = borrow_state(state)?;
        (socket.is_enabled(&sim), socket.glyph(&sim))
    };
    if let Some(glyph) = glyph.filter(|_| is_enabled) {
        let mut lines = glyph_lines(state, glyph)?;
        add_text(state, &mut lines, "GLYPH_SLOT_REMOVE_TOOLTIP", HINT)?;
        show(state, tooltip_id, lines, glyph.spell_id)?;
        return Ok(0);
    }
    let lines = socket_lines(state, socket, is_enabled)?;
    apply_tooltip_lines(state, tooltip_id, lines, None, true)?;
    run_script_then_show(state, tooltip_id, None)?;
    Ok(0)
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
    let mut lines = vec![colored_line(state, glyph.name().to_owned(), TITLE)?];
    add_text(state, &mut lines, type_text(glyph.glyph_type), TYPE)?;
    let description = spell_description_text(state, glyph.spell_id);
    if !description.is_empty() {
        lines.push(wrapped(colored_line(state, description, TEXT)?));
    }
    Ok(lines)
}

fn socket_lines(
    state: &mut LuaState,
    socket: Socket,
    is_enabled: bool,
) -> LuaResult<Vec<TooltipLine>> {
    let mut lines = Vec::new();
    let title = if is_enabled {
        "GLYPH_EMPTY"
    } else {
        "GLYPH_LOCKED"
    };
    add_text(state, &mut lines, title, TITLE)?;
    add_text(state, &mut lines, type_text(socket.glyph_type()), TYPE)?;
    if is_enabled {
        add_text(state, &mut lines, "GLYPH_EMPTY_DESC", TEXT)?;
    } else {
        add_text(state, &mut lines, socket.unlock_text(), LOCKED)?;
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
        lines.push(wrapped(colored_line(state, text, color)?));
    }
    Ok(())
}

fn wrapped(line: TooltipLine) -> TooltipLine {
    TooltipLine { wrap: true, ..line }
}
