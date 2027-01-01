//! Recipe-list filters over the simulator's recipe catalogue: name search,
//! learned/unlearned, makeable, skill-up, first-craft, category and item level
//! filters. Source-type and inventory-slot filters are stored, but the
//! catalogue carries no source or slot data, so they never exclude a recipe. See
//! `docs/specs/trade-skill-recipe-filters.md`.

use std::collections::BTreeSet;
use std::sync::LazyLock;

use super::item_spell::equip_location_token;

use crate::c_api::ensure_namespace;
use crate::lua_api::globals::missing_surface::professions::window_profession;
use crate::lua_api::globals::profession_data::{self, RecipeEntry, RelativeDifficulty};
use crate::lua_api::globals::real::stdlib_arguments::usage_integer;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string, create_table};
use crate::lua_api::state::SimState;
use crate::lua_api::state_types::crafting::{CraftingState, RecipeListFilters};
use crate::lua_bridge::{FromStack, stack_val, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};

/// INFERRED (R88h145 and Retail audit 8): a completed bag batch queues an
/// independent recipe-list refresh in the original Retail and Forever panels. INFERRED (clean room
/// request 635): a bag change does the same for the open profession of the Classic clients.
pub(crate) fn schedule_after_bag_update(state: &LuaState, event: &str) -> LuaResult<()> {
    use crate::client_profile::ACTIVE;
    let bag_event = if ACTIVE.shares_retail_12_api() {
        "BAG_UPDATE_DELAYED"
    } else {
        "BAG_UPDATE"
    };
    if event != bag_event {
        return Ok(());
    }
    let mut sim = borrow_state_mut(state)?;
    if sim.crafting.active_base_profession_id.is_some() {
        sim.crafting.recipe_bag_update_pending = true;
    }
    Ok(())
}

// INFERRED — the helper result and Forever SpellEffect input are not supplied,
// so this native predicate's verified success chain cannot be established.
fn can_trade_skill_show_crafting_ui(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Bool(false));
    Ok(1)
}

fn filters_show(crafting: &CraftingState, recipe: &RecipeEntry) -> bool {
    let filters = &crafting.recipe_filters;
    let learned_visible = if profession_data::is_recipe_known(crafting, recipe.recipe_id) {
        filters.show_learned
    } else {
        filters.show_unlearned
    };
    learned_visible
        && (!filters.only_available_for_orders
            || super::c_trade_skill_favorites::is_order_eligible(recipe.recipe_id))
        && !filters.filtered_category_ids.contains(&recipe.category_id)
        && recipe_slot_index(recipe)
            .is_none_or(|index| !filters.filtered_inventory_slots.contains(&index))
        && filters
            .item_level_range
            .is_none_or(|(min, max)| (min..=max).contains(&recipe.item_level))
}

