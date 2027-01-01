//! The casts that create items from the two profession windows.
//!
//! Each item is one cast of the recipe spell. The reagents go and the product comes when the cast is
//! complete; then the next cast of the request starts. See `docs/specs/classic-professions.md`.

use super::classic_profession_values::item_link;
use crate::c_api::classic_professions;
use crate::c_api::classic_professions::Crafted;
use crate::c_api::classic_professions::catalog::{self, Recipe};
use crate::c_api::new_items::publish_bag_receipts;
use crate::lua_api::globals::channel_verbs::publish_formatted_line;
use crate::lua_api::globals::state_backed_queries::{dispatch_game_error, dispatch_inventory_full};
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string};
use crate::lua_api::script_helpers::fire_named_event_state;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
use sim_base::lua_api::globals::real::classic_crafting::making;
#[cfg(any(feature = "client-wrath", feature = "client-mists"))]
use sim_base::lua_api::globals::real::classic_crafting::publish_repeat_count;

/// Returns whether the cast of this recipe runs.
pub fn replace_count(state: &LuaState, recipe: &Recipe, count: u32) -> LuaResult<bool> {
    let mut sim = borrow_state_mut(state)?;
    let running = sim.casting.as_ref().map(|cast| cast.cast_id);
    let making = sim.classic_professions.making.as_mut();
    let making = making
        .filter(|making| Some(making.cast_id) == running && making.recipe.spell == recipe.spell);
    let is_running = making.is_some();
    if let Some(making) = making {
        making.repeats = count.saturating_sub(1);
    }
    Ok(is_running)
}

/// Whether the recipe cannot be made now. The window disables its buttons without reagents, so that
/// case has no message (INFERRED).
pub fn refuse(state: &mut LuaState, recipe: &Recipe) -> LuaResult<bool> {
    let (tool, has_reagents, has_room) = {
        let sim = borrow_state(state)?;
        (
            classic_professions::missing_tool(&sim, recipe),
            classic_professions::available(&sim, recipe) > 0,
            classic_professions::has_room(&sim, recipe),
        )
    };
    if let Some(tool) = tool {
        report_missing_tool(state, tool.name)?;
    } else if has_reagents && !has_room {
        // INFERRED: the server gives this error; its error for a craft is UNKNOWN.
        dispatch_inventory_full(state)?;
    }
    Ok(tool.is_some() || !has_reagents || !has_room)
}

/// The recipe data names tool items only, so this is the error for a required item. VERIFIED for
/// Mists (clean room request 111); a required tool category sends `LE_GAME_ERR_SPELL_FAILED_S`.
fn report_missing_tool(state: &mut LuaState, tool: &str) -> LuaResult<()> {
    let message = create_string(state, &format!("Requires {tool}"));
    dispatch_game_error(state, "LE_GAME_ERR_SPELL_FAILED_TOTEMS", message)
}

/// The items that the running request still makes, with the current one; 1 without a request.
pub(super) fn repeat_count(state: &LuaState) -> LuaResult<u32> {
    let sim = borrow_state(state)?;
    let running = sim.casting.as_ref();
    let making = running.and_then(|cast| making(&sim, cast.cast_id));
    Ok(making.map_or(1, |making| making.repeats + 1))
}

/// The current item is still made. VERIFIED on Mists (clean room request 635).
#[cfg(any(feature = "client-wrath", feature = "client-mists"))]
pub(super) fn stop_repeat(state: &mut LuaState) -> LuaResult<u32> {
    let is_running = {
        let mut sim = borrow_state_mut(state)?;
        let running = sim.casting.as_ref().map(|cast| cast.cast_id);
        let making = sim.classic_professions.making.as_mut();
        let making = making.filter(|making| Some(making.cast_id) == running);
        making.map(|making| making.repeats = 0).is_some()
    };
    if is_running {
        publish_repeat_count(state);
    }
    Ok(0)
}

/// The order of the events is INFERRED.
pub fn publish_crafted(
    state: &mut LuaState,
    recipe: &Recipe,
    crafted: Crafted,
    window_event: &str,
) -> LuaResult<()> {
    publish_bag_receipts(state, crafted.bags)?;
    publish_created_line(state, recipe)?;
    if let Some(rank) = crafted.raised_to {
        fire_named_event_state(state, "SKILL_LINES_CHANGED", &[]);
        let skill = catalog::profession_name(recipe.skill_line).unwrap_or_default();
        let arguments = [create_string(state, skill), Val::Num(f64::from(rank))];
        publish_formatted_line(state, "CHAT_MSG_SKILL", "ERR_SKILL_UP_SI", &arguments)?;
    }
    fire_named_event_state(state, window_event, &[]);
    Ok(())
}

/// "You create: [item]x2." An enchantment makes no item and has no line.
fn publish_created_line(state: &mut LuaState, recipe: &Recipe) -> LuaResult<()> {
    let Some(link) = item_link(state, recipe.item)? else {
        return Ok(());
    };
    let link = create_string(state, &link);
    let event = "CHAT_MSG_LOOT";
    match classic_professions::items_made(recipe) {
        1 => publish_formatted_line(state, event, "LOOT_ITEM_CREATED_SELF", &[link]),
        made => {
            let arguments = [link, Val::Num(f64::from(made))];
            publish_formatted_line(state, event, "LOOT_ITEM_CREATED_SELF_MULTIPLE", &arguments)
        }
    }
}
