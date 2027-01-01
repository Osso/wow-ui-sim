//! The stat lines of an item. See `docs/specs/item-values.md`.

use super::super::LINE_TYPE_SPELL_NAME;
use super::builders::{client_color_or_fallback, push_tooltip_line, push_value_lines};
use crate::c_api::item_tooltip::{ItemTooltipInput, ItemTooltipStat};
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::item_values::stats::{equip_stat_lines, stat_lines};
use crate::item_values::{ValueLine, resistance_lines};
use crate::items::ItemInfo;
use crate::lua_api::SimState;
use crate::lua_api::methods::{borrow_state, create_string, table_get, table_set};
use crate::spell_description_resolver::amount_text::stat_amount_text;
use rilua::Val;
use rilua::vm::state::LuaState;

/// The stats that a host supplied replace those of the client. VERIFIED (answer 378): Forever writes the sentences of
/// the stats behind the resistances.
pub fn push_stats_and_resistances(
    state: &mut LuaState,
    tooltip: Val,
    item_id: u32,
    item: &ItemInfo,
    is_bound: bool,
    next_index: &mut i64,
) {
    let supplied = supplied_item_input(state, item_id, item);
    if let Some(input) = &supplied {
        publish_item_metadata(state, tooltip, input);
    }
    let supplied = supplied.filter(|input| !input.stats.is_empty());
    if let Some(input) = &supplied {
        let lines = table_get(state, tooltip, "lines");
        push_supplied_stats(state, lines, &input.stats, next_index);
    } else {
        let lines_of = |sim: &SimState| stat_lines(sim, item_id, item, is_bound);
        push_lines_of(lines_of, state, tooltip, next_index);
    }
    push_value_lines(state, tooltip, resistance_lines(item_id), next_index);
    if ACTIVE == ClientProfile::WowForever && supplied.is_none() {
        push_equip_stats(state, tooltip, item_id, item, next_index);
    }
}

pub fn push_equip_stats(
    state: &mut LuaState,
    tooltip: Val,
    item_id: u32,
    item: &ItemInfo,
    next_index: &mut i64,
) {
    let lines_of = |sim: &SimState| equip_stat_lines(sim, item_id, item);
    push_lines_of(lines_of, state, tooltip, next_index);
}

/// A standalone Lua state has no such lines.
fn push_lines_of(
    lines_of: impl Fn(&SimState) -> Vec<ValueLine>,
    state: &mut LuaState,
    tooltip: Val,
    next_index: &mut i64,
) {
    let lines = borrow_state(state).map(|sim| lines_of(&sim));
    push_value_lines(state, tooltip, lines.unwrap_or_default(), next_index);
}

fn push_supplied_stats(
    state: &mut LuaState,
    lines: Val,
    stats: &[ItemTooltipStat],
    next_index: &mut i64,
) {
    let stat_color = client_color_or_fallback(state, b"GREEN_FONT_COLOR", (0.12, 1.0, 0.0));
    for stat in stats {
        let line_text = supplied_text(state, stat);
        push_tooltip_line(
            state,
            lines,
            *next_index,
            LINE_TYPE_SPELL_NAME,
            &line_text,
            Some(stat_color),
            false,
        );
        *next_index += 1;
    }
}

/// "+1,234 Stamina". A standalone Lua state has no setting for the groups of digits.
fn supplied_text(state: &LuaState, stat: &ItemTooltipStat) -> String {
    let amount = borrow_state(state).map_or_else(
        |_| format!("{:+}", stat.amount),
        |sim| stat_amount_text(&sim, stat.amount),
    );
    format!("{amount} {}", stat.label)
}

/// The values that a host supplied for the item. A standalone Lua state has none.
fn supplied_item_input(
    state: &LuaState,
    item_id: u32,
    item: &ItemInfo,
) -> Option<ItemTooltipInput> {
    let sim = borrow_state(state).ok()?;
    sim.item_tooltip_inputs
        .get(&(item_id, item.item_level))
        .cloned()
}

fn publish_item_metadata(state: &mut LuaState, tooltip: Val, input: &ItemTooltipInput) {
    for (key, value) in [("guid", &input.guid), ("hyperlink", &input.hyperlink)] {
        if let Some(value) = value {
            let value = create_string(state, value);
            table_set(state, tooltip, key, value);
        }
    }
    if let Some(level) = input.override_item_level.filter(|level| *level != 0) {
        table_set(
            state,
            tooltip,
            "overrideItemLevel",
            Val::Num(f64::from(level)),
        );
    }
    for (key, value) in [
        ("isCorruptedItem", input.is_corrupted_item),
        ("isAzeriteEmpoweredItem", input.is_azerite_empowered_item),
        ("isAzeriteItem", input.is_azerite_item),
    ] {
        if let Some(value) = value {
            table_set(state, tooltip, key, Val::Bool(value));
        }
    }
}
