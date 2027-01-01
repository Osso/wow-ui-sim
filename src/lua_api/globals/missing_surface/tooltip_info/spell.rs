use super::super::LINE_TYPE_SPELL_DESCRIPTION;
use super::super::TOOLTIP_TYPE_SPELL;
use super::builders::create_identified_tooltip;
use super::builders::item_quality_color;
use super::builders::push_tooltip_line;
use super::builders::stamp_data_instance;
use super::builders::tooltip_for_item_id;
use super::spell_cast_row::push_cast_row;
use super::spell_cooldown_lines::{push_cooldown_rows, push_last_row};
use super::spell_cost_range::cost_range_rows;
use super::spell_cost_range::push_use_all_row;
use super::spell_cost_range::rows_without_texts;
use super::spell_requirement_lines::{push_reagent_row, push_requirement_rows};
use crate::lua_api::methods::borrow_state;
use crate::lua_api::methods::table_get;
use crate::lua_api::state::SimState;
use crate::spell_cast_rows::{CastRowRule, cast_row_rules};
use crate::spell_description_resolver::{
    SpellText, TalentRank, client_buffer, resolve_tooltip_description, resolve_trait_description,
};
use crate::spell_lookup::{get_spell_name, spell_exists};
use rilua::Val;
use rilua::vm::state::LuaState;
pub(super) use sim_base::lua_api::globals::missing_surface::tooltip_info::spell::TOOLTIP_TYPE_TOY;
use sim_items::lua_api::globals::missing_surface::tooltip_info::spell::LINE_TYPE_TOY_EFFECT;
use sim_items::lua_api::globals::missing_surface::tooltip_info::spell::LINE_TYPE_TOY_NAME;
pub(crate) use sim_items::lua_api::globals::missing_surface::tooltip_info::spell::SpellQueryOptions;
use sim_items::lua_api::globals::missing_surface::tooltip_info::spell::add_subtext;
use sim_items::lua_api::globals::missing_surface::tooltip_info::spell::append_bytes;
use sim_items::lua_api::globals::missing_surface::tooltip_info::spell::append_toy_cooldown;
use sim_items::lua_api::globals::missing_surface::tooltip_info::spell::build_mount_tooltip;
pub(super) use sim_items::lua_api::globals::missing_surface::tooltip_info::spell::cast_time_text;
use sim_items::lua_api::globals::missing_surface::tooltip_info::spell::collected_toy_name;
use sim_items::lua_api::globals::missing_surface::tooltip_info::spell::effective_spell_id;
use sim_items::lua_api::globals::missing_surface::tooltip_info::spell::find_mount_name_for_spell;
pub(super) use sim_items::lua_api::globals::missing_surface::tooltip_info::spell::is_collected_toy;
use sim_items::lua_api::globals::missing_surface::tooltip_info::spell::push_azerite_annotation_line;
use sim_items::lua_api::globals::missing_surface::tooltip_info::spell::push_cost_range_lines;
pub(super) use sim_items::lua_api::globals::missing_surface::tooltip_info::spell::push_highlight_pair;
pub(super) use sim_items::lua_api::globals::missing_surface::tooltip_info::spell::push_highlight_spell_line;
use sim_items::lua_api::globals::missing_surface::tooltip_info::spell::push_replacement_spell_line;
use sim_items::lua_api::globals::missing_surface::tooltip_info::spell::push_spell_name_line;
pub(super) use sim_items::lua_api::globals::missing_surface::tooltip_info::spell::read_spell_tooltip_input;
pub(super) use sim_items::lua_api::globals::missing_surface::tooltip_info::spell::set_spell_tooltip_width_hint;
use sim_items::lua_api::globals::missing_surface::tooltip_info::spell::shows_button_details;
#[cfg(any(feature = "client-mists", modern_retail_api))]
#[cfg(not(any(
    feature = "client-wrath",
    feature = "client-era",
    feature = "client-anniversary"
)))]
pub(super) use sim_items::lua_api::globals::missing_surface::tooltip_info::spell::spell_id_for_talent_id;
use sim_items::lua_api::globals::missing_surface::tooltip_info::spell::tooltip_for_named_toy;
pub(super) use sim_items::lua_api::globals::missing_surface::tooltip_info::spell::tooltip_line_count;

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

pub(super) fn resolved_spell_description(state: &LuaState, spell_id: u32) -> String {
    borrow_state(state)
        .map(|sim| crate::spell_description_resolver::resolve_spell_description(&sim, spell_id))
        .unwrap_or_default()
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
        index = push_requirement_rows(state, lines, index, spell_id)?;
    }
    index = push_cooldown_rows(state, lines, index, spell_id, is_link)?;
    if is_compact {
        return Ok((index, Vec::new()));
    }
    index = push_use_all_row(state, lines, index, spell_id);
    index = push_reagent_row(state, lines, index, spell_id)?;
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
    super::builders::push_plain_line(state, lines, 1, name);
    add_subtext(state, tooltip, spell_id);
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
/// (answer 325, E). INFERRED from the stance button: also the description. Both forms have the subtext
/// (VERIFIED, answer 584).
pub(crate) fn tooltip_for_button_spell(state: &mut LuaState, spell_id: u32) -> Val {
    let has_details = borrow_state(state).is_ok_and(|sim| shows_button_details(&sim));
    let source = if has_details {
        SpellTooltipSource::Direct
    } else {
        SpellTooltipSource::CompactButton
    };
    let effective = effective_spell_id(state, spell_id, false);
    let tooltip = tooltip_for_spell_source(state, effective, source);
    let saved_top = state.top;
    state.push(tooltip);
    add_subtext(state, tooltip, effective);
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
    tooltip_for_spell_source(state, effective, query_source(is_link))
}

/// The result of `GetSpellByID`. An unknown spell gives no value on Retail, PTR and Forever
/// (VERIFIED, clean room answer 238).
pub(super) fn tooltip_for_spell_query(
    state: &mut LuaState,
    spell_id: u32,
    options: SpellQueryOptions,
) -> Option<Val> {
    let effective = effective_spell_id(state, spell_id, options.dont_override);
    let is_known = spell_exists(effective);
    if crate::client_profile::ACTIVE.shares_retail_12_api() && !is_known {
        return None;
    }
    let tooltip = tooltip_for_spell_source(state, effective, query_source(options.is_link));
    if options.shows_subtext && is_known {
        let saved_top = state.top;
        state.push(tooltip);
        add_subtext(state, tooltip, effective);
        state.top = saved_top;
    }
    Some(tooltip)
}

fn query_source(is_link: bool) -> SpellTooltipSource {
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
    if description.is_empty() {
        return;
    }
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
