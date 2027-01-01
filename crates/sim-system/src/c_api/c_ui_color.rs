use crate::lua_api::methods::{table_set_num, table_set_static};
use rilua::LuaResult;
use rilua::Val;
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;
pub(crate) use sim_base::c_api::c_ui_color::channels_from_packed_color;
use sim_base::c_api::c_ui_color::color_with_members;
pub(crate) use sim_base::c_api::c_ui_color::copy_mixin_members;
pub(crate) use sim_base::c_api::c_ui_color::find_color_mixin;
pub(crate) use sim_base::c_api::c_ui_color::new_color;
pub(crate) use sim_base::c_api::c_ui_color::new_color_from_values;

use sim_data_profile::global_colors::GLOBAL_COLORS;
use sim_data_profile::global_colors_retail::GlobalColorRow;

pub fn get_colors(state: &mut LuaState) -> LuaResult<u32> {
    let rows = GLOBAL_COLORS;
    let output_ref = state.gc.alloc_table(Table::with_sizes(rows.len(), 0));
    let output = Val::Table(output_ref);
    let stack_top = state.top;
    state.push(output);

    if !rows.is_empty() {
        let mixin = find_color_mixin(state)?;
        for (index, row) in rows.iter().enumerate() {
            append_color_record(state, output_ref, index, mixin, row)?;
            state.top = stack_top + 1;
        }
    }

    state.top = stack_top;
    state.push(output);
    Ok(1)
}

fn append_color_record(
    state: &mut LuaState,
    output: GcRef<Table>,
    index: usize,
    mixin: GcRef<Table>,
    row: &GlobalColorRow,
) -> LuaResult<()> {
    let channels = channels_from_packed_color(row.packed_color).map(Val::Num);
    let color = color_with_members(state, Some(mixin), channels);
    state.push(color);

    let record_ref = state.gc.alloc_table(Table::with_sizes(0, 2));
    let record = Val::Table(record_ref);
    state.push(record);
    let tag = Val::Str(state.gc.intern_string_static(row.base_tag.as_bytes()));
    table_set_static(state, record, "baseTag", tag);
    table_set_static(state, record, "color", color);
    table_set_num(state, output, (index + 1) as f64, record);
    Ok(())
}

#[cfg(feature = "client-wowforever")]
pub fn get_forever_colors(state: &mut LuaState) -> LuaResult<u32> {
    let rows = crate::lua_api::methods::borrow_state(state)?
        .supplied_ui_colors
        .clone()
        .unwrap_or_default();
    let output = state.gc.alloc_table(Table::with_sizes(rows.len(), 0));
    state.push(Val::Table(output));
    let top = state.top;
    for (index, (tag, rgba)) in rows.iter().enumerate() {
        append_forever_color(state, output, index, tag, *rgba)?;
        state.top = top;
    }
    Ok(1)
}

#[cfg(feature = "client-wowforever")]
fn append_forever_color(
    state: &mut LuaState,
    output: GcRef<Table>,
    index: usize,
    tag: &str,
    rgba: [f64; 4],
) -> LuaResult<()> {
    let color = new_color(state, rgba);
    state.push(color);
    let record = Val::Table(state.gc.alloc_table(Table::with_sizes(0, 2)));
    state.push(record);
    let tag = Val::Str(state.gc.intern_string(tag.as_bytes()));
    table_set_static(state, record, "baseTag", tag);
    table_set_static(state, record, "color", color);
    table_set_num(state, output, (index + 1) as f64, record);
    Ok(())
}
