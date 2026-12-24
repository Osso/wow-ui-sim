//! Craft globals of the Vanilla and TBC `CraftFrame` (enchanting).
//!
//! Enchantments list without headers, so the expand and collapse globals have
//! nothing to change. Beast training is not modeled.

use super::classic_profession_values::{
    self as values, Global, int_arg, push_number, push_optional, push_text,
};
use crate::c_api::classic_professions;
#[cfg(feature = "client-anniversary")]
use crate::c_api::classic_professions::Window;
use crate::c_api::classic_professions::catalog::{self, Recipe};
use crate::c_api::classic_professions::list::{self, List};
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_api::script_helpers::fire_named_event_state;
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

const GLOBALS: &[Global] = &[
    ("GetNumCrafts", get_num_crafts),
    ("GetCraftInfo", get_craft_info),
    ("GetCraftName", get_craft_name),
    ("GetCraftButtonToken", get_button_token),
    ("GetCraftDisplaySkillLine", get_skill_line),
    ("GetCraftSelectionIndex", get_selection_index),
    ("SelectCraft", select_craft),
    ("GetCraftIcon", get_icon),
    ("GetCraftDescription", get_description),
    ("GetCraftNumReagents", get_num_reagents),
    ("GetCraftReagentInfo", get_reagent_info),
    ("GetCraftItemLink", get_item_link),
    ("GetCraftReagentItemLink", get_reagent_item_link),
    ("GetCraftSpellFocus", get_spell_focus),
    ("GetPetTrainingPoints", get_pet_training_points),
    ("DoCraft", do_craft),
    ("CloseCraft", close_craft),
    ("ExpandCraftSkillLine", no_headers),
    ("CollapseCraftSkillLine", no_headers),
];

#[cfg(feature = "client-anniversary")]
const TBC: &[Global] = &[
    ("CraftIsEnchanting", is_enchanting),
    ("CraftOnlyShowMakeable", only_show_makeable),
    ("GetCraftCooldown", get_cooldown),
    ("GetCraftNumMade", get_num_made),
    ("GetCraftRecipeLink", get_recipe_link),
    ("GetCraftSlots", get_slots),
    ("GetCraftFilter", get_filter),
    ("SetCraftFilter", set_filter),
];

#[cfg(not(feature = "client-anniversary"))]
const TBC: &[Global] = &[];

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    for (name, function) in [GLOBALS, TBC].into_iter().flatten() {
        table_set_rust_fn_static(state, state.global, name, *function)?;
    }
    Ok(())
}

fn current_list(state: &LuaState) -> LuaResult<Option<List>> {
    let sim = borrow_state(state)?;
    let professions = &sim.classic_professions;
    Ok(professions
        .craft_line
        .map(|line| list::flat(&sim, &professions.craft, line)))
}

/// Recipe of a CraftFrame row.
pub(crate) fn recipe_at(state: &LuaState, index: i32) -> LuaResult<Option<&'static Recipe>> {
    Ok(current_list(state)?.and_then(|list| list.recipe(index)))
}

fn recipe_argument(state: &LuaState) -> LuaResult<Option<&'static Recipe>> {
    recipe_at(state, int_arg(state, 1))
}

fn get_num_crafts(state: &mut LuaState) -> LuaResult<u32> {
    let shown = current_list(state)?.map_or(0, |list| list.shown);
    push_number(state, shown as u32);
    Ok(1)
}

/// `name, subSpellName, type, numAvailable, isExpanded, trainingPointCost,
/// requiredLevel`.
fn get_craft_info(state: &mut LuaState) -> LuaResult<u32> {
    let Some(recipe) = recipe_argument(state)? else {
        return Ok(0);
    };
    let (difficulty, available) = {
        let sim = borrow_state(state)?;
        let rank = classic_professions::rank(&sim, recipe.skill_line);
        (
            classic_professions::difficulty(recipe, rank),
            classic_professions::available(&sim, recipe),
        )
    };
    push_text(state, recipe.name);
    push_text(state, "");
    push_text(state, difficulty);
    push_number(state, available);
    state.push(Val::Nil);
    push_number(state, 0);
    push_number(state, 0);
    Ok(7)
}

fn craft_line_name(state: &LuaState) -> LuaResult<Option<(&'static str, u32, u32)>> {
    let sim = borrow_state(state)?;
    Ok(sim.classic_professions.craft_line.and_then(|line| {
        let name = catalog::profession_name(line)?;
        Some((
            name,
            classic_professions::rank(&sim, line),
            classic_professions::max_rank(&sim, line),
        ))
    }))
}

fn get_craft_name(state: &mut LuaState) -> LuaResult<u32> {
    let name = craft_line_name(state)?.map(|(name, _, _)| name.to_string());
    push_optional(state, name)
}

fn get_skill_line(state: &mut LuaState) -> LuaResult<u32> {
    let Some((name, rank, max)) = craft_line_name(state)? else {
        return Ok(0);
    };
    push_text(state, name);
    push_number(state, rank);
    push_number(state, max);
    Ok(3)
}

/// Global string name of the create button of enchanting.
fn get_button_token(state: &mut LuaState) -> LuaResult<u32> {
    push_text(state, "ENSCRIBE");
    Ok(1)
}

fn get_selection_index(state: &mut LuaState) -> LuaResult<u32> {
    let selected = borrow_state(state)?.classic_professions.craft.selected;
    let index = current_list(state)?.map_or(0, |list| list.index_of(selected));
    push_number(state, index as u32);
    Ok(1)
}

