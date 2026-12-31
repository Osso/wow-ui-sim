//! The lines of the item effects, their charges and the running cooldown.
//! See `docs/specs/tooltip-item-use-line.md`.

use super::builders::{
    friendly_green, global_string_or_fallback, push_plain_line, push_tooltip_line,
    tooltip_detail_color,
};
use super::cooldown_text::cooldown_text;
use super::global_text;
use super::spell::{SpellTooltipSource, push_added_tooltips, tooltip_line_count};
use crate::c_api::item_spell::shown_effects::{
    LEARN_TRIGGER, ShownEffect, USE_TRIGGER, shown_effects,
};
use crate::client_profile::ACTIVE;
use crate::item_effect_texts::learn_description;
use crate::items::ItemInfo;
use crate::lua_api::methods::{borrow_state, table_set};
use crate::lua_api::script_helpers::report_handler_error;
use rilua::Val;
use rilua::vm::state::LuaState;

const LINE_TYPE_NONE: f64 = 0.0;
const LINE_TYPE_LEARN: f64 = 38.0;
/// The types of the triggers 0, 1 and 2 follow each other.
const LINE_TYPE_ON_USE: f64 = 44.0;
const GLYPH_CLASS: u8 = 16;
/// Class and subclass of mount equipment.
const MOUNT_EQUIPMENT: (Option<u8>, Option<u8>) = (Some(15), Some(6));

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

/// VERIFIED on Retail and Mists (clean room answer 310, D): one white line for the item.
pub(super) fn push_remaining_cooldown_line(
    state: &mut LuaState,
    lines: Val,
    milliseconds: u64,
    next_index: &mut i64,
) {
    if let Some(text) = cooldown_text(state, "ITEM_COOLDOWN_TIME", milliseconds) {
        push_white_line(state, lines, &text, next_index);
    }
}

fn push_effect_line(
    state: &mut LuaState,
    lines: Val,
    effect: &ShownEffect,
    text: &str,
    next_index: &mut i64,
) {
    // VERIFIED (answer 310, B): green, also when the player does not meet a requirement. The line
    // of a recipe is white.
    let color = if effect.teaches_recipe {
        tooltip_detail_color(state)
    } else {
        friendly_green(state)
    };
    let line_type = effect_line_type(effect.trigger);
    let line = push_tooltip_line(
        state,
        lines,
        *next_index,
        line_type,
        text,
        Some(color),
        true,
    );
    if line_type != LINE_TYPE_NONE {
        table_set(state, line, "spellID", Val::Num(f64::from(effect.spell_id)));
    }
    *next_index += 1;
}

/// VERIFIED on Retail (answer 310, F). PTR and Forever have the same enum; the original clients
/// have no such types.
fn effect_line_type(trigger: i32) -> f64 {
    match trigger {
        _ if !ACTIVE.shares_retail_12_api() => LINE_TYPE_NONE,
        0..=2 => LINE_TYPE_ON_USE + f64::from(trigger),
        LEARN_TRIGGER => LINE_TYPE_LEARN,
        _ => LINE_TYPE_NONE,
    }
}

/// Label, description and total cooldown (VERIFIED, answer 310, A and D). An effect without a
/// description has no line.
fn effect_text(state: &mut LuaState, item: &ItemInfo, effect: &ShownEffect) -> Option<String> {
    let description = if effect.trigger == LEARN_TRIGGER && is_glyph(item) {
        global_text(state, "ITEM_GLYPH_ONUSE")?
    } else {
        effect.description.clone()
    };
    if description.is_empty() {
        return None;
    }
    let cooldown = match effect.total_cooldown_ms {
        0 => None,
        total => cooldown_text(state, "ITEM_COOLDOWN_TOTAL", u64::from(total)),
    };
    let label = if cooldown.is_none() && drops_use_label(item, effect) {
        None
    } else {
        trigger_label(effect.trigger).and_then(|key| global_text(state, key))
    };
    let parts: Vec<_> = label
        .into_iter()
        .chain([description])
        .chain(cooldown)
        .collect();
    Some(parts.join(" "))
}

fn is_glyph(item: &ItemInfo) -> bool {
    item.item_class == Some(GLYPH_CLASS)
}

/// An item that teaches has its description in the line of the effect.
pub(super) fn effect_line_has_description(item_id: u32, item: &ItemInfo) -> bool {
    !is_glyph(item) && learn_description(item_id).is_some()
}

fn trigger_label(trigger: i32) -> Option<&'static str> {
    match trigger {
        USE_TRIGGER | LEARN_TRIGGER => Some("ITEM_SPELL_TRIGGER_ONUSE"),
        1 => Some("ITEM_SPELL_TRIGGER_ONEQUIP"),
        2 => Some("ITEM_SPELL_TRIGGER_ONPROC"),
        _ => None,
    }
}

/// VERIFIED on Retail (answer 310, A), INFERRED on PTR: mount equipment without a total cooldown.
fn drops_use_label(item: &ItemInfo, effect: &ShownEffect) -> bool {
    ACTIVE.uses_retail_model()
        && effect.trigger == USE_TRIGGER
        && (item.item_class, item.item_subclass) == MOUNT_EQUIPMENT
}

pub(super) fn charges_text(state: &mut LuaState, charges: u32) -> String {
    if charges == 0 {
        return global_string_or_fallback(state, b"ITEM_SPELL_CHARGES_NONE", "No charges");
    }
    global_string_or_fallback(state, b"ITEM_SPELL_CHARGES", "%d |4Charge:Charges;").replacen(
        "%d",
        &charges.to_string(),
        1,
    )
}

/// VERIFIED (answers 309, B and 310, D and F): white, not wrapped, type 0.
fn push_white_line(state: &mut LuaState, lines: Val, text: &str, next_index: &mut i64) {
    let color = tooltip_detail_color(state);
    push_tooltip_line(
        state,
        lines,
        *next_index,
        LINE_TYPE_NONE,
        text,
        Some(color),
        false,
    );
    *next_index += 1;
}
