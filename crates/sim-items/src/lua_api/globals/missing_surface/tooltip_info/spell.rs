use super::super::{
    LINE_TYPE_ITEM_NAME, LINE_TYPE_SPELL_DESCRIPTION, LINE_TYPE_SPELL_NAME, TOOLTIP_TYPE_ITEM,
    TOOLTIP_TYPE_SPELL,
};
use super::builders::client_color_or_fallback;
use super::builders::create_identified_tooltip;
use super::builders::empty_tooltip;
use super::builders::item_quality_color;
use super::builders::push_tooltip_line;
use super::builders::stamp_data_instance;
use super::cooldown_text::cooldown_text;
use super::spell_cost_range::CostRangeRow;
use crate::c_api::item_spell::item_cast::item_cooldown_left_ms;
use crate::lua_api::methods::{borrow_state, create_string_bytes, table_get, table_set};
use crate::lua_bridge::stack_val;
use crate::spell_lookup::get_spell_name;
use crate::spells;
use rilua::Val;
use rilua::vm::state::LuaState;

const SPELL_TOOLTIP_WORD_WRAP_MIN_WIDTH: f64 = 240.0;

pub fn push_highlight_spell_line(state: &mut LuaState, lines: Val, index: i64, text: &str) -> Val {
    let color = highlight_color(state);
    push_tooltip_line(state, lines, index, 0.0, text, Some(color), false)
}

pub fn push_spell_name_line(state: &mut LuaState, lines: Val, index: i64, text: &str) {
    let color = highlight_color(state);
    push_tooltip_line(
        state,
        lines,
        index,
        LINE_TYPE_SPELL_NAME,
        text,
        Some(color),
        false,
    );
}

/// Lua gets the exact bytes of the client, also the first ones of a character that the cut breaks.
pub fn append_bytes(state: &mut LuaState, line: Val, bytes: &[u8]) {
    if bytes.is_empty() {
        return;
    }
    let Val::Str(text) = table_get(state, line, "leftText") else {
        return;
    };
    let Some(mut whole) = state
        .gc
        .string_arena
        .get(text)
        .map(|text| text.data().to_vec())
    else {
        return;
    };
    whole.extend_from_slice(bytes);
    let whole = create_string_bytes(state, &whole);
    table_set(state, line, "leftText", whole);
}

pub(super) fn highlight_color(state: &mut LuaState) -> (f64, f64, f64) {
    spell_color(state, b"HIGHLIGHT_FONT_COLOR", (1.0, 1.0, 1.0))
}

pub(super) fn spell_color(
    state: &mut LuaState,
    color_name: &[u8],
    fallback: (f64, f64, f64),
) -> (f64, f64, f64) {
    std::str::from_utf8(color_name)
        .ok()
        .and_then(|name| crate::lua_api::global_colors::client_color_rgb(state, name))
        .unwrap_or(fallback)
}

