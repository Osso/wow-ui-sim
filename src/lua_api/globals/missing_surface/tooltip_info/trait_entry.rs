//! The tooltip of a trait entry. The stock Lua adds the title, the rank and `Next Rank:`.
//! See `docs/specs/tooltip-spell-composition.md`.

use super::super::TOOLTIP_TYPE_SPELL;
use super::builders::{empty_tooltip, push_tooltip_line, stamp_data_instance};
use super::spell::{
    SpellTooltipSource, set_spell_tooltip_width_hint, spell_color, tooltip_for_spell_source,
};
use crate::c_api::talent_spell::trait_spell_id;
use crate::lua_api::methods::table_get;
use crate::traits::TraitDefInfo;
use rilua::Val;
use rilua::vm::state::LuaState;

/// `supplied` is the text of the host for one rank.
pub(super) fn tooltip_for_trait(
    state: &mut LuaState,
    definition: &TraitDefInfo,
    supplied: Option<&str>,
) -> Val {
    let own_text = supplied.unwrap_or(definition.override_description);
    let Some(spell_id) = trait_spell_id(definition) else {
        return tooltip_without_spell(state, own_text);
    };
    // The spell itself, not its current override (VERIFIED on Retail, clean room answer 401, a).
    let source = SpellTooltipSource::Trait {
        replaced_spell: definition.overrides_spell_id,
        description: Some(own_text).filter(|text| !text.is_empty()),
    };
    tooltip_for_spell_source(state, spell_id, source)
}

/// One line, also with an empty text, and its tokens are not read (VERIFIED on Retail, clean room answer 401, d).
/// INFERRED: the type of the tooltip.
fn tooltip_without_spell(state: &mut LuaState, text: &str) -> Val {
    let saved_top = state.top;
    let tooltip = empty_tooltip(state, TOOLTIP_TYPE_SPELL);
    state.push(tooltip);
    stamp_data_instance(state, tooltip);
    let lines = table_get(state, tooltip, "lines");
    let color = spell_color(state, b"NORMAL_FONT_COLOR", (1.0, 0.82, 0.0));
    push_tooltip_line(state, lines, 1, 0.0, text, Some(color), true);
    set_spell_tooltip_width_hint(state, tooltip);
    state.top = saved_top;
    tooltip
}
