//! R88h139: native reads a precomputed table. The simulator uses the
//! verified zero-start initialization; the client startup seed is UNKNOWN.
use crate::lua_bridge::FromStack;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};

const SHEET_WIDTH: f64 = 256.0;
const SHEET_HEIGHT: f64 = 512.0;
const COLUMNS: i32 = 14;
const ROWS: i32 = 28;
const STRIDE: i32 = 18;

pub(super) fn query(state: &mut LuaState) -> LuaResult<u32> {
    let index = Option::<f64>::from_stack(state, 1)?.unwrap_or(0.0);
    if !(f64::from(i32::MIN)..=f64::from(i32::MAX)).contains(&index) {
        return Err(runtime_error(
            "GetPOITextureCoords: expected an index in signed 32-bit range",
        ));
    }
    for edge in sprite_edges(index.trunc() as i32) {
        state.push(Val::Num(edge));
    }
    Ok(4)
}

fn sprite_edges(index: i32) -> [f64; 4] {
    if !(0..COLUMNS * ROWS).contains(&index) {
        return [0.0; 4];
    }
    let left = (index % COLUMNS) * STRIDE;
    let top = (index / COLUMNS) * STRIDE;
    [
        f64::from(left + 1) / SHEET_WIDTH,
        f64::from(left + STRIDE) / SHEET_WIDTH,
        f64::from(top + 1) / SHEET_HEIGHT,
        f64::from(top + STRIDE) / SHEET_HEIGHT,
    ]
}
