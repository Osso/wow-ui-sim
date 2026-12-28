use super::super::{
    LINE_TYPE_ITEM_NAME, LINE_TYPE_SPELL_DESCRIPTION, LINE_TYPE_SPELL_NAME, TOOLTIP_TYPE_ITEM,
    TOOLTIP_TYPE_SPELL, TOOLTIP_TYPE_UNIT_AURA,
};
use super::builders::{
    create_identified_tooltip, empty_tooltip, item_quality_color, push_tooltip_line,
    stamp_data_instance, tooltip_for_item_id,
};
use super::cooldown_text::cooldown_text;
use super::spell_cast_row::push_cast_row;
use super::spell_cooldown_lines::{push_cooldown_rows, push_last_row};
use super::spell_cost_range::{
    CostRangeRow, cost_range_rows, push_use_all_row, rows_without_texts,
};
use crate::c_api::item_spell::item_cast::item_cooldown_left_ms;
use crate::lua_api::game_data;
use crate::lua_api::globals::group_queries::unit_name_for;
use crate::lua_api::methods::{borrow_state, create_string_bytes, table_get, table_set};
use crate::lua_api::state::SimState;
use crate::spell_cast_rows::{CastRowRule, cast_row_rules};
use crate::spell_description_resolver::{
    ShownAura, SpellText, TalentRank, client_buffer, resolve_aura_description,
    resolve_tooltip_description, resolve_trait_description,
};
use crate::spell_lookup::{get_spell_name, spell_exists};
use crate::spells;
use rilua::Val;
use rilua::vm::state::LuaState;

const SPELL_TOOLTIP_WORD_WRAP_MIN_WIDTH: f64 = 240.0;

#[derive(Clone, Copy, PartialEq)]
pub(super) enum SpellTooltipSource {
    Direct,
    Link,
    /// A button while CVar `UberTooltips` is 0.
    CompactButton,
    /// The spell of a trait. Its tooltip has no name row.
    Trait {
        /// The spell that the trait replaces, or 0.
        replaced_spell: u32,
        /// The source text in the place of the description of the spell, or an empty text.
        own_text: &'static str,
        talent: TalentRank,
    },
}

impl SpellTooltipSource {
    fn description(&self, sim: &SimState, spell_id: u32) -> SpellText {
        match *self {
            Self::Trait {
                own_text, talent, ..
            } => resolve_trait_description(sim, spell_id, talent, own_text),
            _ => resolve_tooltip_description(sim, spell_id, *self == Self::Link),
        }
    }
}

pub(super) fn push_highlight_spell_line(
    state: &mut LuaState,
    lines: Val,
    index: i64,
    text: &str,
) -> Val {
    let color = highlight_color(state);
    push_tooltip_line(state, lines, index, 0.0, text, Some(color), false)
}

