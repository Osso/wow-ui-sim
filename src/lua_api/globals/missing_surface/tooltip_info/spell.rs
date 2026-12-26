use super::super::{
    LINE_TYPE_ITEM_NAME, LINE_TYPE_SPELL_DESCRIPTION, LINE_TYPE_SPELL_NAME, TOOLTIP_TYPE_ITEM,
    TOOLTIP_TYPE_SPELL, TOOLTIP_TYPE_UNIT_AURA,
};
use super::builders::{
    create_identified_tooltip, empty_tooltip, item_quality_color, push_tooltip_line,
    stamp_data_instance, tooltip_for_item_id,
};
use crate::lua_api::game_data;
use crate::lua_api::methods::{borrow_state, table_get, table_set};
use crate::spell_cast_times::cast_time_ms;
use crate::spell_lookup::{get_spell_name, spell_exists};
use crate::spells;
use rilua::Val;
use rilua::vm::state::LuaState;

const SPELL_TOOLTIP_WORD_WRAP_MIN_WIDTH: f64 = 240.0;

fn push_highlight_spell_line(state: &mut LuaState, lines: Val, index: i64, text: &str) -> Val {
    let color = spell_color(state, b"HIGHLIGHT_FONT_COLOR", (1.0, 1.0, 1.0));
    push_tooltip_line(state, lines, index, 0.0, text, Some(color), false)
}

