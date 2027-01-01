use super::merchant_loot::row_argument;
use super::pet_totem::colored_line;
use crate::c_api::mists_glyphs::{Glyph, Socket, glyph_by_id};
use crate::lua_api::globals::missing_surface::tooltip_info::spell_description_text;
use crate::lua_api::methods::{borrow_state, frame_id_from_stack};
use crate::lua_api::tooltip::TooltipLine;
use crate::lua_bridge::table_set_rust_fn;
use rilua::LuaResult;
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;
use sim_frames::lua_api::frame::methods::widgets::tooltip::mists_glyphs::HINT;
use sim_frames::lua_api::frame::methods::widgets::tooltip::mists_glyphs::TEXT;
use sim_frames::lua_api::frame::methods::widgets::tooltip::mists_glyphs::TYPE;
use sim_frames::lua_api::frame::methods::widgets::tooltip::mists_glyphs::add_text;
use sim_frames::lua_api::frame::methods::widgets::tooltip::mists_glyphs::show;
use sim_frames::lua_api::frame::methods::widgets::tooltip::mists_glyphs::show_empty;
use sim_frames::lua_api::frame::methods::widgets::tooltip::mists_glyphs::type_text;
use sim_frames::lua_api::frame::methods::widgets::tooltip::mists_glyphs::wrapped;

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

fn glyph_lines(state: &mut LuaState, glyph: &Glyph) -> LuaResult<Vec<TooltipLine>> {
    let mut lines = vec![colored_line(state, glyph.name().to_owned(), TEXT)?];
    add_text(state, &mut lines, type_text(glyph.glyph_type), TYPE)?;
    let description = spell_description_text(state, glyph.spell_id);
    if !description.is_empty() {
        lines.push(wrapped(colored_line(state, description, TEXT)?));
    }
    Ok(lines)
}
