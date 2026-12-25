//! WM82 / WM63 D56 common publication rules, bounded to Retail/PTR.
//!
//! Getter miss decisions remain with their producers. No GUID is synthesized.
use crate::lua_api::methods::{
    create_string, create_table, registry_get, registry_set, table_get, table_set, table_set_num,
};
use rilua::Val;
use rilua::vm::{gc::arena::GcRef, state::LuaState, table::Table};

#[cfg(all(test, any(feature = "profile-retail", feature = "client-ptr")))]
#[path = "tooltip_data_tests.rs"]
mod tests;

/// UNKNOWN native protected-failure arity (WM94).
/// EMULATED simulator policy: publish no Lua values, never fabricate line data.
/// Getters opt into this shared seam; it does not rewrite existing miss contracts.
pub(crate) fn unknown_getter_failure() -> rilua::LuaResult<u32> {
    Ok(0)
}

/// Publish a successful string-line result, including an explicit empty table.
pub(crate) fn push_string_lines(state: &mut LuaState, lines: &[String]) {
    let array = create_table(state);
    state.push(array);
    if let Val::Table(array) = array {
        for (index, line) in lines.iter().enumerate() {
            let line = create_string(state, line);
            table_set_num(state, array, (index + 1) as f64, line);
        }
    }
}

pub(crate) fn enabled() -> bool {
    matches!(
        crate::client_profile::ACTIVE,
        crate::client_profile::ClientProfile::Retail | crate::client_profile::ClientProfile::Ptr
    )
}

pub(crate) fn stamp_instance(state: &mut LuaState, tooltip: Val) {
    let counter = match registry_get(state, "__tooltip_data_instance_counter") {
        Val::Num(counter) => counter + 1.0,
        _ => 1.0,
    };
    registry_set(state, "__tooltip_data_instance_counter", Val::Num(counter));
    table_set(state, tooltip, "dataInstanceID", Val::Num(counter));
    if table_get(state, tooltip, "id") == Val::Num(0.0) {
        table_set(state, tooltip, "id", Val::Nil);
    }
}

/// EMULATED input seam: scenario colors are floats, not native packed bytes.
/// Round to the nearest saturated byte. D56 establishes byte-to-float output,
/// not the native float-to-byte rule. Keep that uncertainty in this one seam.
fn scenario_color_byte(value: f64) -> u8 {
    (value.clamp(0.0, 1.0) * 255.0).round() as u8
}

// VERIFIED (70688/70707): compare the entire left ARGB word, with error first.
// INFERRED: the simulator's named color globals supply the comparison words.
pub(crate) fn classify_line_type(
    state: &mut LuaState,
    line_type: f64,
    left_color: Option<(f64, f64, f64, f64)>,
) -> f64 {
    if line_type != 0.0 {
        return line_type;
    }
    let Some(color) = left_color else {
        return line_type;
    };
    let word = scenario_argb(color);
    if word == named_argb(state, "ERROR_COLOR") {
        41.0
    } else if word == named_argb(state, "DISABLED_FONT_COLOR") {
        42.0
    } else {
        line_type
    }
}

fn named_argb(state: &mut LuaState, name: &str) -> u32 {
    const MISSING_COLOR: u32 = 0xffff00ff;
    crate::lua_api::global_colors::client_color_argb(state, name).unwrap_or(MISSING_COLOR)
}

fn scenario_argb((r, g, b, a): (f64, f64, f64, f64)) -> u32 {
    u32::from_be_bytes([a, r, g, b].map(scenario_color_byte))
}

fn packed_component(value: f64) -> f64 {
    f64::from(f32::from(scenario_color_byte(value)) * (1.0_f32 / 255.0))
}

/// Keep the existing ColorMixin factory, but publish only the D56 RGB fields.
/// Complete native ColorMixin contents are UNKNOWN (D56).
pub(crate) fn publish_rgb(state: &mut LuaState, color: Val, rgb: (f64, f64, f64)) {
    table_set(state, color, "r", Val::Num(packed_component(rgb.0)));
    table_set(state, color, "g", Val::Num(packed_component(rgb.1)));
    table_set(state, color, "b", Val::Num(packed_component(rgb.2)));
    table_set(state, color, "a", Val::Nil);
}

/// Empty text is supplied; absent text publishes neither a text nor a color key.
pub(crate) fn publish_side(
    state: &mut LuaState,
    line: Val,
    right: bool,
    text: Option<&str>,
    color: Val,
) {
    let Some(text) = text else {
        return;
    };
    let (text_key, color_key) = if right {
        ("rightText", "rightColor")
    } else {
        ("leftText", "leftColor")
    };
    let value = create_string(state, text);
    table_set(state, line, text_key, value);
    table_set(state, line, color_key, color);
}

/// A second identity assignment appends a nested block, never replaces identity.
/// Eligibility for invoking a second assignment is getter-specific and UNKNOWN.
pub(crate) fn assign_identity(
    state: &mut LuaState,
    tooltip: Val,
    tooltip_type: f64,
    id: u32,
    left_color: Val,
) {
    if table_get(state, tooltip, "type") == Val::Nil {
        table_set(state, tooltip, "type", Val::Num(tooltip_type));
        if id != 0 {
            table_set(state, tooltip, "id", Val::Num(f64::from(id)));
        }
        return;
    }
    let Val::Table(lines) = table_get(state, tooltip, "lines") else {
        return;
    };
    let index = line_count(state, lines) + 1;
    store_nested_line(state, lines, index, tooltip_type, id, left_color);
}

/// Puts the nested block of a second identity before the content lines. A macro shows its
/// spell or item this way (clean room answer 243 section 2).
pub(crate) fn insert_first_nested_line(
    state: &mut LuaState,
    tooltip: Val,
    tooltip_type: f64,
    id: u32,
) {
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

fn line_count(state: &LuaState, lines: GcRef<Table>) -> i64 {
    let mut count = 0;
    while state
        .gc
        .tables
        .get(lines)
        .is_some_and(|table| table.get_int(count + 1) != Val::Nil)
    {
        count += 1;
    }
    count
}

/// Line type `NestedBlock` (19) with an empty text, the shown type and its ID if not 0.
fn store_nested_line(
    state: &mut LuaState,
    lines: GcRef<Table>,
    index: i64,
    tooltip_type: f64,
    id: u32,
    left_color: Val,
) {
    let line = create_table(state);
    if let Some(table) = state.gc.tables.get_mut(lines) {
        table
            .raw_set(Val::Num(index as f64), line, &state.gc.string_arena)
            .expect("valid line index");
    }
    state.gc.barrier_back(lines);
    table_set(state, line, "type", Val::Num(19.0));
    publish_side(state, line, false, Some(""), left_color);
    table_set(state, line, "tooltipType", Val::Num(tooltip_type));
    if id != 0 {
        table_set(state, line, "tooltipID", Val::Num(f64::from(id)));
    }
}
