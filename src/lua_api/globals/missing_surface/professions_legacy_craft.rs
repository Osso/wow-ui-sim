use crate::c_api::c_trade_skill_cooldown::push_recipe_cooldown;
use crate::c_api::crafting_execution::craft_recipe;
use crate::lua_api::globals::profession_data;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string};
use crate::lua_api::script_helpers::fire_named_event_state;
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
use crate::spell_description_resolver::resolve_spell_description;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

use super::professions_tables::{item_icon, item_link_value, selected_profession, skill_rank};
use super::selected_or_first_line;

type CraftGlobal = (&'static str, fn(&mut LuaState) -> LuaResult<u32>);

pub(super) fn register_legacy_craft_globals(state: &mut LuaState) -> LuaResult<()> {
    register_globals(state, LEGACY_CRAFT_FRAME_GLOBALS)?;
    register_globals(state, LEGACY_CRAFT_RECIPE_GLOBALS)?;
    register_globals(state, LEGACY_CRAFT_ACTION_GLOBALS)
}

const LEGACY_CRAFT_FRAME_GLOBALS: &[CraftGlobal] = &[
    ("CloseCraft", close_craft),
    ("CraftIsEnchanting", craft_is_enchanting),
    ("GetCraftButtonToken", get_craft_button_token),
    ("GetCraftDisplaySkillLine", get_craft_display_skill_line),
    ("GetCraftFilter", get_craft_filter),
    ("GetCraftName", get_craft_name),
    ("GetCraftSelectionIndex", get_craft_selection_index),
    ("GetCraftSlots", get_craft_slots),
    ("GetPetTrainingPoints", get_pet_training_points),
    ("SetCraftFilter", set_craft_filter),
];

const LEGACY_CRAFT_RECIPE_GLOBALS: &[CraftGlobal] = &[
    ("GetCraftCooldown", get_craft_cooldown),
    ("GetCraftDescription", get_craft_description),
    ("GetCraftIcon", get_craft_icon),
    ("GetCraftInfo", get_craft_info),
    ("GetCraftItemLink", get_craft_item_link),
    ("GetCraftNumMade", get_craft_num_made),
    ("GetCraftNumReagents", get_craft_num_reagents),
    ("GetCraftReagentInfo", get_craft_reagent_info),
    ("GetCraftReagentItemLink", get_craft_reagent_item_link),
    ("GetCraftRecipeLink", get_craft_recipe_link),
    ("GetCraftSpellFocus", get_craft_spell_focus),
    ("GetNumCrafts", get_num_crafts),
];

const LEGACY_CRAFT_ACTION_GLOBALS: &[CraftGlobal] = &[
    ("CollapseCraftSkillLine", collapse_craft_skill_line),
    ("DoCraft", do_craft),
    ("ExpandCraftSkillLine", expand_craft_skill_line),
    ("SelectCraft", select_craft),
];

fn register_globals(state: &mut LuaState, globals: &[CraftGlobal]) -> LuaResult<()> {
    for (name, function) in globals {
        table_set_rust_fn_static(state, state.global, name, *function)?;
    }
    Ok(())
}

fn get_num_crafts(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Num(legacy_craft_recipes().len() as f64));
    Ok(1)
}

fn get_craft_info(state: &mut LuaState) -> LuaResult<u32> {
    let craft_index = i32::from_stack(state, 1)?;
    let recipe = legacy_craft_recipe(craft_index);

    let craft_name = recipe_string_field(state, recipe, |recipe| recipe.name);
    let craft_difficulty = legacy_craft_difficulty(state, recipe)?;

    state.push(craft_name);
    state.push(Val::Nil);
    state.push(craft_difficulty);
    state.push(Val::Num(legacy_craft_available_count(recipe) as f64));
    state.push(Val::Bool(true));
    state.push(Val::Num(0.0));
    state.push(Val::Num(0.0));
    Ok(7)
}

fn get_craft_name(state: &mut LuaState) -> LuaResult<u32> {
    let name = selected_profession(state)
        .map(|profession| profession.name)
        .unwrap_or("Blacksmithing");
    let name = create_string(state, name);
    state.push(name);
    Ok(1)
}

/// Name of the global string on the create button. VERIFIED (answer 499): `USE` without an
/// active craft. Mists never opens the craft window for a profession here.
fn get_craft_button_token(state: &mut LuaState) -> LuaResult<u32> {
    let token = create_string(state, "USE");
    state.push(token);
    Ok(1)
}

