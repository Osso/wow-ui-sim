//! The lines of the item effects, their charges and the running cooldown.
//! See `docs/specs/tooltip-item-use-line.md`.

use super::builders::push_plain_line;
use super::spell::{SpellTooltipSource, push_added_tooltips, tooltip_line_count};
use crate::c_api::item_spell::shown_effects::shown_effects;
use crate::items::ItemInfo;
use crate::lua_api::methods::borrow_state;
use crate::lua_api::script_helpers::report_handler_error;
use rilua::Val;
use rilua::vm::state::LuaState;
pub(super) use sim_items::lua_api::globals::missing_surface::tooltip_info::item_effect_lines::charges_text;
use sim_items::lua_api::globals::missing_surface::tooltip_info::item_effect_lines::effect_text;
use sim_items::lua_api::globals::missing_surface::tooltip_info::item_effect_lines::push_effect_line;
pub(super) use sim_items::lua_api::globals::missing_surface::tooltip_info::item_effect_lines::push_remaining_cooldown_line;
use sim_items::lua_api::globals::missing_surface::tooltip_info::item_effect_lines::push_white_line;

/// For each effect, its line and then the line of its charges. Returns the spells whose tooltips the item adds.
pub(super) fn push_item_effect_lines(
    state: &mut LuaState,
    lines: Val,
    item_id: u32,
    item: &ItemInfo,
    charges_left: Option<u32>,
    next_index: &mut i64,
) -> Vec<u32> {
    let effects = borrow_state(state)
        .map(|sim| shown_effects(&sim, item_id, item, charges_left))
        .unwrap_or_default();
    for effect in &effects {
        if let Some(text) = effect_text(state, item, effect) {
            push_effect_line(state, lines, effect, &text, next_index);
        }
        if let Some(charges) = effect.charges {
            let text = charges_text(state, charges);
            push_white_line(state, lines, &text, next_index);
        }
    }
    effects
        .into_iter()
        .flat_map(|effect| effect.added_spells)
        .collect()
}

/// VERIFIED on Retail, PTR and Forever (clean room answer 378, b): one row with a space, then the tooltip of each spell.
/// An error in them does not take the rows of the item away.
pub(super) fn push_spell_tooltips_of_effects(
    state: &mut LuaState,
    lines: Val,
    spells: &[u32],
    next_index: &mut i64,
) {
    if spells.is_empty() {
        return;
    }
    push_plain_line(state, lines, *next_index, " ");
    let first = *next_index + 1;
    let pushed = push_added_tooltips(state, lines, first, spells, SpellTooltipSource::Direct);
    if let Err(error) = pushed {
        let message = error.to_string();
        report_handler_error(state, &message, &message);
    }
    *next_index = tooltip_line_count(state, lines) + 1;
}
