use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};

pub fn read_array(state: &LuaState, value: Val) -> LuaResult<Vec<Val>> {
    let value = rilua::table_security::unwrap_secret(state, value)?;
    let Val::Table(reference) = value else {
        return Err(runtime_error("crafting array required"));
    };
    rilua::table_security::check_table_access(
        state,
        reference,
        None,
        rilua::table_security::TableAccess::Index,
    )?;
    let table = state
        .gc
        .tables
        .get(reference)
        .ok_or_else(|| runtime_error("crafting array collected"))?;
    let len = table.len(&state.gc.string_arena);
    Ok((1..=len).map(|index| table.get_int(index as i64)).collect())
}
// INFERRED: strict integral i32 inputs with caller-specified minimums;
// cached number fields do not establish native coercions or numeric bounds.
pub fn integer(value: Val, label: &str, min: i32) -> LuaResult<i32> {
    match value {
        Val::Num(value)
            if value.is_finite()
                && value.fract() == 0.0
                && value >= f64::from(min)
                && value <= f64::from(i32::MAX) =>
        {
            Ok(value as i32)
        }
        _ => Err(runtime_error(format!(
            "{label} must be an integer >= {min}"
        ))),
    }
}