fn push_spell_name_line(state: &mut LuaState, lines: Val, index: i64, text: &str) {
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

/// Return the index of the next row and the spells whose tooltips follow. INFERRED: a spell without a
/// description has no row, instead of a text that the client does not have. `size` is the number of bytes that
/// the client shows of the text.
fn push_spell_description_line(
    state: &mut LuaState,
    lines: Val,
    index: i64,
    description: SpellText,
    size: usize,
) -> (i64, Vec<u32>) {
    if description.text.is_empty() {
        return (index, description.added_spells);
    }
    let (text, broken_character) = client_buffer::cut_characters(&description.text, size);
    let line = push_tooltip_line(
        state,
        lines,
        index,
        LINE_TYPE_SPELL_DESCRIPTION,
        text,
        None,
        true,
    );
    append_bytes(state, line, broken_character);
    (index + 1, description.added_spells)
}

/// Lua gets the exact bytes of the client, also the first ones of a character that the cut breaks.
fn append_bytes(state: &mut LuaState, line: Val, bytes: &[u8]) {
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

pub(super) fn tooltip_line_count(state: &LuaState, lines: Val) -> i64 {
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

pub(super) fn resolved_spell_description(state: &LuaState, spell_id: u32) -> String {
    match borrow_state(state) {
        Ok(sim) => crate::spell_description_resolver::resolve_spell_description(&sim, spell_id),
        Err(_) => "No description available.".to_string(),
    }
}

fn push_spell_tooltip_lines(
    state: &mut LuaState,
    lines: Val,
    first_line: i64,
    spell_id: u32,
    spell_name: &str,
    source: SpellTooltipSource,
) -> rilua::LuaResult<()> {
    if matches!(source, SpellTooltipSource::Trait { .. }) {
        return push_spell_detail_lines(state, lines, first_line, spell_id, source);
    }
    push_spell_name_line(state, lines, first_line, spell_name);
    push_spell_detail_lines(state, lines, first_line + 1, spell_id, source)
}

/// VERIFIED (answer 376): the tooltip of each `$@spelltooltip` follows the description. UNKNOWN: what the client leaves
/// out of it. Here it adds no other tooltip.
fn push_spell_detail_lines(
    state: &mut LuaState,
    lines: Val,
    first_line: i64,
    spell_id: u32,
    source: SpellTooltipSource,
) -> rilua::LuaResult<()> {
    let (index, added_spells) =
        push_rows_to_description(state, lines, first_line, spell_id, source)?;
    let added_source = match source {
        SpellTooltipSource::Trait { .. } => SpellTooltipSource::Direct,
        other => other,
    };
    let index = push_added_tooltips(state, lines, index, &added_spells, added_source)?;
    push_last_row(state, lines, index, spell_id)
}

/// The tooltips of `spells`, one behind the other. Returns the index of the next row.
pub(super) fn push_added_tooltips(
    state: &mut LuaState,
    lines: Val,
    mut index: i64,
    spells: &[u32],
    source: SpellTooltipSource,
) -> rilua::LuaResult<i64> {
    for &added in spells {
        push_spell_name_line(
            state,
            lines,
            index,
            get_spell_name(added).unwrap_or_default(),
        );
        (index, _) = push_rows_to_description(state, lines, index + 1, added, source)?;
        push_last_row(state, lines, index, added)?;
        index = tooltip_line_count(state, lines) + 1;
    }
    Ok(index)
}

fn push_rows_to_description(
    state: &mut LuaState,
    lines: Val,
    first_line: i64,
    spell_id: u32,
    source: SpellTooltipSource,
) -> rilua::LuaResult<(i64, Vec<u32>)> {
    let is_link = source == SpellTooltipSource::Link;
    let is_compact = source == SpellTooltipSource::CompactButton;
    let input = read_spell_tooltip_input(state, spell_id);
    let replaced = replaced_spell(&input, source);
    let mut index = push_replacement_spell_line(state, lines, first_line, replaced)?;
    index = push_azerite_annotation_line(state, lines, index, &input);
    let cost_rows = if is_compact {
        rows_without_texts()
    } else {
        cost_range_rows(state, spell_id)?
    };
    index = push_cost_range_lines(state, lines, index, cost_rows);
    if !is_compact {
        index = push_cast_row(state, lines, index, spell_id, &input, is_link)?;
    }
    index = push_cooldown_rows(state, lines, index, spell_id, is_link)?;
    if is_compact {
        return Ok((index, Vec::new()));
    }
    index = push_use_all_row(state, lines, index, spell_id);
    let description = source.description(&*borrow_state(state)?, spell_id);
    Ok(push_spell_description_line(
        state,
        lines,
        index,
        description,
        client_buffer::TOOLTIP_BYTES,
    ))
}

// R88h194: the name row carries subtext in both modes. The ordinary details
// follow in enhanced mode. Keep the supplied form title and avoid fabricated
// descriptions for spell IDs absent from our catalog.
pub(super) fn append_stance_spell_content(
    state: &mut LuaState,
    tooltip: Val,
    spell_id: u32,
    name: &str,
) -> rilua::LuaResult<()> {
    let lines = table_get(state, tooltip, "lines");
    if !super::uses_stance_spell_content() {
        super::builders::push_plain_line(state, lines, 1, name);
        return Ok(());
    }
    append_stance_title(state, tooltip, spell_id, name);
    if !shows_button_details(&*borrow_state(state)?) {
        // VERIFIED on Retail, INFERRED on PTR and Forever (clean room answer 401, f).
        push_cost_range_lines(state, lines, 2, rows_without_texts());
        return Ok(());
    }
    let has_description = crate::spell_descriptions::get_spell_description(spell_id)
        .is_some_and(|description| !description.is_empty());
    if has_description {
        push_spell_detail_lines(state, lines, 2, spell_id, SpellTooltipSource::Direct)?;
        set_spell_tooltip_width_hint(state, tooltip);
    }
    Ok(())
}

fn append_stance_title(state: &mut LuaState, tooltip: Val, spell_id: u32, name: &str) {
    let subtext = spells::get_spell(spell_id)
        .map(|spell| spell.subtext)
        .filter(|subtext| !subtext.is_empty());
    if let Some(subtext) = subtext {
        super::append_double_line(
            state,
            tooltip,
            LINE_TYPE_SPELL_NAME,
            name,
            None,
            subtext,
            None,
        );
    } else {
        let lines = table_get(state, tooltip, "lines");
        super::builders::push_plain_line(state, lines, 1, name);
    }
}

pub(super) fn read_spell_tooltip_input(
    state: &LuaState,
    spell_id: u32,
) -> crate::c_api::spell_tooltip::SpellTooltipInput {
    let sim = borrow_state(state).expect("spell tooltip requires simulator state");
    sim.spell_tooltip_inputs
        .get(&spell_id)
        .cloned()
        .unwrap_or_default()
}

/// The spell of the row `Replaces ...`, or 0. A trait has it from its definition, and an attribute of the replaced spell
/// hides it (VERIFIED on Retail, PTR and Forever, clean room answer 402).
fn replaced_spell(
    input: &crate::c_api::spell_tooltip::SpellTooltipInput,
    source: SpellTooltipSource,
) -> u32 {
    let (spell_id, is_hidden) = match source {
        SpellTooltipSource::Trait { replaced_spell, .. } => (
            replaced_spell,
            cast_row_rules(replaced_spell).has(CastRowRule::HidesReplaces),
        ),
        _ => (input.overrides_spell_id, input.suppress_replacement),
    };
    if is_hidden { 0 } else { spell_id }
}

fn push_replacement_spell_line(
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

fn push_azerite_annotation_line(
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

pub(super) fn push_highlight_pair(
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

fn push_cost_range_lines(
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
pub(crate) fn cast_time_text(state: &mut LuaState, cast_ms: i32) -> rilua::LuaResult<String> {
    let (token, divisor) = if cast_ms < 60000 {
        ("SPELL_CAST_TIME_SEC", 1000.0)
    } else {
        ("SPELL_CAST_TIME_MIN", 60000.0)
    };
    super::format_global_numeric(state, token, f64::from(cast_ms) / divisor)
}

pub(super) fn append_spell_to_tooltip(
    state: &mut LuaState,
    tooltip: Val,
    spell_id: u32,
) -> rilua::LuaResult<()> {
    let Some(name) = get_spell_name(spell_id) else {
        return Ok(());
    };
    let saved_top = state.top;
    state.push(tooltip);
    let lines = table_get(state, tooltip, "lines");
    let first_line = tooltip_line_count(state, lines) + 1;
    let result = push_spell_tooltip_lines(
        state,
        lines,
        first_line,
        spell_id,
        name,
        SpellTooltipSource::Direct,
    );
    state.top = saved_top;
    result
}

pub(super) fn tooltip_for_spell_id(state: &mut LuaState, spell_id: u32) -> Val {
    tooltip_for_spell_options(state, spell_id, false, false)
}

/// The spell of an action, macro or possession button. CVar `UberTooltips` 0 leaves out the costs and
/// the range (VERIFIED, clean room answer 321, G1), the cast row (answer 314) and `Uses 100% mana`
/// (answer 325, E). INFERRED from the stance button: also the description.
pub(crate) fn tooltip_for_button_spell(state: &mut LuaState, spell_id: u32) -> Val {
    let has_details = borrow_state(state).is_ok_and(|sim| shows_button_details(&sim));
    let source = if has_details {
        SpellTooltipSource::Direct
    } else {
        SpellTooltipSource::CompactButton
    };
    let effective = effective_spell_id(state, spell_id, false);
    tooltip_for_spell_source(state, effective, source)
}

fn shows_button_details(sim: &crate::lua_api::SimState) -> bool {
    sim.cvars.get_bool("UberTooltips")
}

pub(super) fn tooltip_for_spell_options(
    state: &mut LuaState,
    spell_id: u32,
    dont_override: bool,
    is_link: bool,
) -> Val {
    let effective = effective_spell_id(state, spell_id, dont_override);
    tooltip_for_spell_source(state, effective, query_source(is_link))
}

/// The result of `GetSpellByID`. An unknown spell gives no value on Retail, PTR and Forever
/// (VERIFIED, clean room answer 238).
pub(super) fn tooltip_for_spell_query(
    state: &mut LuaState,
    spell_id: u32,
    dont_override: bool,
    is_link: bool,
) -> Option<Val> {
    let effective = effective_spell_id(state, spell_id, dont_override);
    let has_result = !crate::client_profile::ACTIVE.shares_retail_12_api()
        || crate::spell_lookup::spell_exists(effective);
    has_result.then(|| tooltip_for_spell_source(state, effective, query_source(is_link)))
}

fn effective_spell_id(state: &LuaState, spell_id: u32, dont_override: bool) -> u32 {
    if dont_override {
        return spell_id;
    }
    borrow_state(state)
        .ok()
        .and_then(|sim| {
            sim.spell_tooltip_inputs
                .get(&spell_id)
                .and_then(|input| input.resolved_spell_id)
        })
        .filter(|id| *id != 0)
        .unwrap_or(spell_id)
}

fn query_source(is_link: bool) -> SpellTooltipSource<'static> {
    if is_link {
        SpellTooltipSource::Link
    } else {
        SpellTooltipSource::Direct
    }
}

pub(super) fn tooltip_for_spell_source(
    state: &mut LuaState,
    spell_id: u32,
    source: SpellTooltipSource,
) -> Val {
    let tooltip = create_identified_tooltip(state, TOOLTIP_TYPE_SPELL, spell_id);
    let Some(name) = get_spell_name(spell_id) else {
        return tooltip;
    };
    let saved_top = state.top;
    state.push(tooltip);
    stamp_data_instance(state, tooltip);
    let lines = table_get(state, tooltip, "lines");
    if let Err(error) = push_spell_tooltip_lines(state, lines, 1, spell_id, name, source) {
        crate::lua_api::script_helpers::collect_lua_error(
            state,
            &format!("spell tooltip: {error}"),
        );
    }
    set_spell_tooltip_width_hint(state, tooltip);
    state.top = saved_top;
    tooltip
}

pub(super) fn tooltip_for_unit_aura(
    state: &mut LuaState,
    aura: Option<game_data::AuraInfo>,
) -> Val {
    let Some(aura) = aura else {
        return empty_tooltip(state, TOOLTIP_TYPE_UNIT_AURA);
    };
    let saved_top = state.top;
    let tooltip = empty_tooltip(state, TOOLTIP_TYPE_UNIT_AURA);
    state.push(tooltip);
    stamp_data_instance(state, tooltip);
    let lines = table_get(state, tooltip, "lines");
    push_spell_name_line(state, lines, 1, &aura.name);
    let remaining = borrow_state(state)
        .ok()
        .and_then(|sim| {
            sim.aura_tooltip_inputs
                .get(&aura.aura_instance_id)
                .and_then(|input| input.remaining_text.clone())
        })
        .filter(|text| !text.is_empty());
    let mut index = 2;
    if let Some(text) = remaining {
        push_spell_name_line(state, lines, index, &text);
        index += 1;
    }
    push_aura_description_line(state, lines, index, &aura);
    state.top = saved_top;
    tooltip
}

fn push_aura_description_line(
    state: &mut LuaState,
    lines: Val,
    index: i64,
    aura: &game_data::AuraInfo,
) {
    let caster_name = unit_name_for(state, &aura.source_unit)
        .ok()
        .filter(|name| name != "Unknown")
        .unwrap_or_default();
    let description = match borrow_state(state) {
        Ok(sim) => shown_aura_description(&sim, aura, &caster_name),
        Err(_) => "No description available.".to_string(),
    };
    push_tooltip_line(
        state,
        lines,
        index,
        LINE_TYPE_SPELL_DESCRIPTION,
        &description,
        None,
        true,
    );
}

fn shown_aura_description(sim: &SimState, aura: &game_data::AuraInfo, caster_name: &str) -> String {
    let input = sim.aura_tooltip_inputs.get(&aura.aura_instance_id);
    let shown = ShownAura {
        spell_id: aura.spell_id as u32,
        caster: &aura.source_unit,
        caster_name,
        points: input.and_then(|input| input.points.as_deref()),
    };
    resolve_aura_description(sim, shown)
}

// R88h183 (Retail 70688, Forever 70707); TooltipInfoSharedDocumentation.lua:58–61.
pub(super) const TOOLTIP_TYPE_TOY: f64 = 19.0;
const LINE_TYPE_TOY_NAME: f64 = 24.0;
const LINE_TYPE_TOY_EFFECT: f64 = 26.0;
const LINE_TYPE_TOY_DURATION: f64 = 27.0;

pub(super) fn tooltip_for_toy_item_id(state: &mut LuaState, item_id: u32) -> Val {
    use crate::client_profile::ACTIVE;
    if ACTIVE.shares_retail_12_api()
        && let Some(name) = collected_toy_name(state, item_id)
    {
        return build_collected_toy_tooltip(state, item_id, &name);
    }
    let known = borrow_state(state).is_ok_and(|sim| sim.item_info(item_id).is_some());
    if known {
        return tooltip_for_item_id(state, item_id);
    }
    let tooltip = tooltip_for_named_toy(state, item_id);
    append_toy_use_description(state, tooltip, item_id);
    tooltip
}

/// Retail, PTR and Forever show a collected toy with its toy data.
pub(super) fn is_collected_toy(state: &LuaState, item_id: u32) -> bool {
    crate::client_profile::ACTIVE.shares_retail_12_api()
        && collected_toy_name(state, item_id).is_some()
}

fn collected_toy_name(state: &LuaState, item_id: u32) -> Option<String> {
    let sim = borrow_state(state).ok()?;
    sim.world
        .toys
        .iter()
        .find(|toy| toy.item_id == item_id && toy.is_collected)
        .map(|toy| toy.name.clone())
}

fn build_collected_toy_tooltip(state: &mut LuaState, item_id: u32, name: &str) -> Val {
    let saved_top = state.top;
    let tooltip = create_identified_tooltip(state, TOOLTIP_TYPE_TOY, item_id);
    state.push(tooltip);
    stamp_data_instance(state, tooltip);
    let lines = table_get(state, tooltip, "lines");
    push_tooltip_line(
        state,
        lines,
        1,
        LINE_TYPE_TOY_NAME,
        name,
        Some(item_quality_color(1)),
        false,
    );
    append_collected_toy_effect(state, lines, item_id);
    append_toy_cooldown(state, lines, item_id);
    state.top = saved_top;
    tooltip
}

fn append_collected_toy_effect(state: &mut LuaState, lines: Val, item_id: u32) {
    let Some((spell_id, _)) = crate::c_api::item_spell::selected_use_spell(item_id) else {
        return;
    };
    let description = resolved_spell_description(state, spell_id);
    push_tooltip_line(
        state,
        lines,
        2,
        LINE_TYPE_TOY_EFFECT,
        &description,
        None,
        true,
    );
}

fn append_toy_cooldown(state: &mut LuaState, lines: Val, item_id: u32) {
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

fn append_toy_use_description(state: &mut LuaState, tooltip: Val, item_id: u32) {
    let Some((spell_id, _)) = crate::c_api::item_spell::selected_use_spell(item_id) else {
        return;
    };
    let saved_top = state.top;
    state.push(tooltip);
    let lines = table_get(state, tooltip, "lines");
    let index = tooltip_line_count(state, lines) + 1;
    // The buffer size of this row is UNKNOWN, so its text is not cut.
    let description = borrow_state(state)
        .map(|sim| resolve_tooltip_description(&sim, spell_id, false))
        .unwrap_or_default();
    push_spell_description_line(state, lines, index, description, usize::MAX);
    state.top = saved_top;
}

fn tooltip_for_named_toy(state: &mut LuaState, item_id: u32) -> Val {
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

pub(super) fn tooltip_for_mount_spell_id(state: &mut LuaState, spell_id: u32) -> Val {
    if spell_exists(spell_id) {
        return tooltip_for_spell_id(state, spell_id);
    }
    let Some(mount_name) = find_mount_name_for_spell(state, spell_id) else {
        return create_identified_tooltip(state, TOOLTIP_TYPE_SPELL, spell_id);
    };
    build_mount_tooltip(state, spell_id, &mount_name)
}

/// INFERRED R88h226: project a known mount, even without a spell catalog row.
pub(crate) fn tooltip_for_mount_link(state: &mut LuaState, spell_id: u32) -> Option<Val> {
    let name = find_mount_name_for_spell(state, spell_id)?;
    Some(if spell_exists(spell_id) {
        tooltip_for_spell_options(state, spell_id, true, true)
    } else {
        build_mount_tooltip(state, spell_id, &name)
    })
}

fn find_mount_name_for_spell(state: &mut LuaState, spell_id: u32) -> Option<String> {
    borrow_state(state).ok().and_then(|st| {
        st.world
            .mounts
            .iter()
            .find(|mount| mount.spell_id == spell_id)
            .map(|mount| mount.name.clone())
    })
}

fn build_mount_tooltip(state: &mut LuaState, spell_id: u32, mount_name: &str) -> Val {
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

pub(super) fn set_spell_tooltip_width_hint(state: &mut LuaState, tooltip: Val) {
    table_set(
        state,
        tooltip,
        "wordWrapMinWidth",
        Val::Num(SPELL_TOOLTIP_WORD_WRAP_MIN_WIDTH),
    );
}

#[cfg(feature = "client-mists")]
pub(super) fn spell_id_for_talent_id(_state: &LuaState, talent_id: u32) -> Option<u32> {
    crate::c_api::mists_talents::talent_spell(talent_id)
}

#[cfg(modern_retail_api)]
pub(super) fn spell_id_for_talent_id(state: &LuaState, talent_id: u32) -> Option<u32> {
    let selected_entry_id = borrow_state(state)
        .ok()
        .and_then(|sim| sim.talents.node_selections.get(&talent_id).copied());
    crate::c_api::talent_spell::spell_id_for_talent(talent_id, selected_entry_id)
}

#[cfg(not(feature = "retail-12-0-5"))]
pub(super) fn lookup_player_aura(state: &LuaState, index: i32) -> Option<game_data::AuraInfo> {
    let sim = borrow_state(state).ok()?;
    sim.player.buffs.get((index - 1).max(0) as usize).cloned()
}

#[cfg(not(feature = "retail-12-0-5"))]
pub(super) fn lookup_player_aura_by_instance_id(
    state: &LuaState,
    aura_instance_id: i32,
) -> Option<game_data::AuraInfo> {
    let sim = borrow_state(state).ok()?;
    sim.player
        .buffs
        .iter()
        .find(|aura| aura.aura_instance_id == aura_instance_id)
        .cloned()
}
