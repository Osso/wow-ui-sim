//! Arguments, returns, links and crafting events of the two profession windows.

use crate::c_api::classic_professions::catalog::{self, Recipe};
use crate::c_api::classic_professions::{self, Crafted};
use crate::c_api::new_items::publish_bag_receipts;
use crate::lua_api::globals::real::texture_result::push_texture;
use crate::lua_api::globals::state_backed_queries::{dispatch_game_error, dispatch_inventory_full};
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string};
use crate::lua_api::script_helpers::fire_named_event_state;
use crate::lua_bridge::stack_val;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

pub(super) type Global = (&'static str, fn(&mut LuaState) -> LuaResult<u32>);

pub(super) fn int_arg(state: &LuaState, index: i32) -> i32 {
    match stack_val(state, index) {
        Val::Num(value) => value as i32,
        _ => 0,
    }
}

/// Frames pass `1`/`nil` for checkboxes, so zero counts as set.
pub(super) fn flag_arg(state: &LuaState, index: i32) -> bool {
    !matches!(stack_val(state, index), Val::Nil | Val::Bool(false))
}

pub(super) fn push_text(state: &mut LuaState, text: &str) {
    let value = create_string(state, text);
    state.push(value);
}

pub(super) fn push_number(state: &mut LuaState, number: impl Into<f64>) {
    state.push(Val::Num(number.into()));
}

/// `1` or `nil`.
pub(super) fn push_checked(state: &mut LuaState, checked: bool) {
    state.push(if checked { Val::Num(1.0) } else { Val::Nil });
}

pub(super) fn push_optional(state: &mut LuaState, text: Option<String>) -> LuaResult<u32> {
    match text {
        Some(text) => push_text(state, &text),
        None => state.push(Val::Nil),
    }
    Ok(1)
}

pub(super) fn item_link(state: &LuaState, item_id: u32) -> LuaResult<Option<String>> {
    let level = borrow_state(state)?.player.level;
    Ok(catalog::item(item_id).map(|item| {
        let color = match item.quality {
            0 => "ff9d9d9d",
            2 => "ff1eff00",
            3 => "ff0070dd",
            4 => "ffa335ee",
            _ => "ffffffff",
        };
        format!(
            "|c{color}|Hitem:{item_id}::::::::{level}:::::|h[{}]|h|r",
            item.name
        )
    }))
}

pub(super) fn recipe_link(recipe: &Recipe) -> String {
    format!(
        "|cffffd000|Henchant:{}|h[{}]|h|r",
        recipe.spell, recipe.name
    )
}

/// Icon of the created item, or the spell icon of an enchantment.
pub(super) fn recipe_icon(recipe: &Recipe) -> u32 {
    catalog::item(recipe.item).map_or(recipe.spell_icon, |item| item.icon)
}

/// `name, texture, needed, carried`, or nothing for a missing reagent.
pub(super) fn push_reagent(
    state: &mut LuaState,
    recipe: Option<&Recipe>,
    reagent_index: i32,
) -> LuaResult<u32> {
    let Some((item, needed)) = reagent(recipe, reagent_index) else {
        return Ok(0);
    };
    let carried = classic_professions::item_count(&*borrow_state(state)?, item.id);
    push_text(state, item.name);
    push_texture(state, item.icon);
    push_number(state, needed);
    push_number(state, carried);
    Ok(4)
}

pub(super) fn reagent(
    recipe: Option<&Recipe>,
    reagent_index: i32,
) -> Option<(&'static catalog::Item, u32)> {
    let position = usize::try_from(reagent_index).ok()?.checked_sub(1)?;
    let &(item, needed) = recipe?.reagents.get(position)?;
    Some((catalog::item(item)?, needed))
}

/// `name, has` pairs for the spell focus and each tool.
///
/// The world has no objects, so a spell focus such as an anvil is always near.
pub(super) fn push_tools(state: &mut LuaState, recipe: Option<&Recipe>) -> LuaResult<u32> {
    let Some(recipe) = recipe else {
        return Ok(0);
    };
    let mut count = 0;
    if !recipe.focus.is_empty() {
        push_text(state, recipe.focus);
        push_checked(state, true);
        count += 2;
    }
    for tool in recipe.tools.iter().filter_map(|&tool| catalog::item(tool)) {
        let carried = classic_professions::item_count(&*borrow_state(state)?, tool.id) > 0;
        push_text(state, tool.name);
        push_checked(state, carried);
        count += 2;
    }
    Ok(count)
}

/// The recipe data names tool items only, so this is the error for a required item. VERIFIED for
/// Mists (clean room request 111); a required tool category sends `LE_GAME_ERR_SPELL_FAILED_S`.
fn report_missing_tool(state: &mut LuaState, tool: &str) -> LuaResult<()> {
    let message = create_string(state, &format!("Requires {tool}"));
    dispatch_game_error(state, "LE_GAME_ERR_SPELL_FAILED_TOTEMS", message)
}

/// Open the window of a modeled profession. Vanilla and TBC show enchanting in
/// the craft window.
pub(crate) fn open_window(state: &mut LuaState, skill_line: u32) -> LuaResult<()> {
    let has_craft_window = cfg!(any(feature = "client-era", feature = "client-anniversary"));
    let craft = has_craft_window && skill_line == classic_professions::ENCHANTING;
    {
        let mut sim = borrow_state_mut(state)?;
        let professions = &mut sim.classic_professions;
        let (line, window) = if craft {
            (&mut professions.craft_line, &mut professions.craft)
        } else {
            (&mut professions.trade_line, &mut professions.trade)
        };
        if *line != Some(skill_line) {
            *window = Default::default();
        }
        *line = Some(skill_line);
    }
    let event = if craft {
        "CRAFT_SHOW"
    } else {
        "TRADE_SKILL_SHOW"
    };
    fire_named_event_state(state, event, &[]);
    Ok(())
}

/// The profession of a closed window is not open any more.
pub(super) fn close_window(state: &mut LuaState, craft: bool) -> LuaResult<()> {
    {
        let mut sim = borrow_state_mut(state)?;
        let professions = &sim.classic_professions;
        let line = if craft {
            professions.craft_line
        } else {
            professions.trade_line
        };
        let line = line.map(|line| line as i32);
        if sim.crafting.active_base_profession_id == line {
            sim.crafting.active_base_profession_id = None;
        }
    }
    let event = if craft {
        "CRAFT_CLOSE"
    } else {
        "TRADE_SKILL_CLOSE"
    };
    fire_named_event_state(state, event, &[]);
    Ok(())
}

/// Craft and publish the bag, skill and window events.
pub(super) fn craft(
    state: &mut LuaState,
    recipe: &Recipe,
    count: u32,
    window_event: &str,
) -> LuaResult<()> {
    let missing = classic_professions::missing_tool(&*borrow_state(state)?, recipe);
    if let Some(tool) = missing {
        return report_missing_tool(state, tool.name);
    }
    let crafted: Crafted = {
        let mut sim = borrow_state_mut(state)?;
        classic_professions::craft(&mut sim, recipe, count)
    };
    let is_out_of_room = crafted.is_out_of_room;
    if crafted.count > 0 {
        publish_crafted(state, crafted, window_event)?;
    }
    if is_out_of_room {
        // INFERRED: the server gives this error; its error for a craft is UNKNOWN.
        dispatch_inventory_full(state)?;
    }
    Ok(())
}

fn publish_crafted(state: &mut LuaState, crafted: Crafted, window_event: &str) -> LuaResult<()> {
    publish_bag_receipts(state, crafted.bags)?;
    if crafted.ranks_gained > 0 {
        fire_named_event_state(state, "SKILL_LINES_CHANGED", &[]);
    }
    fire_named_event_state(state, window_event, &[]);
    Ok(())
}
