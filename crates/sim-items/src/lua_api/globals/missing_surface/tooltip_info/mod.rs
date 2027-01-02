pub(crate) use sim_base::lua_api::globals::missing_surface::tooltip_info::global_text;
pub mod aura_lines;
pub mod builders;
pub mod cooldown_text;
pub mod enchantment_line;
pub mod heirloom_line;
pub mod item_collection_lines;
pub mod item_condition_lines;
pub mod item_detail_lines;
pub mod item_effect_lines;
pub mod item_level_line;
pub mod item_set_lines;
pub mod item_stat_lines;
pub mod item_state_lines;
#[cfg(feature = "client-mists")]
mod mists_currency;
pub mod probes;
pub mod recipe_rank;
pub mod resolved_action;
pub mod socket_lines;
pub mod sources;
pub mod spell;
pub mod spell_cast_row;
pub mod spell_cooldown_lines;
pub mod spell_cost_range;
pub mod spell_requirement_lines;
pub mod trait_entry;
pub mod unit;
mod unit_rows;
pub mod use_requirement_lines;
use crate::lua_api::methods::call_function_state;
use crate::lua_api::methods::create_string;
use crate::lua_api::methods::table_get;
use crate::lua_api::methods::table_set;
use crate::lua_api::methods::val_to_string;
use crate::lua_bridge::table_set_rust_fn_static;
pub(crate) use builders::OwnedPresentation;
pub(crate) use builders::build_item_interaction_cleansing_tooltip;
pub(crate) use builders::build_quest_party_progress_tooltip;
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;
use rilua::{LuaResult, Val};
pub(crate) use sources::tooltip_for_currency;

/// Publish an unpopulated GetItemByID result for an initial catalog miss.
#[cfg(feature = "retail-12-0-5")]
pub fn tooltip_for_missing_item_by_id(state: &mut LuaState) -> rilua::Val {
    let tooltip = builders::empty_tooltip(state, super::TOOLTIP_TYPE_ITEM);
    builders::stamp_data_instance(state, tooltip);
    tooltip
}

/// Feed a merchant currency cost through the existing currency payload builder.
/// The native cost getter passes an explicit zero quantity rather than the
/// extended-cost amount (decomp Round 6 §2c), so the record's identity is the
/// only composition input this path supplies. A currency identity with no
/// resident currency row keeps the verified type-5 identity and publishes no
/// lines, because the native post-title rows are UNKNOWN.
///
/// Forever's documented currency-cost getter uses the Retail producer by inference.
#[cfg(modern_retail_api)]
pub fn tooltip_for_cost_currency(state: &mut LuaState, currency_id: u32) -> LuaResult<Val> {
    let currency = {
        let sim = crate::lua_api::methods::borrow_state(state)?;
        i32::try_from(currency_id)
            .ok()
            .and_then(|id| sim.currency_info.get(&id))
            .cloned()
    };
    if let Some(currency) = currency {
        return Ok(sources::tooltip_for_currency_title(
            state,
            currency.currency_id,
            &currency.name,
            currency.quality,
            0,
        ));
    }
    let saved_top = state.top;
    let tooltip =
        builders::create_identified_tooltip(state, super::TOOLTIP_TYPE_CURRENCY, currency_id);
    state.push(tooltip);
    builders::stamp_data_instance(state, tooltip);
    state.top = saved_top;
    Ok(tooltip)
}

/// Item quality color shared by item names, conduit rows, and keystone titles.
pub fn item_quality_color(quality: u8) -> (f64, f64, f64) {
    builders::item_quality_color(quality)
}

/// Feed the selected totem's text through the existing tooltip publication path.
pub(crate) fn tooltip_for_totem_text(
    state: &mut LuaState,
    name: &str,
    remaining: &str,
) -> LuaResult<rilua::Val> {
    builders::tooltip_for_totem_text(state, name, remaining)
}

/// Bounded custom payload identity for getters that compose their own lines.
/// The shared D56 stamp stays in one place; the caller supplies the declared
/// `Enum.TooltipDataType` and, when the getter has one, its identity id.
pub fn compose_tooltip(state: &mut LuaState, tooltip_type: f64, id: Option<f64>) -> Val {
    let tooltip = builders::empty_tooltip(state, tooltip_type);
    if let Some(id) = id {
        table_set(state, tooltip, "id", Val::Num(id));
    }
    builders::stamp_data_instance(state, tooltip);
    tooltip
}

/// Append one line after the payload's current last line.
pub fn append_line(
    state: &mut LuaState,
    tooltip: Val,
    line_type: f64,
    text: &str,
    color: Option<(f64, f64, f64)>,
) -> Val {
    append_line_with_right(state, tooltip, line_type, text, color, None, None)
}

/// Append one double line (left and right text) after the current last line.
pub(crate) fn append_double_line(
    state: &mut LuaState,
    tooltip: Val,
    line_type: f64,
    left_text: &str,
    left_color: Option<(f64, f64, f64)>,
    right_text: &str,
    right_color: Option<(f64, f64, f64)>,
) -> Val {
    append_line_with_right(
        state,
        tooltip,
        line_type,
        left_text,
        left_color,
        Some(right_text),
        right_color,
    )
}

