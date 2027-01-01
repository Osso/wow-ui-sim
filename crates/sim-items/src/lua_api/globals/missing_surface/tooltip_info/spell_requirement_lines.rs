//! The rows of a spell tooltip for tools, worn items, form and reagents. See
//! `docs/specs/tooltip-spell-requirements.md`.

use super::builders::{client_color_or_fallback, push_tooltip_line};
use super::spell::highlight_color;
use super::{colored_text, global_text};
use crate::lua_api::methods::borrow_state;
use crate::spell_requirements::Need;
use crate::spell_requirements::reagents;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

const LINE_TYPE_NONE: f64 = 0.0;

/// Only Mists, Wrath, Era and Anniversary have reagents in the table.
pub fn push_reagent_row(
    state: &mut LuaState,
    lines: Val,
    index: i64,
    spell_id: u32,
) -> LuaResult<i64> {
    let reagents = reagents(&*borrow_state(state)?, spell_id);
    Ok(push_needs_row(
        state,
        lines,
        index,
        "SPELL_REAGENTS",
        &reagents,
    ))
}

/// The title and the names in one row; a missing one is red.
pub fn push_needs_row(
    state: &mut LuaState,
    lines: Val,
    index: i64,
    title: &str,
    needs: &[Need],
) -> i64 {
    let Some(title) = global_text(state, title).filter(|_| !needs.is_empty()) else {
        return index;
    };
    let names: Vec<_> = needs.iter().map(|need| need_text(state, need)).collect();
    let text = title + &names.join(", ");
    let color = Some(highlight_color(state));
    push_tooltip_line(state, lines, index, LINE_TYPE_NONE, &text, color, true);
    index + 1
}

fn need_text(state: &mut LuaState, need: &Need) -> String {
    let text = if need.count > 1 {
        format!("{} ({})", need.name, need.count)
    } else {
        need.name.to_string()
    };
    if need.is_met {
        return text;
    }
    colored_text(state, &text, "RED_FONT_COLOR").unwrap_or(text)
}

/// `need`: the names, and whether the player meets the condition.
pub fn push_condition_row(
    state: &mut LuaState,
    lines: Val,
    index: i64,
    format: &str,
    need: Option<(&'static str, bool)>,
) -> i64 {
    let Some((names, is_met)) = need else {
        return index;
    };
    let Some(format) = global_text(state, format) else {
        return index;
    };
    let color = if is_met {
        highlight_color(state)
    } else {
        client_color_or_fallback(state, b"RED_FONT_COLOR", (1.0, 0.1, 0.1))
    };
    let text = format.replacen("%s", names, 1);
    push_tooltip_line(
        state,
        lines,
        index,
        LINE_TYPE_NONE,
        &text,
        Some(color),
        false,
    );
    index + 1
}