fn push_spell_name_line(state: &mut LuaState, lines: Val, index: i64, text: &str) {
    let color = spell_color(state, b"HIGHLIGHT_FONT_COLOR", (1.0, 1.0, 1.0));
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

fn push_spell_description_line(state: &mut LuaState, lines: Val, index: i64, spell_id: u32) {
    let description = resolved_spell_description(state, spell_id);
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

fn spell_color(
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

/// A spell without a simulator record has the name row only: no other data of it is known.
fn push_spell_tooltip_lines(
    state: &mut LuaState,
    lines: Val,
    first_line: i64,
    spell_id: u32,
    spell_name: &str,
    is_link: bool,
) -> rilua::LuaResult<()> {
    push_spell_name_line(state, lines, first_line, spell_name);
    if crate::spell_lookup::get_spell(spell_id).is_none() {
        return Ok(());
    }
    push_spell_detail_lines(state, lines, first_line + 1, spell_id, is_link)
}

fn push_spell_detail_lines(
    state: &mut LuaState,
    lines: Val,
    first_line: i64,
    spell_id: u32,
    is_link: bool,
) -> rilua::LuaResult<()> {
    let input = read_spell_tooltip_input(state, spell_id);
    let index = push_replacement_spell_line(state, lines, first_line, &input)?;
    let index = push_azerite_annotation_line(state, lines, index, &input);
    let index = push_cost_range_lines(state, lines, index, spell_id, &input);
    let index = push_cast_and_recast_lines(state, lines, index, &input, is_link)?;
    let index = push_cooldown_line(state, lines, index, &input);
    push_spell_description_line(state, lines, index, spell_id);
    Ok(())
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
    let enhanced = borrow_state(state)?.cvars.get_bool("UberTooltips");
    let has_description = crate::spell_descriptions::get_spell_description(spell_id)
        .is_some_and(|description| !description.is_empty());
    if enhanced && has_description {
        push_spell_detail_lines(state, lines, 2, spell_id, false)?;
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

fn read_spell_tooltip_input(
    state: &LuaState,
    spell_id: u32,
) -> crate::c_api::spell_tooltip::SpellTooltipInput {
    let sim = borrow_state(state).expect("spell tooltip requires simulator state");
    let mut input = sim
        .spell_tooltip_inputs
        .get(&spell_id)
        .cloned()
        .unwrap_or_default();
    let is_supplied = input.cast_ms.is_some() || input.alternate_cast_text.is_some();
    if !is_supplied {
        input.cast_ms = Some(cast_time_ms(spell_id));
    }
    input
}

fn push_replacement_spell_line(
    state: &mut LuaState,
    lines: Val,
    index: i64,
    input: &crate::c_api::spell_tooltip::SpellTooltipInput,
) -> rilua::LuaResult<i64> {
    if input.suppress_replacement || input.overrides_spell_id == 0 {
        return Ok(index);
    }
    let Some(replaced) = get_spell_name(input.overrides_spell_id) else {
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

fn push_cast_and_recast_lines(
    state: &mut LuaState,
    lines: Val,
    mut index: i64,
    input: &crate::c_api::spell_tooltip::SpellTooltipInput,
    is_link: bool,
) -> rilua::LuaResult<i64> {
    if !input.cast_is_visible() {
        return Ok(index);
    }
    if let Some(text) = spell_cast_text(state, input, is_link)? {
        push_highlight_spell_line(state, lines, index, &text);
        index += 1;
    }
    if let Some(text) = input.recast_text.as_deref().filter(|text| !text.is_empty()) {
        push_highlight_spell_line(state, lines, index, text);
        index += 1;
    }
    Ok(index)
}

fn push_cooldown_line(
    state: &mut LuaState,
    lines: Val,
    index: i64,
    input: &crate::c_api::spell_tooltip::SpellTooltipInput,
) -> i64 {
    let Some(text) = input
        .cooldown_text
        .as_deref()
        .filter(|text| !text.is_empty())
    else {
        return index;
    };
    push_highlight_spell_line(state, lines, index, text);
    index + 1
}

fn push_cost_range_lines(
    state: &mut LuaState,
    lines: Val,
    mut index: i64,
    spell_id: u32,
    input: &crate::c_api::spell_tooltip::SpellTooltipInput,
) -> i64 {
    let cost = {
        let sim = borrow_state(state).expect("spell tooltip requires simulator state");
        crate::c_api::spell_tooltip_cost::spell_cost_line(&sim, spell_id).map(str::to_owned)
    };
    let mut ranges = input
        .ranges
        .iter()
        .filter(|text| !text.is_empty() && input.range_is_visible());
    if let Some(cost) = cost {
        let line = push_highlight_spell_line(state, lines, index, &cost);
        if let Some(range) = ranges.next() {
            // The parent line already roots its color before any further Lua allocation.
            let color = table_get(state, line, "leftColor");
            crate::c_api::tooltip_data::publish_side(state, line, true, Some(range), color);
        }
        index += 1;
    }
    for range in ranges {
        push_highlight_spell_line(state, lines, index, range);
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

fn spell_cast_text(
    state: &mut LuaState,
    input: &crate::c_api::spell_tooltip::SpellTooltipInput,
    is_link: bool,
) -> rilua::LuaResult<Option<String>> {
    let cast_ms = if is_link {
        input.link_cast_ms.or(input.cast_ms)
    } else {
        input.cast_ms
    };
    match cast_ms {
        Some(ms) if ms > 0 => cast_time_text(state, ms).map(Some),
        _ => Ok(input
            .alternate_cast_text
            .clone()
            .filter(|text| !text.is_empty())),
    }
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
    let result = push_spell_tooltip_lines(state, lines, first_line, spell_id, name, false);
    state.top = saved_top;
    result
}

pub(super) fn tooltip_for_spell_id(state: &mut LuaState, spell_id: u32) -> Val {
    tooltip_for_spell_options(state, spell_id, false, false)
}

pub(super) fn tooltip_for_trait_rank(
    state: &mut LuaState,
    spell_id: u32,
    description: Option<&str>,
) -> Val {
    let Some(description) = description else {
        return tooltip_for_spell_id(state, spell_id);
    };
    let tooltip = create_identified_tooltip(state, TOOLTIP_TYPE_SPELL, spell_id);
    let Some(name) = get_spell_name(spell_id) else {
        return tooltip;
    };
    let saved_top = state.top;
    state.push(tooltip);
    stamp_data_instance(state, tooltip);
    let lines = table_get(state, tooltip, "lines");
    push_spell_name_line(state, lines, 1, name);
    push_tooltip_line(
        state,
        lines,
        2,
        LINE_TYPE_SPELL_DESCRIPTION,
        description,
        None,
        true,
    );
    set_spell_tooltip_width_hint(state, tooltip);
    state.top = saved_top;
    tooltip
}

pub(super) fn tooltip_for_spell_options(
    state: &mut LuaState,
    spell_id: u32,
    dont_override: bool,
    is_link: bool,
) -> Val {
    let effective = effective_spell_id(state, spell_id, dont_override);
    tooltip_for_spell_source(state, effective, is_link)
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
        || crate::spell_lookup::get_spell(effective).is_some();
    has_result.then(|| tooltip_for_spell_source(state, effective, is_link))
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

fn tooltip_for_spell_source(state: &mut LuaState, spell_id: u32, is_link: bool) -> Val {
    let tooltip = create_identified_tooltip(state, TOOLTIP_TYPE_SPELL, spell_id);
    let Some(name) = get_spell_name(spell_id) else {
        return tooltip;
    };
    let saved_top = state.top;
    state.push(tooltip);
    stamp_data_instance(state, tooltip);
    let lines = table_get(state, tooltip, "lines");
    if let Err(error) = push_spell_tooltip_lines(state, lines, 1, spell_id, name, is_link) {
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
    push_aura_description_line(state, lines, index, aura.spell_id as u32);
    state.top = saved_top;
    tooltip
}

fn push_aura_description_line(state: &mut LuaState, lines: Val, index: i64, spell_id: u32) {
    let description = match borrow_state(state) {
        Ok(sim) => crate::spell_description_resolver::resolve_aura_description(&sim, spell_id),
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
    let tooltip = if known {
        let item = tooltip_for_item_id(state, item_id);
        // The Retail item request already includes the use description.
        if ACTIVE.uses_retail_model() {
            return item;
        }
        item
    } else {
        tooltip_for_named_toy(state, item_id)
    };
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

fn toy_remaining_cooldown(state: &LuaState, item_id: u32) -> Option<f64> {
    let sim = borrow_state(state).ok()?;
    let (start, duration) =
        crate::c_api::item_spell::helpers::item_cooldown_pair(&sim, Some(item_id));
    let remaining = start + duration - sim.clock_elapsed().as_secs_f64();
    // INFERRED (R88h209): an elapsed modeled cooldown has no current duration.
    (duration > 0.0 && remaining > 0.0).then_some(remaining)
}

fn append_toy_cooldown(state: &mut LuaState, lines: Val, item_id: u32) {
    let Some(remaining) = toy_remaining_cooldown(state, item_id) else {
        return;
    };
    // R88h183 verifies the remaining time, not its localized formatting.
    let duration = format!("{:.0} s", remaining);
    let format = super::global_text(state, "ITEM_COOLDOWN_TIME");
    if let Some(format) = format {
        let text = format.replace("%s", &duration);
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
}

fn append_toy_use_description(state: &mut LuaState, tooltip: Val, item_id: u32) {
    let Some((spell_id, _)) = crate::c_api::item_spell::selected_use_spell(item_id) else {
        return;
    };
    // INFERRED (R88h272 pending, audit retail-visible-ui-63 rank 3): when the
    // use spell has no catalogued description, omit the generic fallback
    // line instead of printing placeholder text on an ordinary item route.
    let described = borrow_state(state).is_ok_and(|sim| {
        !crate::spell_description_resolver::resolve_spell_description_or_empty(&sim, spell_id)
            .is_empty()
    });
    if !described {
        return;
    }
    let saved_top = state.top;
    state.push(tooltip);
    let lines = table_get(state, tooltip, "lines");
    let index = tooltip_line_count(state, lines) + 1;
    push_spell_description_line(state, lines, index, spell_id);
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

fn set_spell_tooltip_width_hint(state: &mut LuaState, tooltip: Val) {
    table_set(
        state,
        tooltip,
        "wordWrapMinWidth",
        Val::Num(SPELL_TOOLTIP_WORD_WRAP_MIN_WIDTH),
    );
}

#[cfg(not(any(
    feature = "client-wrath",
    feature = "client-era",
    feature = "client-anniversary"
)))]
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