pub fn tooltip_line_count(state: &LuaState, lines: Val) -> i64 {
    let Val::Table(lines_ref) = lines else {
        return 0;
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
    index - 1
}

/// The subtext of the spell, for example `Rank 2`, on the right of the name row. VERIFIED for a stance
/// on Retail (clean room answer 401). UNKNOWN: its color.
pub fn add_subtext(state: &mut LuaState, tooltip: Val, spell_id: u32) {
    let subtext = spells::get_spell(spell_id)
        .map(|spell| spell.subtext)
        .filter(|subtext| !subtext.is_empty());
    let Some(subtext) = subtext else { return };
    let lines = table_get(state, tooltip, "lines");
    let Val::Table(rows) = lines else { return };
    let Some(name_row) = state.gc.tables.get(rows).map(|rows| rows.get_int(1)) else {
        return;
    };
    let color = Some(client_color_or_fallback(
        state,
        b"DISABLED_FONT_COLOR",
        (0.5, 0.5, 0.5),
    ));
    super::publish_right_side(state, name_row, subtext, color);
}

pub fn read_spell_tooltip_input(
    state: &LuaState,
    spell_id: u32,
) -> crate::c_api::spell_tooltip::SpellTooltipInput {
    let sim = borrow_state(state).expect("spell tooltip requires simulator state");
    sim.spell_tooltip_inputs
        .get(&spell_id)
        .cloned()
        .unwrap_or_default()
}

pub fn push_replacement_spell_line(
    state: &mut LuaState,
    lines: Val,
    index: i64,
    spell_id: u32,
) -> rilua::LuaResult<i64> {
    if spell_id == 0 {
        return Ok(index);
    }
    let Some(replaced) = get_spell_name(spell_id) else {
        return Ok(index);
    };
    let text = super::format_global_text(state, "REPLACES_SPELL", replaced)?;
    let color = spell_color(state, b"NORMAL_FONT_COLOR", (1.0, 0.82, 0.0));
    push_tooltip_line(state, lines, index, 0.0, &text, Some(color), false);
    Ok(index + 1)
}

pub fn push_azerite_annotation_line(
    state: &mut LuaState,
    lines: Val,
    index: i64,
    input: &crate::c_api::spell_tooltip::SpellTooltipInput,
) -> i64 {
    let Some(text) = input
        .azerite_annotation
        .as_deref()
        .filter(|text| !text.is_empty())
    else {
        return index;
    };
    let color = spell_color(state, b"AZERITE_ESSENCE_COLOR", (1.0, 0.82, 0.0));
    push_tooltip_line(state, lines, index, 0.0, text, Some(color), false);
    index + 1
}

pub fn push_highlight_pair(
    state: &mut LuaState,
    lines: Val,
    index: i64,
    left: &str,
    right: Option<&str>,
) {
    let line = push_highlight_spell_line(state, lines, index, left);
    if let Some(right) = right {
        // The parent line already roots its color before any further Lua allocation.
        let color = table_get(state, line, "leftColor");
        crate::c_api::tooltip_data::publish_side(state, line, true, Some(right), color);
    }
}

pub fn push_cost_range_lines(
    state: &mut LuaState,
    lines: Val,
    first_line: i64,
    rows: Vec<CostRangeRow>,
) -> i64 {
    let mut index = first_line;
    for row in rows {
        push_highlight_pair(state, lines, index, &row.left, row.right.as_deref());
        index += 1;
    }
    index
}

/// `1.5 sec cast` or `1 min cast`.
pub fn cast_time_text(state: &mut LuaState, cast_ms: i32) -> rilua::LuaResult<String> {
    let (token, divisor) = if cast_ms < 60000 {
        ("SPELL_CAST_TIME_SEC", 1000.0)
    } else {
        ("SPELL_CAST_TIME_MIN", 60000.0)
    };
    super::format_global_numeric(state, token, f64::from(cast_ms) / divisor)
}

pub fn shows_button_details(sim: &crate::lua_api::SimState) -> bool {
    sim.cvars.get_bool("UberTooltips")
}

/// The options of `GetSpellByID` behind the spell and `isPet`.
#[derive(Clone, Copy)]
pub struct SpellQueryOptions {
    pub shows_subtext: bool,
    pub dont_override: bool,
    pub is_link: bool,
}

impl SpellQueryOptions {
    pub fn from_arguments(state: &LuaState) -> Self {
        let is_set = |position| stack_val(state, position).is_truthy();
        Self {
            shows_subtext: is_set(3),
            dont_override: is_set(4),
            is_link: is_set(6),
        }
    }
}

pub fn effective_spell_id(state: &LuaState, spell_id: u32, dont_override: bool) -> u32 {
    if dont_override {
        return spell_id;
    }
    let Ok(sim) = borrow_state(state) else {
        return spell_id;
    };
    let input = sim.spell_tooltip_inputs.get(&spell_id);
    input
        .and_then(|input| input.resolved_spell_id)
        .filter(|id| *id != 0)
        .unwrap_or_else(|| crate::c_api::spell_overrides::replacement(&sim, spell_id))
}
pub const LINE_TYPE_TOY_NAME: f64 = 24.0;
pub const LINE_TYPE_TOY_EFFECT: f64 = 26.0;
const LINE_TYPE_TOY_DURATION: f64 = 27.0;

/// Retail, PTR and Forever show a collected toy with its toy data.
pub fn is_collected_toy(state: &LuaState, item_id: u32) -> bool {
    crate::client_profile::ACTIVE.shares_retail_12_api()
        && collected_toy_name(state, item_id).is_some()
}

pub fn collected_toy_name(state: &LuaState, item_id: u32) -> Option<String> {
    let sim = borrow_state(state).ok()?;
    sim.world
        .toys
        .iter()
        .find(|toy| toy.item_id == item_id && toy.is_collected)
        .map(|toy| toy.name.clone())
}

pub fn append_toy_cooldown(state: &mut LuaState, lines: Val, item_id: u32) {
    let left = borrow_state(state)
        .ok()
        .and_then(|sim| item_cooldown_left_ms(&sim, item_id));
    let Some(text) = left.and_then(|left| cooldown_text(state, "ITEM_COOLDOWN_TIME", left)) else {
        return;
    };
    let index = tooltip_line_count(state, lines) + 1;
    push_tooltip_line(
        state,
        lines,
        index,
        LINE_TYPE_TOY_DURATION,
        &text,
        None,
        false,
    );
}

pub fn tooltip_for_named_toy(state: &mut LuaState, item_id: u32) -> Val {
    let toy_name = borrow_state(state).ok().and_then(|st| {
        st.world
            .toys
            .iter()
            .find(|toy| toy.item_id == item_id)
            .map(|toy| toy.name.clone())
    });
    let Some(toy_name) = toy_name else {
        return empty_tooltip(state, TOOLTIP_TYPE_ITEM);
    };

    build_named_toy_tooltip(state, item_id, &toy_name)
}

fn build_named_toy_tooltip(state: &mut LuaState, item_id: u32, toy_name: &str) -> Val {
    let saved_top = state.top;
    let tooltip = create_identified_tooltip(state, TOOLTIP_TYPE_ITEM, item_id);
    state.push(tooltip);
    stamp_data_instance(state, tooltip);
    let lines = table_get(state, tooltip, "lines");
    push_tooltip_line(
        state,
        lines,
        1,
        LINE_TYPE_ITEM_NAME,
        toy_name,
        Some(item_quality_color(1)),
        false,
    );
    state.top = saved_top;
    tooltip
}

pub fn find_mount_name_for_spell(state: &mut LuaState, spell_id: u32) -> Option<String> {
    borrow_state(state).ok().and_then(|st| {
        st.world
            .mounts
            .iter()
            .find(|mount| mount.spell_id == spell_id)
            .map(|mount| mount.name.clone())
    })
}

pub fn build_mount_tooltip(state: &mut LuaState, spell_id: u32, mount_name: &str) -> Val {
    let saved_top = state.top;
    let tooltip = create_identified_tooltip(state, TOOLTIP_TYPE_SPELL, spell_id);
    state.push(tooltip);
    stamp_data_instance(state, tooltip);
    let lines = table_get(state, tooltip, "lines");
    push_tooltip_line(
        state,
        lines,
        1,
        LINE_TYPE_SPELL_NAME,
        mount_name,
        None,
        false,
    );
    push_tooltip_line(
        state,
        lines,
        2,
        LINE_TYPE_SPELL_DESCRIPTION,
        "Summons this mount.",
        None,
        true,
    );
    set_spell_tooltip_width_hint(state, tooltip);
    state.top = saved_top;
    tooltip
}

pub fn set_spell_tooltip_width_hint(state: &mut LuaState, tooltip: Val) {
    table_set(
        state,
        tooltip,
        "wordWrapMinWidth",
        Val::Num(SPELL_TOOLTIP_WORD_WRAP_MIN_WIDTH),
    );
}

#[cfg(any(feature = "client-mists", modern_retail_api))]
pub fn spell_id_for_talent_id(state: &LuaState, talent_id: u32) -> Option<u32> {
    let selected_entry_id = borrow_state(state)
        .ok()
        .and_then(|sim| sim.talents.node_selections.get(&talent_id).copied());
    crate::c_api::talent_spell::spell_id_for_talent(talent_id, selected_entry_id)
}