type Method = (&'static str, rilua::vm::closure::RustFn);

const METHODS: &[Method] = &[
    ("SetRecipeItemNameFilter", set_name_filter),
    ("GetRecipeItemNameFilter", get_name_filter),
    ("GetFilteredRecipeIDs", get_filtered_recipe_ids),
];

/// Filter controls called only by the mainline-family Professions UI.
const MAINLINE_METHODS: &[Method] = &[
    ("GetShowLearned", get_show_learned),
    ("SetShowLearned", set_show_learned),
    ("GetShowUnlearned", get_show_unlearned),
    ("SetShowUnlearned", set_show_unlearned),
    ("GetOnlyShowMakeableRecipes", get_only_makeable),
    ("SetOnlyShowMakeableRecipes", set_only_makeable),
    ("GetOnlyShowSkillUpRecipes", get_only_skill_up),
    ("SetOnlyShowSkillUpRecipes", set_only_skill_up),
    ("GetOnlyShowFirstCraftRecipes", get_only_first_craft),
    ("SetOnlyShowFirstCraftRecipes", set_only_first_craft),
    ("IsRecipeSourceTypeFiltered", is_source_type_filtered),
    ("SetRecipeSourceTypeFilter", set_source_type_filter),
    ("ClearRecipeSourceTypeFilter", clear_source_type_filter),
    ("GetSourceTypeFilter", get_source_type_mask),
    ("SetSourceTypeFilter", set_source_type_mask),
    (
        "GetAllFilterableInventorySlotsCount",
        filterable_inventory_slot_count,
    ),
    (
        "GetFilterableInventorySlotName",
        filterable_inventory_slot_name,
    ),
    ("IsInventorySlotFiltered", is_inventory_slot_filtered),
    ("SetInventorySlotFilter", set_inventory_slot_filter),
    ("ClearInventorySlotFilter", clear_inventory_slot_filter),
    ("AreAnyInventorySlotsFiltered", any_inventory_slots_filtered),
    ("IsRecipeCategoryFiltered", is_category_filtered),
    ("SetRecipeCategoryFilter", set_category_filter),
    ("ClearRecipeCategoryFilter", clear_category_filter),
    ("AnyRecipeCategoriesFiltered", any_categories_filtered),
    ("SetRecipeItemLevelFilter", set_item_level_filter),
    ("GetRecipeItemLevelFilter", get_item_level_filter),
    ("IsRecipeSearchInProgress", is_search_in_progress),
    ("GetSubCategories", sub_categories),
    // A craft of several items has no repeat state here: each request is complete at once.
    ("IsRecipeRepeating", super::helpers::push_false::<()>),
    ("StopRecipeRepeat", super::helpers::checked::<()>),
];

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    use crate::client_profile::{ACTIVE, ClientProfile};
    if ACTIVE.is_vanilla_client() {
        return Ok(());
    }
    let table = ensure_namespace(state, "C_TradeSkillUI")?;
    let mainline = matches!(
        ACTIVE,
        ClientProfile::Retail | ClientProfile::Ptr | ClientProfile::WowForever
    );
    let extra: &[Method] = if mainline { MAINLINE_METHODS } else { &[] };
    for (name, func) in METHODS.iter().chain(extra) {
        table_set_rust_fn_static(state, table, name, *func)?;
    }
    if ACTIVE.shares_retail_12_api() {
        table_set_rust_fn_static(
            state,
            table,
            "SetOnlyShowAvailableForOrders",
            set_only_available_for_orders,
        )?;
    }
    if ACTIVE == ClientProfile::WowForever {
        // Forever TradeSkillUIDocumentation.lua:26-39 declares this method.
        table_set_rust_fn_static(
            state,
            table,
            "CanTradeSkillShowCraftingUI",
            can_trade_skill_show_crafting_ui,
        )?;
    }
    Ok(())
}

fn set_name_filter(state: &mut LuaState) -> LuaResult<u32> {
    // Cached ProfessionsTemplates explicitly uses nil to clear its search box.
    let filter = Option::<String>::from_stack(state, 1)?.unwrap_or_default();
    let mut sim = borrow_state_mut(state)?;
    if sim.crafting.recipe_name_filter != filter {
        sim.crafting.recipe_name_filter = filter;
        sim.crafting.recipe_filter_update_pending = true;
    }
    Ok(0)
}

fn get_name_filter(state: &mut LuaState) -> LuaResult<u32> {
    let filter = borrow_state(state)?.crafting.recipe_name_filter.clone();
    let value = create_string(state, &filter);
    state.push(value);
    Ok(1)
}

/// INFERRED: the filter hides a grey recipe and a recipe of a line that cannot rise.
fn gives_skill_up(sim: &SimState, recipe: &RecipeEntry) -> bool {
    recipe.can_skill_up(&sim.crafting)
        && recipe.relative_difficulty(&sim.crafting) != RelativeDifficulty::Trivial
}

