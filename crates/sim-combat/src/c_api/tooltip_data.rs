//! WM82 / WM63 D56 common publication rules, bounded to Retail/PTR.
//!
//! Getter miss decisions remain with their producers. No GUID is synthesized.
use crate::lua_api::methods::create_string;
use crate::lua_api::methods::create_table;
use crate::lua_api::methods::table_get;
use crate::lua_api::methods::table_set_num;
use rilua::Val;
use rilua::vm::state::LuaState;
use sim_base::c_api::tooltip_data::line_count;
use sim_base::c_api::tooltip_data::store_nested_line;

/// Publish a successful string-line result, including an explicit empty table.
pub fn push_string_lines(state: &mut LuaState, lines: &[String]) {
    let array = create_table(state);
    state.push(array);
    if let Val::Table(array) = array {
        for (index, line) in lines.iter().enumerate() {
            let line = create_string(state, line);
            table_set_num(state, array, (index + 1) as f64, line);
        }
    }
}

/// Puts the nested block of a second identity before the content lines. A macro shows its
/// spell or item this way (clean room answer 243 section 2).
pub fn insert_first_nested_line(state: &mut LuaState, tooltip: Val, tooltip_type: f64, id: u32) {
    let Val::Table(lines) = table_get(state, tooltip, "lines") else {
        return;
    };
    for index in (1..=line_count(state, lines)).rev() {
        let line = state.gc.tables.get(lines).map(|table| table.get_int(index));
        let line = line.unwrap_or(Val::Nil);
        table_set_num(state, lines, (index + 1) as f64, line);
    }
    store_nested_line(state, lines, 1, tooltip_type, id, Val::Nil);
}