fn craft_is_enchanting(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Bool(false));
    Ok(1)
}

fn get_craft_display_skill_line(state: &mut LuaState) -> LuaResult<u32> {
    let line = selected_or_first_line(state);
    let rank = skill_rank(state, line.id);
    let name = create_string(state, line.name);
    state.push(name);
    state.push(Val::Num(f64::from(rank.current)));
    state.push(Val::Num(f64::from(rank.maximum)));
    Ok(3)
}

fn select_craft(state: &mut LuaState) -> LuaResult<u32> {
    let craft_index = i32::from_stack(state, 1)?;
    if legacy_craft_recipe(craft_index).is_some() {
        borrow_state_mut(state)?.crafting.selected_craft_index = Some(craft_index);
    }
    Ok(0)
}

fn get_craft_selection_index(state: &mut LuaState) -> LuaResult<u32> {
    let selected_index = borrow_state(state)?
        .crafting
        .selected_craft_index
        .unwrap_or(1);
    state.push(Val::Num(selected_index as f64));
    Ok(1)
}

fn get_craft_icon(state: &mut LuaState) -> LuaResult<u32> {
    let craft_index = i32::from_stack(state, 1)?;
    let icon = legacy_craft_recipe(craft_index)
        .map(|recipe| item_icon(state, recipe.output_item_id))
        .unwrap_or(134400.0);
    state.push(Val::Num(icon));
    Ok(1)
}

fn get_craft_num_made(state: &mut LuaState) -> LuaResult<u32> {
    let craft_index = i32::from_stack(state, 1)?;
    let quantity = legacy_craft_recipe(craft_index)
        .map(|recipe| recipe.output_quantity)
        .unwrap_or(1);
    state.push(Val::Num(quantity as f64));
    state.push(Val::Num(quantity as f64));
    Ok(2)
}

fn get_craft_description(state: &mut LuaState) -> LuaResult<u32> {
    let craft_index = i32::from_stack(state, 1)?;
    let spell_id =
        legacy_craft_recipe(craft_index).and_then(|recipe| u32::try_from(recipe.recipe_id).ok());
    let description = match spell_id {
        Some(spell_id) => resolve_spell_description(&*borrow_state(state)?, spell_id),
        None => String::new(),
    };

    let description = if description.is_empty() {
        Val::Nil
    } else {
        create_string(state, &description)
    };
    state.push(description);
    Ok(1)
}

fn get_craft_cooldown(state: &mut LuaState) -> LuaResult<u32> {
    let recipe = legacy_craft_recipe(i32::from_stack(state, 1)?);
    push_recipe_cooldown(state, recipe.map(|recipe| recipe.recipe_id as u32))
}

fn get_craft_num_reagents(state: &mut LuaState) -> LuaResult<u32> {
    let craft_index = i32::from_stack(state, 1)?;
    let count = legacy_craft_recipe(craft_index)
        .map(|recipe| recipe.reagents.len())
        .unwrap_or(0);
    state.push(Val::Num(count as f64));
    Ok(1)
}

fn get_craft_reagent_info(state: &mut LuaState) -> LuaResult<u32> {
    let reagent = reagent_from_stack(state)?;
    let (item, icon) = {
        let sim = borrow_state(state)?;
        (
            reagent.and_then(|reagent| sim.item_info(reagent.item_id)),
            sim.shown_item_icon(reagent.map_or(0, |reagent| reagent.item_id)),
        )
    };

    let reagent_name = match item {
        Some(item) => create_string(state, item.name),
        None => Val::Nil,
    };
    state.push(reagent_name);
    state.push(Val::Num(f64::from(icon)));
    state.push(Val::Num(reagent_quantity(reagent) as f64));
    state.push(Val::Num(reagent_quantity(reagent) as f64));
    Ok(4)
}

fn get_craft_spell_focus(state: &mut LuaState) -> LuaResult<u32> {
    let recipe = legacy_craft_recipe(i32::from_stack(state, 1)?);
    let Some(focus) = recipe
        .map(|recipe| recipe.focus)
        .filter(|focus| !focus.is_empty())
    else {
        return Ok(0);
    };
    let is_near = borrow_state(state)?.crafting.is_near_focus(focus);
    let focus = create_string(state, focus);
    state.push(focus);
    state.push(Val::Bool(is_near));
    Ok(2)
}