pub fn append_line_with_right(
    state: &mut LuaState,
    tooltip: Val,
    line_type: f64,
    left_text: &str,
    left_color: Option<(f64, f64, f64)>,
    right_text: Option<&str>,
    right_color: Option<(f64, f64, f64)>,
) -> Val {
    let saved_top = state.top;
    state.push(tooltip);
    let lines = table_get(state, tooltip, "lines");
    let index = next_line_index(state, lines);
    let line =
        builders::push_tooltip_line(state, lines, index, line_type, left_text, left_color, false);
    if let Some(right_text) = right_text {
        publish_right_side(state, line, right_text, right_color);
    }
    state.top = saved_top;
    line
}

/// Give a row its right text. The caller keeps the row alive.
fn publish_right_side(
    state: &mut LuaState,
    line: Val,
    right_text: &str,
    right_color: Option<(f64, f64, f64)>,
) {
    let saved_top = state.top;
    if builders::uses_modern_tooltip_data() {
        let rgb = right_color.unwrap_or_else(|| builders::normal_color(state));
        let color = builders::color_table(state, rgb.0, rgb.1, rgb.2, 1.0);
        state.push(color);
        crate::c_api::tooltip_data::publish_rgb(state, color, rgb);
        crate::c_api::tooltip_data::publish_side(state, line, true, Some(right_text), color);
    } else {
        let text = create_string(state, right_text);
        table_set(state, line, "rightText", text);
        builders::publish_legacy_color(state, line, "rightColor", right_color);
    }
    state.top = saved_top;
}

fn next_line_index(state: &mut LuaState, lines: Val) -> i64 {
    let Val::Table(lines_ref) = lines else {
        return 1;
    };
    let mut index = 1;
    while state
        .gc
        .tables
        .get(lines_ref)
        .is_some_and(|table| table.get_int(index) != Val::Nil)
    {
        index += 1;
    }
    index
}

/// Format a pinned global string with one numeric argument.
pub fn format_global_numeric(state: &mut LuaState, key: &str, value: f64) -> LuaResult<String> {
    let template = crate::c_api::global_val(state, key);
    let formatter = crate::c_api::global_val(state, "format");
    let formatted = call_function_state(state, formatter, &[template, Val::Num(value)])?;
    val_to_string(state, formatted)
        .ok_or_else(|| rilua::runtime_error(format!("localized formatter did not return {key}")))
}

/// Format a pinned global string with two numeric arguments (for example
/// `TOOLTIP_TALENT_RANK`, which carries a current and a maximum rank).
pub fn format_global_pair(
    state: &mut LuaState,
    key: &str,
    first: f64,
    second: f64,
) -> LuaResult<String> {
    let template = crate::c_api::global_val(state, key);
    let formatter = crate::c_api::global_val(state, "format");
    let formatted = call_function_state(
        state,
        formatter,
        &[template, Val::Num(first), Val::Num(second)],
    )?;
    val_to_string(state, formatted)
        .ok_or_else(|| rilua::runtime_error(format!("localized formatter did not return {key}")))
}

/// Format a pinned global string with one text argument.
pub fn format_global_text(state: &mut LuaState, key: &str, value: &str) -> LuaResult<String> {
    format_global_texts(state, key, &[value])
}

/// Format a pinned global string with text arguments.
pub fn format_global_texts(
    state: &mut LuaState,
    key: &str,
    values: &[impl AsRef<str>],
) -> LuaResult<String> {
    let formatter = crate::c_api::global_val(state, "format");
    let mut arguments = vec![crate::c_api::global_val(state, key)];
    for value in values {
        arguments.push(create_string(state, value.as_ref()));
    }
    let formatted = call_function_state(state, formatter, &arguments)?;
    val_to_string(state, formatted)
        .ok_or_else(|| rilua::runtime_error(format!("localized formatter did not return {key}")))
}

/// Client color row as RGB, or `None` when the client has no such color.
pub fn named_color(state: &mut LuaState, key: &str) -> Option<(f64, f64, f64)> {
    builders::client_color(state, key.as_bytes())
}

/// `text` in the color code of a named color.
fn colored_text(state: &mut LuaState, text: &str, color: &str) -> Option<String> {
    let (red, green, blue) = named_color(state, color)?;
    let [red, green, blue] = [red, green, blue].map(|part| (part * 255.0).round() as u8);
    Some(format!("|cff{red:02x}{green:02x}{blue:02x}{text}|r"))
}

pub type TooltipScriptFn = fn(&mut LuaState) -> LuaResult<u32>;

pub fn register_tooltip_methods(
    state: &mut LuaState,
    table_ref: GcRef<Table>,
    entries: &[(&'static str, TooltipScriptFn)],
) -> LuaResult<()> {
    for &(name, func) in entries {
        table_set_rust_fn_static(state, table_ref, name, func)?;
    }
    Ok(())
}