fn filter_recipe_ids(sim: &SimState) -> LuaResult<Vec<i32>> {
    let filters = &sim.crafting.recipe_filters;
    let needle = sim.crafting.recipe_name_filter.to_lowercase();
    let mut ids = Vec::new();
    for recipe in profession_data::listed_recipes(&sim.crafting) {
        if !filters_show(&sim.crafting, recipe) || !recipe.name.to_lowercase().contains(&needle) {
            continue;
        }
        if super::c_trade_skill_source::source_filter_index(sim, recipe.recipe_id)
            .is_some_and(|index| filters.filtered_source_types.contains(&index))
        {
            continue;
        }
        if filters.only_skill_up && !gives_skill_up(sim, recipe) {
            continue;
        }
        if filters.only_first_craft
            && !super::c_trade_skill_first_craft::is_first_craft(&sim.crafting, recipe.recipe_id)
        {
            continue;
        }
        if filters.only_makeable
            && super::crafting_plan::listed_craft_count(sim, recipe.recipe_id)? == 0
        {
            continue;
        }
        ids.push(recipe.recipe_id);
    }
    Ok(ids)
}

fn get_filtered_recipe_ids(state: &mut LuaState) -> LuaResult<u32> {
    let ids = {
        let sim = borrow_state(state)?;
        filter_recipe_ids(&sim)?
    };
    let table = create_table(state);
    for (index, id) in ids.into_iter().enumerate() {
        super::helpers::set_table_array(state, table, (index + 1) as i64, Val::Num(id as f64));
    }
    state.push(table);
    Ok(1)
}

fn read_filters<T>(
    state: &mut LuaState,
    read: impl FnOnce(&RecipeListFilters) -> T,
) -> LuaResult<T> {
    Ok(read(&borrow_state(state)?.crafting.recipe_filters))
}

/// Applies a filter change and announces the recipe-list refresh.
fn update_filters(
    state: &mut LuaState,
    update: impl FnOnce(&mut RecipeListFilters),
) -> LuaResult<u32> {
    let mut sim = borrow_state_mut(state)?;
    let previous = sim.crafting.recipe_filters.clone();
    update(&mut sim.crafting.recipe_filters);
    if sim.crafting.recipe_filters != previous {
        sim.crafting.recipe_filter_update_pending = true;
    }
    Ok(0)
}

fn push_bool(state: &mut LuaState, value: bool) -> LuaResult<u32> {
    state.push(Val::Bool(value));
    Ok(1)
}

fn arg_truthy(state: &LuaState, index: i32) -> bool {
    !matches!(stack_val(state, index), Val::Nil | Val::Bool(false))
}

fn get_show_learned(state: &mut LuaState) -> LuaResult<u32> {
    let value = read_filters(state, |f| f.show_learned)?;
    push_bool(state, value)
}

fn set_show_learned(state: &mut LuaState) -> LuaResult<u32> {
    let value = arg_truthy(state, 1);
    update_filters(state, |f| f.show_learned = value)
}

fn get_show_unlearned(state: &mut LuaState) -> LuaResult<u32> {
    let value = read_filters(state, |f| f.show_unlearned)?;
    push_bool(state, value)
}

fn set_show_unlearned(state: &mut LuaState) -> LuaResult<u32> {
    let value = arg_truthy(state, 1);
    update_filters(state, |f| f.show_unlearned = value)
}

fn get_only_makeable(state: &mut LuaState) -> LuaResult<u32> {
    let value = read_filters(state, |f| f.only_makeable)?;
    push_bool(state, value)
}

fn set_only_makeable(state: &mut LuaState) -> LuaResult<u32> {
    let value = arg_truthy(state, 1);
    update_filters(state, |f| f.only_makeable = value)
}

fn get_only_skill_up(state: &mut LuaState) -> LuaResult<u32> {
    let value = read_filters(state, |f| f.only_skill_up)?;
    push_bool(state, value)
}

fn set_only_skill_up(state: &mut LuaState) -> LuaResult<u32> {
    let value = arg_truthy(state, 1);
    update_filters(state, |f| f.only_skill_up = value)
}

