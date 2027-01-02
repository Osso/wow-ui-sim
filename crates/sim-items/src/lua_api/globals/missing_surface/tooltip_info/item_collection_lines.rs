//! The toy, container, equipment set, cosmetic and appearance rows of an item tooltip.
//! See `docs/specs/tooltip-item-collection-rows.md`.

use super::builders::{client_color_or_fallback, friendly_green, tooltip_detail_color};
use super::item_detail_lines::required_text;
use super::{append_line, format_global_text, format_global_texts};
use crate::c_api::classic_bag_slots::bag_slot_count;
use crate::c_api::container_item_queries::equipment_sets_of_item;
use crate::c_api::item_overlay::is_cosmetic;
use crate::c_api::item_spell::helpers::item_subclass_name;
use crate::client_profile::ACTIVE;
use crate::items::ItemKind;
use crate::lua_api::methods::{borrow_state, table_set};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
use sim_base::lua_api::state_types::character_world::WorldState;

const LINE_TYPE_NONE: f64 = 0.0;
const LINE_TYPE_USAGE_REQUIREMENT: f64 = 43.0;
/// The `requirementType` of a row about something that the player already has.
const REQUIREMENT_KNOWN: f64 = 14.0;

type Color = (f64, f64, f64);

/// "Cosmetic", behind the item level.
pub fn append_cosmetic_mark(state: &mut LuaState, tooltip: Val, item_id: u32) -> LuaResult<()> {
    if !shows_cosmetic_rows(state, item_id)? {
        return Ok(());
    }
    let color = client_color_or_fallback(state, b"TRANSMOGRIFY_COLOR", (1.0, 0.5, 1.0));
    append_named(state, tooltip, "ITEM_COSMETIC", color)
}

/// "Toy", how the player gets it, and whether he has it already.
pub fn append_toy_lines(state: &mut LuaState, tooltip: Val, item_id: u32) -> LuaResult<()> {
    if !ACTIVE.shares_retail_12_api() {
        return Ok(());
    }
    let is_collected = {
        let sim = borrow_state(state)?;
        let toy = sim.world.toys.iter().find(|toy| toy.item_id == item_id);
        toy.map(|toy| toy.is_collected)
    };
    let Some(is_collected) = is_collected else {
        return Ok(());
    };
    let color = client_color_or_fallback(state, b"TOY_LINK_COLOR", (0.44, 0.84, 1.0));
    append_named(state, tooltip, "TOY", color)?;
    let green = friendly_green(state);
    append_named(state, tooltip, "ITEM_TOY_ONUSE", green)?;
    if is_collected {
        append_known(state, tooltip, "ITEM_SPELL_KNOWN")?;
    }
    Ok(())
}

/// "16 Slot Bag". False for an item that is no container.
pub fn append_container_line(
    state: &mut LuaState,
    tooltip: Val,
    item_id: u32,
    kind: ItemKind,
) -> LuaResult<bool> {
    let Some(slots) = bag_slot_count(item_id) else {
        return Ok(false);
    };
    let slots = slots.to_string();
    let name = item_subclass_name(kind.class.into(), kind.subclass.into());
    let text = format_global_texts(state, "CONTAINER_SLOTS", &[slots.as_str(), name])?;
    let color = tooltip_detail_color(state);
    append_line(state, tooltip, LINE_TYPE_NONE, &text, Some(color));
    Ok(true)
}

/// The equipment sets with an item that the player has.
pub fn append_equipment_sets(state: &mut LuaState, tooltip: Val, item_id: u32) -> LuaResult<()> {
    let names = equipment_sets_of_item(&*borrow_state(state)?, item_id);
    if names.is_empty() {
        return Ok(());
    }
    let text = format_global_text(state, "EQUIPMENT_SETS", &names.join(", "))?;
    let gold = client_color_or_fallback(state, b"NORMAL_FONT_COLOR", (1.0, 0.82, 0.0));
    append_line(state, tooltip, LINE_TYPE_NONE, &text, Some(gold));
    Ok(())
}

/// What the use of a cosmetic item does, and whether the player has its look already.
pub fn append_cosmetic_use(state: &mut LuaState, tooltip: Val, item_id: u32) -> LuaResult<()> {
    if !shows_cosmetic_rows(state, item_id)? {
        return Ok(());
    }
    let green = client_color_or_fallback(state, b"GREEN_FONT_COLOR", (0.1, 1.0, 0.1));
    append_named(state, tooltip, "ITEM_COSMETIC_LEARN", green)?;
    let is_known = borrow_state(state)?
        .world
        .has_collected_item(item_id as i32, None);
    if is_known {
        append_known(state, tooltip, "ERR_COSMETIC_KNOWN")?;
    }
    Ok(())
}

/// Behind the sell price: the player does not have the look, or has it from another item.
pub fn append_appearance_feedback(
    state: &mut LuaState,
    tooltip: Val,
    item_id: u32,
) -> LuaResult<()> {
    if !ACTIVE.shares_retail_12_api() {
        return Ok(());
    }
    let Some(key) = appearance_feedback(&borrow_state(state)?.world, item_id) else {
        return Ok(());
    };
    let color = client_color_or_fallback(state, b"CONTEXT_FEEDBACK_COLOR", (0.53, 0.67, 1.0));
    append_named(state, tooltip, key, color)
}

fn appearance_feedback(world: &WorldState, item_id: u32) -> Option<&'static str> {
    let look = world.item_look(item_id)?;
    if world.has_collected_item(look.item_id, None) {
        return None;
    }
    let has_look = world
        .transmog_appearances
        .iter()
        .any(|other| other.visual_id == look.visual_id && other.is_collected);
    Some(if has_look {
        "TRANSMOGRIFY_TOOLTIP_ITEM_UNKNOWN_APPEARANCE_KNOWN"
    } else {
        "TRANSMOGRIFY_TOOLTIP_APPEARANCE_UNKNOWN"
    })
}

fn shows_cosmetic_rows(state: &LuaState, item_id: u32) -> LuaResult<bool> {
    Ok(ACTIVE.shares_retail_12_api() && is_cosmetic(&*borrow_state(state)?, item_id))
}

fn append_named(state: &mut LuaState, tooltip: Val, key: &str, color: Color) -> LuaResult<()> {
    let text = required_text(state, key)?;
    append_line(state, tooltip, LINE_TYPE_NONE, &text, Some(color));
    Ok(())
}

fn append_known(state: &mut LuaState, tooltip: Val, key: &str) -> LuaResult<()> {
    let text = required_text(state, key)?;
    let red = client_color_or_fallback(state, b"ERROR_COLOR", (1.0, 0.13, 0.13));
    let line = append_line(
        state,
        tooltip,
        LINE_TYPE_USAGE_REQUIREMENT,
        &text,
        Some(red),
    );
    table_set(state, line, "requirementType", Val::Num(REQUIREMENT_KNOWN));
    table_set(state, line, "usable", Val::Bool(false));
    Ok(())
}