fn select_craft(state: &mut LuaState) -> LuaResult<u32> {
    let selected = recipe_argument(state)?.map(|recipe| recipe.spell);
    borrow_state_mut(state)?.classic_professions.craft.selected = selected;
    Ok(0)
}

fn get_icon(state: &mut LuaState) -> LuaResult<u32> {
    match recipe_argument(state)? {
        Some(recipe) => push_number(state, values::recipe_icon(recipe)),
        None => state.push(Val::Nil),
    }
    Ok(1)
}

fn get_description(state: &mut LuaState) -> LuaResult<u32> {
    let text = recipe_argument(state)?
        .filter(|recipe| !recipe.description.is_empty())
        .map(|recipe| recipe.description.to_string());
    push_optional(state, text)
}

fn get_num_reagents(state: &mut LuaState) -> LuaResult<u32> {
    let count = recipe_argument(state)?.map_or(0, |recipe| recipe.reagents.len());
    push_number(state, count as u32);
    Ok(1)
}

fn get_reagent_info(state: &mut LuaState) -> LuaResult<u32> {
    let recipe = recipe_argument(state)?;
    values::push_reagent(state, recipe, int_arg(state, 2))
}

fn get_item_link(state: &mut LuaState) -> LuaResult<u32> {
    let link = match recipe_argument(state)? {
        Some(recipe) if recipe.item == 0 => Some(values::recipe_link(recipe)),
        Some(recipe) => values::item_link(state, recipe.item)?,
        None => None,
    };
    push_optional(state, link)
}

fn get_reagent_item_link(state: &mut LuaState) -> LuaResult<u32> {
    let recipe = recipe_argument(state)?;
    let link = match values::reagent(recipe, int_arg(state, 2)) {
        Some((item, _)) => values::item_link(state, item.id)?,
        None => None,
    };
    push_optional(state, link)
}

fn get_spell_focus(state: &mut LuaState) -> LuaResult<u32> {
    let recipe = recipe_argument(state)?;
    values::push_tools(state, recipe)
}

/// Only hunters have pet training points; the model has none.
fn get_pet_training_points(state: &mut LuaState) -> LuaResult<u32> {
    push_number(state, 0);
    push_number(state, 0);
    Ok(2)
}

fn do_craft(state: &mut LuaState) -> LuaResult<u32> {
    if let Some(recipe) = recipe_argument(state)? {
        values::craft(state, recipe, 1, "CRAFT_UPDATE")?;
    }
    Ok(0)
}

fn close_craft(state: &mut LuaState) -> LuaResult<u32> {
    fire_named_event_state(state, "CRAFT_CLOSE", &[]);
    Ok(0)
}

fn no_headers(_state: &mut LuaState) -> LuaResult<u32> {
    Ok(0)
}

#[cfg(feature = "client-anniversary")]
fn update_window(state: &mut LuaState, change: impl FnOnce(&mut Window)) -> LuaResult<()> {
    change(&mut borrow_state_mut(state)?.classic_professions.craft);
    fire_named_event_state(state, "CRAFT_UPDATE", &[]);
    Ok(())
}

#[cfg(feature = "client-anniversary")]
fn is_enchanting(state: &mut LuaState) -> LuaResult<u32> {
    let line = borrow_state(state)?.classic_professions.craft_line;
    values::push_checked(state, line == Some(classic_professions::ENCHANTING));
    Ok(1)
}

#[cfg(feature = "client-anniversary")]
fn only_show_makeable(state: &mut LuaState) -> LuaResult<u32> {
    let makeable = values::flag_arg(state, 1);
    if borrow_state(state)?.classic_professions.craft.makeable_only != makeable {
        update_window(state, |window| window.makeable_only = makeable)?;
    }
    Ok(0)
}

/// No modeled enchantment has a cooldown.
#[cfg(feature = "client-anniversary")]
fn get_cooldown(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Nil);
    Ok(1)
}

#[cfg(feature = "client-anniversary")]
fn get_num_made(state: &mut LuaState) -> LuaResult<u32> {
    let (min, max) = recipe_argument(state)?.map_or((1, 1), |recipe| {
        (recipe.min_made.max(1), recipe.max_made.max(1))
    });
    push_number(state, min);
    push_number(state, max);
    Ok(2)
}

#[cfg(feature = "client-anniversary")]
fn get_recipe_link(state: &mut LuaState) -> LuaResult<u32> {
    let link = recipe_argument(state)?.map(values::recipe_link);
    push_optional(state, link)
}

#[cfg(feature = "client-anniversary")]
fn get_slots(state: &mut LuaState) -> LuaResult<u32> {
    let slots = {
        let sim = borrow_state(state)?;
        let professions = &sim.classic_professions;
        professions
            .craft_line
            .map(|line| list::enchant_slots(professions, line))
            .unwrap_or_default()
    };
    for slot in &slots {
        push_text(state, slot);
    }
    Ok(slots.len() as u32)
}

/// `GetCraftFilter(index)`: whether this dropdown entry is selected.
#[cfg(feature = "client-anniversary")]
fn get_filter(state: &mut LuaState) -> LuaResult<u32> {
    let selected = borrow_state(state)?.classic_professions.craft.slot;
    state.push(Val::Bool(selected == int_arg(state, 1).max(0) as usize));
    Ok(1)
}

#[cfg(feature = "client-anniversary")]
fn set_filter(state: &mut LuaState) -> LuaResult<u32> {
    let slot = int_arg(state, 1).max(0) as usize;
    if borrow_state(state)?.classic_professions.craft.slot != slot {
        update_window(state, |window| window.slot = slot)?;
    }
    Ok(0)
}