fn get_only_first_craft(state: &mut LuaState) -> LuaResult<u32> {
    let value = read_filters(state, |f| f.only_first_craft)?;
    push_bool(state, value)
}

fn set_only_first_craft(state: &mut LuaState) -> LuaResult<u32> {
    let value = arg_truthy(state, 1);
    update_filters(state, |f| f.only_first_craft = value)
}

fn is_source_type_filtered(state: &mut LuaState) -> LuaResult<u32> {
    let source = i32::from_stack(state, 1)?;
    let value = read_filters(state, |f| f.filtered_source_types.contains(&source))?;
    push_bool(state, value)
}

/// The second argument is the filtered state, as `SetSourceChecked` passes it.
fn set_source_type_filter(state: &mut LuaState) -> LuaResult<u32> {
    let source = i32::from_stack(state, 1)?;
    let filtered = arg_truthy(state, 2);
    update_filters(state, |f| {
        toggle(&mut f.filtered_source_types, source, filtered)
    })
}

fn clear_source_type_filter(state: &mut LuaState) -> LuaResult<u32> {
    update_filters(state, |f| f.filtered_source_types.clear())
}

/// Bit `n - 1` set means source index `n` is filtered out.
fn get_source_type_mask(state: &mut LuaState) -> LuaResult<u32> {
    let mask = read_filters(state, |f| {
        f.filtered_source_types
            .iter()
            .filter(|source| (1..=32).contains(*source))
            .fold(0u32, |mask, source| mask | (1 << (source - 1)))
    })?;
    state.push(Val::Num(f64::from(mask)));
    Ok(1)
}

fn set_source_type_mask(state: &mut LuaState) -> LuaResult<u32> {
    let mask = u32::from_stack(state, 1)?;
    update_filters(state, |f| {
        f.filtered_source_types = (1..=32)
            .filter(|bit| mask & (1 << (bit - 1)) != 0)
            .collect();
    })
}

/// INFERRED from the selected original Slots submenu: compact one-based
/// indices over distinct equip locations, stable across other recipe filters.
static FILTERABLE_INVENTORY_TYPES: LazyLock<Vec<u8>> = LazyLock::new(|| {
    profession_data::RECIPES
        .iter()
        .filter_map(recipe_inventory_type)
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect()
});

fn recipe_inventory_type(recipe: &RecipeEntry) -> Option<u8> {
    let inventory_type = crate::items::get_item(recipe.output_item_id)?.inventory_type;
    (inventory_type != 0).then_some(inventory_type)
}

fn recipe_slot_index(recipe: &RecipeEntry) -> Option<i32> {
    let inventory_type = recipe_inventory_type(recipe)?;
    let offset = FILTERABLE_INVENTORY_TYPES
        .binary_search(&inventory_type)
        .ok()?;
    Some(offset as i32 + 1)
}

fn filterable_inventory_slot_count(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Num(FILTERABLE_INVENTORY_TYPES.len() as f64));
    Ok(1)
}

fn filterable_inventory_slot_name(state: &mut LuaState) -> LuaResult<u32> {
    let index = i32::from_stack(state, 1)?;
    let inventory_type = index
        .checked_sub(1)
        .and_then(|offset| FILTERABLE_INVENTORY_TYPES.get(offset as usize))
        .ok_or_else(|| {
            runtime_error(format!(
                "inventory slot filter index {index} out of range ({} filterable slots)",
                FILTERABLE_INVENTORY_TYPES.len()
            ))
        })?;
    let name = super::helpers::global_val(state, equip_location_token(*inventory_type));
    state.push(name);
    Ok(1)
}

fn is_inventory_slot_filtered(state: &mut LuaState) -> LuaResult<u32> {
    let slot = i32::from_stack(state, 1)?;
    let value = read_filters(state, |f| f.filtered_inventory_slots.contains(&slot))?;
    push_bool(state, value)
}