fn get_craft_item_link(state: &mut LuaState) -> LuaResult<u32> {
    let craft_index = i32::from_stack(state, 1)?;
    let link = legacy_craft_recipe(craft_index)
        .and_then(|recipe| item_link_value(state, recipe.output_item_id));
    state.push(link.unwrap_or(Val::Nil));
    Ok(1)
}

fn get_craft_reagent_item_link(state: &mut LuaState) -> LuaResult<u32> {
    let reagent = reagent_from_stack(state)?;
    let link = reagent.and_then(|reagent| item_link_value(state, reagent.item_id));
    state.push(link.unwrap_or(Val::Nil));
    Ok(1)
}

fn get_craft_recipe_link(state: &mut LuaState) -> LuaResult<u32> {
    let craft_index = i32::from_stack(state, 1)?;
    let link = legacy_craft_recipe(craft_index).map(profession_data::recipe_chat_link);
    match link {
        Some(link) => {
            let link = create_string(state, &link);
            state.push(link);
        }
        None => state.push(Val::Nil),
    }
    Ok(1)
}

fn get_craft_slots(_state: &mut LuaState) -> LuaResult<u32> {
    Ok(0)
}

fn get_craft_filter(state: &mut LuaState) -> LuaResult<u32> {
    let index = Option::<i32>::from_stack(state, 1)?.unwrap_or(0);
    state.push(Val::Bool(index == 0));
    Ok(1)
}

fn get_pet_training_points(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Num(0.0));
    state.push(Val::Num(0.0));
    Ok(2)
}

fn set_craft_filter(_state: &mut LuaState) -> LuaResult<u32> {
    Ok(0)
}

fn expand_craft_skill_line(_state: &mut LuaState) -> LuaResult<u32> {
    Ok(0)
}

fn collapse_craft_skill_line(_state: &mut LuaState) -> LuaResult<u32> {
    Ok(0)
}

fn do_craft(state: &mut LuaState) -> LuaResult<u32> {
    let craft_index = i32::from_stack(state, 1)?;
    if let Some(recipe) = legacy_craft_recipe(craft_index) {
        let _ = craft_recipe(state, recipe.recipe_id, 1);
    }
    Ok(0)
}

fn close_craft(state: &mut LuaState) -> LuaResult<u32> {
    fire_named_event_state(state, "CRAFT_CLOSE", &[]);
    Ok(0)
}

/// The recipes of the first profession, Blacksmithing.
fn legacy_craft_recipes() -> &'static [profession_data::RecipeEntry] {
    let recipes = &profession_data::RECIPES;
    let first = recipes[0].profession_line;
    &recipes[..recipes.partition_point(|recipe| recipe.profession_line == first)]
}

fn legacy_craft_recipe(craft_index: i32) -> Option<&'static profession_data::RecipeEntry> {
    usize::try_from(craft_index.saturating_sub(1))
        .ok()
        .and_then(|index| legacy_craft_recipes().get(index))
}

fn reagent_from_stack(
    state: &mut LuaState,
) -> LuaResult<Option<&'static profession_data::ReagentSlot>> {
    let craft_index = i32::from_stack(state, 1)?;
    let reagent_index = i32::from_stack(state, 2)?.saturating_sub(1) as usize;
    Ok(legacy_craft_recipe(craft_index).and_then(|recipe| recipe.reagents.get(reagent_index)))
}

fn recipe_string_field(
    state: &mut LuaState,
    recipe: Option<&profession_data::RecipeEntry>,
    field: fn(&profession_data::RecipeEntry) -> &str,
) -> Val {
    recipe
        .map(|recipe| create_string(state, field(recipe)))
        .unwrap_or(Val::Nil)
}

fn legacy_craft_difficulty(
    state: &mut LuaState,
    recipe: Option<&profession_data::RecipeEntry>,
) -> LuaResult<Val> {
    let Some(recipe) = recipe else {
        return Ok(Val::Nil);
    };
    let difficulty = recipe.relative_difficulty(&borrow_state(state)?.crafting);
    Ok(create_string(state, difficulty.token()))
}

fn legacy_craft_available_count(recipe: Option<&profession_data::RecipeEntry>) -> i32 {
    recipe.filter(|recipe| recipe.craftable).map_or(0, |_| 1)
}

fn reagent_quantity(reagent: Option<&profession_data::ReagentSlot>) -> i32 {
    reagent.map(|reagent| reagent.quantity).unwrap_or(0)
}
