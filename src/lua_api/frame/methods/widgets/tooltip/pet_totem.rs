//! Pet action, possession and totem setters for the clients without Retail tooltip data. The rules are
//! those of Mists 5.5.4 (clean room answer 195); INFERRED for the other clients.

use super::content::{
    apply_tooltip_lines, plain_tooltip_line, replace_with_button_spell_then_show,
    replace_with_spell_then_show, run_script_then_show,
};
use super::line_data::append_rows;
use super::merchant_loot::{position, row_argument};
use crate::c_api::c_tooltip_info_totem::format_remaining_time;
use crate::c_api::helpers::global_val;
use crate::client_profile::ACTIVE;
use crate::lua_api::global_colors::client_color_rgb;
use crate::lua_api::globals::real::totems::{active_totem, remaining_milliseconds};
use crate::lua_api::methods::{borrow_state, frame_id_from_stack, val_to_string};
use crate::lua_api::tooltip::TooltipLine;
use crate::lua_bridge::table_set_rust_fn;
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;
use rilua::{LuaResult, Val};

/// `SetTotem` takes the slots 1 to 5.
const TOTEM_SLOTS: usize = 5;

pub(super) fn register(state: &mut LuaState, metatable: GcRef<Table>) -> LuaResult<()> {
    table_set_rust_fn(state, metatable, "SetPetAction", set_pet_action)?;
    table_set_rust_fn(state, metatable, "SetPossession", set_possession)?;
    // The vanilla clients load no totem frame.
    if !ACTIVE.is_vanilla_client() {
        table_set_rust_fn(state, metatable, "SetTotem", set_totem)?;
    }
    Ok(())
}

/// `SetPossession(slot)` shows the spell of a possess slot. An empty slot keeps the
/// content (INFERRED).
fn set_possession(state: &mut LuaState) -> LuaResult<u32> {
    let tooltip_id = frame_id_from_stack(state, 1)?;
    let slot = row_argument(state, 2)?;
    if let Some(spell_id) = possess_spell(state, slot)? {
        replace_with_button_spell_then_show(state, tooltip_id, spell_id)?;
    }
    Ok(0)
}

fn possess_spell(state: &LuaState, slot: i64) -> LuaResult<Option<u32>> {
    let sim = borrow_state(state)?;
    let supplied = position(slot)
        .and_then(|index| sim.action_bar_state.possess_slots.get(index))
        .and_then(Option::as_ref);
    Ok(supplied.map(|slot| slot.spell_id))
}

/// What the pet action in a slot shows.
enum PetRow {
    /// A mode or action command: the name of its title string.
    Command(String),
    Spell(u32),
}

fn pet_row(state: &LuaState, slot: i64) -> LuaResult<Option<PetRow>> {
    let sim = borrow_state(state)?;
    let action = position(slot)
        .and_then(|index| sim.pet_actions.get(index))
        .filter(|action| action.has_action);
    Ok(action.and_then(|action| match action.spell_id {
        Some(spell_id) => Some(PetRow::Spell(spell_id)),
        None if action.is_token => action.name.clone().map(PetRow::Command),
        None => None,
    }))
}

/// `SetPetAction(slot)` returns a boolean. A command returns `false` although it adds its
/// lines; a spell returns whether it shows.
fn set_pet_action(state: &mut LuaState) -> LuaResult<u32> {
    let tooltip_id = frame_id_from_stack(state, 1)?;
    let slot = row_argument(state, 2)?;
    let shown = match pet_row(state, slot)? {
        Some(PetRow::Spell(spell_id)) => replace_with_spell_then_show(state, tooltip_id, spell_id)?,
        Some(PetRow::Command(token)) => {
            add_command_lines(state, tooltip_id, &token)?;
            false
        }
        None => false,
    };
    state.push(Val::Bool(shown));
    Ok(1)
}

pub(super) fn global_text(state: &mut LuaState, name: &str) -> Option<String> {
    let value = global_val(state, name);
    val_to_string(state, value)
}

pub(super) fn colored_line(
    state: &mut LuaState,
    text: String,
    color: &str,
) -> LuaResult<TooltipLine> {
    let (r, g, b) = client_color_rgb(state, color)
        .ok_or_else(|| rilua::runtime_error(format!("tooltip setter requires {color}")))?;
    Ok(TooltipLine {
        left_color: (r as f32, g as f32, b as f32),
        ..plain_tooltip_line(text)
    })
}

/// Adds the title and the wrapped description of a command after the present lines.
fn add_command_lines(state: &mut LuaState, tooltip_id: u64, token: &str) -> LuaResult<()> {
    let Some(title) = global_text(state, token) else {
        return Ok(());
    };
    let description = global_text(state, &format!("{token}_TOOLTIP"));
    let mut lines = vec![colored_line(state, title, "HIGHLIGHT_FONT_COLOR")?];
    if let Some(text) = description {
        let line = colored_line(state, text, "NORMAL_FONT_COLOR")?;
        lines.push(TooltipLine { wrap: true, ..line });
    }
    if ACTIVE.follows_mists_tooltip_rules() {
        append_rows(state, tooltip_id, lines)?;
        return run_script_then_show(state, tooltip_id, None);
    }
    let present = borrow_state(state)?.tooltips.get(&tooltip_id).cloned();
    let present = present.map(|data| data.lines).unwrap_or_default();
    let lines = present.into_iter().chain(lines).collect();
    apply_tooltip_lines(state, tooltip_id, lines, None, true)
}

/// The name and the remaining time of the totem that `GetTotemInfo` reads.
fn totem_row(state: &LuaState, slot: i64) -> LuaResult<Option<(String, u32)>> {
    let in_range = position(slot).is_some_and(|index| index < TOTEM_SLOTS);
    if !in_range {
        return Ok(None);
    }
    let Some(totem) = active_totem(state, slot as usize)? else {
        return Ok(None);
    };
    let now_ms = borrow_state(state)?.cached_clock_ms();
    let remaining = remaining_milliseconds(&totem, now_ms)?;
    Ok(Some((totem.name, remaining)))
}

/// `SetTotem(slot)` returns no value. An empty slot keeps the old content.
fn set_totem(state: &mut LuaState) -> LuaResult<u32> {
    let tooltip_id = frame_id_from_stack(state, 1)?;
    let slot = row_argument(state, 2)?;
    let Some((name, remaining_ms)) = totem_row(state, slot)? else {
        return Ok(0);
    };
    let remaining = format_remaining_time(state, remaining_ms)?;
    let lines = vec![
        colored_line(state, name, "NORMAL_FONT_COLOR")?,
        colored_line(state, remaining, "HIGHLIGHT_FONT_COLOR")?,
    ];
    apply_tooltip_lines(state, tooltip_id, lines, None, true)?;
    run_script_then_show(state, tooltip_id, None)?;
    Ok(0)
}
