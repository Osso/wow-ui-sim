//! R88h308: the saved-instance tuple is separate from the chat link.
use super::{create_string, saved_row, stack_i32};
use crate::lua_api::state::SavedInstanceRow;
use rilua::{LuaResult, Val, runtime_error, vm::state::LuaState};

pub(super) fn get_saved_instance_info(state: &mut LuaState) -> LuaResult<u32> {
    let index =
        stack_i32(state, 1).ok_or_else(|| runtime_error("Usage: GetSavedInstanceInfo(index)"))?;
    let Some(row) = saved_row(state, index) else {
        state.push(Val::Nil);
        state.push(Val::Num(0.0));
        state.push(Val::Nil);
        push_details(state, &SavedInstanceRow::default(), "", false);
        return Ok(14);
    };
    let name = create_string(state, &row.name);
    state.push(name);
    state.push(Val::Num(f64::from(row.instance_id as u32)));
    state.push(Val::Num(f64::from(row.reset_offset)));
    let disabled = row.difficulty_flags & 0x10 != 0 || (!row.extension_policy && !row.extended);
    let label = difficulty_label(state, row.difficulty)?;
    push_details(state, &row, &label, disabled);
    Ok(14)
}

#[cfg(feature = "client-retail")]
fn difficulty_label(_: &LuaState, id: i32) -> LuaResult<String> {
    Ok(crate::lua_api::globals::real::difficulty_info::saved_difficulty_name(id).to_owned())
}

#[cfg(feature = "client-wowforever")]
fn difficulty_label(state: &LuaState, id: i32) -> LuaResult<String> {
    Ok(super::borrow_state(state)?
        .forever_difficulty_info
        .get(&(id as u32))
        .map(|d| d.name.clone())
        .unwrap_or_default())
}

fn push_details(state: &mut LuaState, row: &SavedInstanceRow, label: &str, disabled: bool) {
    let size = match row.difficulty_size {
        0 => u32::from(row.map_size),
        value => value,
    };
    let label = create_string(state, label);
    let completed = row.encounters.iter().filter(|boss| boss.defeated).count();
    for value in [
        Val::Num(f64::from(row.difficulty)),
        Val::Bool(row.locked),
        Val::Bool(row.extended),
        Val::Num(f64::from(row.instance_id2 as u32)),
        Val::Bool(row.map_type == 2),
        Val::Num(f64::from(size)),
        label,
        Val::Num(row.encounters.len() as f64),
        Val::Num(completed as f64),
        Val::Bool(disabled),
        Val::Num(f64::from(row.map_id)),
    ] {
        state.push(value);
    }
}