/// The second argument is the shown (checked) state; an exclusive call leaves
/// only that slot shown.
fn set_inventory_slot_filter(state: &mut LuaState) -> LuaResult<u32> {
    let slot = i32::from_stack(state, 1)?;
    let shown = arg_truthy(state, 2);
    let exclusive = arg_truthy(state, 3);
    update_filters(state, |f| {
        if exclusive {
            f.filtered_inventory_slots = (1..=FILTERABLE_INVENTORY_TYPES.len() as i32)
                .filter(|index| *index != slot)
                .collect();
        }
        toggle(&mut f.filtered_inventory_slots, slot, !shown);
    })
}

fn clear_inventory_slot_filter(state: &mut LuaState) -> LuaResult<u32> {
    update_filters(state, |f| f.filtered_inventory_slots.clear())
}

fn any_inventory_slots_filtered(state: &mut LuaState) -> LuaResult<u32> {
    let value = read_filters(state, |f| !f.filtered_inventory_slots.is_empty())?;
    push_bool(state, value)
}

fn is_category_filtered(state: &mut LuaState) -> LuaResult<u32> {
    let category = i32::from_stack(state, 1)?;
    let value = read_filters(state, |f| f.filtered_category_ids.contains(&category))?;
    push_bool(state, value)
}

fn set_category_filter(state: &mut LuaState) -> LuaResult<u32> {
    let category = i32::from_stack(state, 1)?;
    let filtered = arg_truthy(state, 2);
    update_filters(state, |f| {
        toggle(&mut f.filtered_category_ids, category, filtered)
    })
}

fn clear_category_filter(state: &mut LuaState) -> LuaResult<u32> {
    update_filters(state, |f| f.filtered_category_ids.clear())
}

fn any_categories_filtered(state: &mut LuaState) -> LuaResult<u32> {
    let value = read_filters(state, |f| !f.filtered_category_ids.is_empty())?;
    push_bool(state, value)
}

fn set_item_level_filter(state: &mut LuaState) -> LuaResult<u32> {
    let min = i32::from_stack(state, 1)?;
    let max = i32::from_stack(state, 2)?;
    // The Professions UI clears the range with (0, 0).
    let range = (min, max) != (0, 0);
    update_filters(state, |f| f.item_level_range = range.then_some((min, max)))
}

/// VERIFIED (clean-room answer 651h): two numbers, 0 without a filter.
fn get_item_level_filter(state: &mut LuaState) -> LuaResult<u32> {
    let (min, max) = read_filters(state, |filters| filters.item_level_range)?.unwrap_or_default();
    state.push(Val::Num(min.into()));
    state.push(Val::Num(max.into()));
    Ok(2)
}

/// INFERRED: a search runs until the list update of the changed filter.
fn is_search_in_progress(state: &mut LuaState) -> LuaResult<u32> {
    let pending = borrow_state(state)?.crafting.recipe_filter_update_pending;
    push_bool(state, pending)
}

/// `GetSubCategories(categoryID) -> categoryID, ...`: the child categories that have recipes of the
/// open window (INFERRED); no value without one.
fn sub_categories(state: &mut LuaState) -> LuaResult<u32> {
    let usage = "Usage: C_TradeSkillUI.GetSubCategories(categoryID)";
    let parent = usage_integer(state, usage)?;
    let categories = match window_profession(state) {
        Some(line) => profession_data::sub_category_ids(line.base, parent),
        None => Vec::new(),
    };
    for &category in &categories {
        state.push(Val::Num(category.into()));
    }
    Ok(categories.len() as u32)
}

fn toggle(set: &mut BTreeSet<i32>, value: i32, present: bool) {
    if present {
        set.insert(value);
    } else {
        set.remove(&value);
    }
}

fn set_only_available_for_orders(state: &mut LuaState) -> LuaResult<u32> {
    let value = bool::from_stack(state, 1)?;
    update_filters(state, |f| f.only_available_for_orders = value)
}
