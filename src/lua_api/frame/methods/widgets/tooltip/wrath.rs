//! Wrath `AddTexture`: a picture left of the last row.

use super::row_textures::{RowPicture, attach_to_row};
use crate::lua_api::methods::{borrow_state, val_to_string};
use crate::lua_bridge::stack_val;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

pub(super) fn attach_texture(state: &mut LuaState, tooltip_id: u64) -> LuaResult<u32> {
    let path = texture_filename(state, stack_val(state, 2));
    let uv = read_texture_coords(state)?;
    let rows = borrow_state(state)?
        .tooltips
        .get(&tooltip_id)
        .map_or(0, |td| td.lines.len());
    let picture = RowPicture {
        path,
        file_data_id: None,
        uv,
    };
    attach_to_row(state, tooltip_id, rows.saturating_sub(1), picture)?;
    Ok(0)
}

/// 12340 reads the argument with `lua_tolstring`: a string, a numeric string and
/// a number (formatted as a decimal filename) all name a file, and a number is
/// never resolved as a FileDataID. Any other value leaves the filename null
/// without a type error (tooltip-addtexture-12340).
fn texture_filename(state: &LuaState, value: Val) -> Option<String> {
    match value {
        Val::Str(_) => val_to_string(state, value),
        Val::Num(_) => Some(value.to_string()),
        _ => None,
    }
}

fn read_texture_coords(state: &mut LuaState) -> LuaResult<(f32, f32, f32, f32)> {
    let mut values = [0.0, 1.0, 0.0, 1.0];
    for (index, component) in values.iter_mut().enumerate() {
        let value = stack_val(state, index as i32 + 3);
        if !matches!(value, Val::Nil) {
            *component = crate::lua_api::wrath_arguments::convert_number(state, value)?
                .unwrap_or(0.0) as f32;
        }
    }
    Ok((values[0], values[1], values[2], values[3]))
}
