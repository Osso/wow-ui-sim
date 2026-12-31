//! `CalculateStringEditDistance(first, second)`: the byte edit distance, see
//! `docs/specs/calculate-string-edit-distance.md`.

use super::stdlib_arguments::optional_string_bytes;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};

pub(crate) fn register(lua: &mut rilua::Lua) -> LuaResult<()> {
    LuaApiMut::register_function(lua, "CalculateStringEditDistance", edit_distance)
}

fn edit_distance(state: &mut LuaState) -> LuaResult<u32> {
    let first = optional_string_bytes(state, 1);
    let second = optional_string_bytes(state, 2);
    let distance = match (first, second) {
        (Some(first), Some(second)) => byte_edit_distance(first, second),
        _ => 0,
    };
    state.push(Val::Num(distance as f64));
    Ok(1)
}

fn byte_edit_distance(first: &[u8], second: &[u8]) -> usize {
    let mut previous = (0..=second.len()).collect::<Vec<_>>();
    for (row, first_byte) in first.iter().enumerate() {
        let mut current = vec![row + 1; second.len() + 1];
        for (column, second_byte) in second.iter().enumerate() {
            let cost = usize::from(first_byte != second_byte);
            current[column + 1] = (previous[column + 1] + 1)
                .min(current[column] + 1)
                .min(previous[column] + cost);
        }
        previous = current;
    }
    previous[second.len()]
}
