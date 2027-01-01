use super::super::set_table_array;
use crate::lua_api::methods::call_function_state;
use crate::lua_api::methods::create_string;
use crate::lua_api::methods::create_table;
use crate::lua_api::methods::table_get;
use crate::lua_api::methods::table_set;
use crate::lua_api::methods::val_to_string;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

pub fn color_table(state: &mut LuaState, r: f64, g: f64, b: f64, a: f64) -> Val {
    crate::c_api::c_ui_color::new_color(state, [r, g, b, a])
}

pub fn uses_modern_tooltip_data() -> bool {
    crate::c_api::tooltip_data::enabled()
}

/// D56 builder initialization assigns the next `dataInstanceID` when a producer opts in.
pub fn stamp_data_instance(state: &mut LuaState, tooltip: Val) {
    if !uses_modern_tooltip_data() {
        return;
    }
    crate::c_api::tooltip_data::stamp_instance(state, tooltip);
}

/// VERIFIED (R88o.2 q1): serialize an unresolved conversion result without an item identity.
pub fn build_unresolved_conversion_item_tooltip(state: &mut LuaState) -> Val {
    let saved_top = state.top;
    let tooltip = create_table(state);
    state.push(tooltip);
    let lines = create_table(state);
    table_set(state, tooltip, "lines", lines);
    stamp_data_instance(state, tooltip);

    if let Some(text) = super::global_text(state, "RETRIEVING_ITEM_INFO") {
        let line = create_table(state);
        set_table_array(state, lines, 1, line);
        table_set(state, line, "type", Val::Num(41.0));
        let text = create_string(state, &text);
        table_set(state, line, "leftText", text);

        let rgb = client_color(state, b"ERROR_COLOR").unwrap_or((1.0, 0.0, 1.0));
        let color = color_table(state, rgb.0, rgb.1, rgb.2, 1.0);
        for (key, value) in [("r", rgb.0), ("g", rgb.1), ("b", rgb.2)] {
            table_set(state, color, key, Val::Num(value));
        }
        table_set(state, color, "a", Val::Nil);
        table_set(state, line, "leftColor", color);
    }

    state.top = saved_top;
    tooltip
}

pub fn client_color(state: &mut LuaState, key: &[u8]) -> Option<(f64, f64, f64)> {
    let name = std::str::from_utf8(key).ok()?;
    crate::lua_api::global_colors::client_color_rgb(state, name)
}

/// `string.format` of `format`, which can have positional specifiers.
pub fn format_text(state: &mut LuaState, format: &str, args: &[Val]) -> LuaResult<String> {
    let format_val = create_string(state, format);
    let globals = Val::Table(state.global);
    let string_table = table_get(state, globals, "string");
    let format_fn = table_get(state, string_table, "format");
    let mut call_args = Vec::with_capacity(args.len() + 1);
    call_args.push(format_val);
    call_args.extend_from_slice(args);
    let formatted = call_function_state(state, format_fn, &call_args)?;
    val_to_string(state, formatted)
        .ok_or_else(|| rilua::runtime_error("string.format did not return a string"))
}
