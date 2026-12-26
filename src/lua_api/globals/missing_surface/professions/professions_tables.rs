use super::{
    BLACKSMITHING_PROFESSION, COOKING_INVENTORY_SLOTS, COOKING_PROFESSION, FISHING_INVENTORY_SLOTS,
    FISHING_PROFESSION, MINING_PROFESSION, PROF0_INVENTORY_SLOTS, PROF1_INVENTORY_SLOTS,
    is_profession_unlearned, set_table_array,
};
use crate::lua_api::globals::profession_data;
use crate::lua_api::globals::profession_data::skill_lines::{
    LineRank, ProfessionLine, child_lines, find_line, line_rank, listed_child_lines,
};
use crate::lua_api::methods::{
    borrow_state, create_string, create_table, create_table_with_capacity, table_set,
    table_set_static,
};
use crate::lua_bridge::FromStack;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

const PROFESSION_TABLE_HASH_FIELDS: usize = 12;
const CATEGORY_TABLE_HASH_FIELDS: usize = 8;
const RECIPE_INFO_HASH_FIELDS: usize = 13;
const REAGENT_INFO_HASH_FIELDS: usize = 5;
const RECIPE_SCHEMATIC_HASH_FIELDS: usize = 6;

pub(super) fn skill_line_id_table(state: &mut LuaState) -> Val {
    let table = create_table(state);
    let mut slot = 0i64;
    for profession in profession_data::PROFESSIONS.iter() {
        if !is_profession_unlearned(state, profession.skill_line_id) {
            slot += 1;
            set_table_array(
                state,
                table,
                slot,
                Val::Num(profession.profession_id as f64),
            );
        }
    }
    table
}

pub(super) fn id_table(state: &mut LuaState, ids: &[i32]) -> Val {
    let table = create_table(state);
    for (index, recipe_id) in ids.iter().enumerate() {
        set_table_array(
            state,
            table,
            (index + 1) as i64,
            Val::Num(*recipe_id as f64),
        );
    }
    table
}

/// The lines that a player can choose for the selected profession, newest first. A client without
/// lines for expansions gives its learned professions.
pub(super) fn child_profession_tables(state: &mut LuaState) -> Val {
    let has_child_lines = !child_lines(&profession_data::PROFESSIONS[0]).is_empty();
    let lines = if has_child_lines {
        window_profession(state).map_or_else(Vec::new, |line| {
            let sim = borrow_state(state).expect("crafting state installed");
            listed_child_lines(&sim.crafting, line.base)
        })
    } else {
        profession_data::PROFESSIONS
            .iter()
            .filter(|base| !is_profession_unlearned(state, base.skill_line_id))
            .map(ProfessionLine::of_base)
            .collect()
    };
    let table = create_table(state);
    for (index, line) in lines.into_iter().enumerate() {
        let value = profession_table(state, Some(line));
        set_table_array(state, table, (index + 1) as i64, value);
    }
    table
}

pub(crate) fn profession_table(state: &mut LuaState, line: Option<ProfessionLine>) -> Val {
    let table = create_table_with_capacity(state, PROFESSION_TABLE_HASH_FIELDS);
    let id = line.map_or(0, |line| line.id);
    set_number_field(state, table, "professionID", f64::from(id));
    match line {
        Some(line) => populate_profession_table(state, table, line),
        None => populate_missing_profession_table(state, table),
    }
    table
}

/// VERIFIED on Retail (clean-room answer 231, Q1 and Q4): a failed lookup has the counter 0 and
/// empty names, and no `profession` or parent fields.
fn populate_missing_profession_table(state: &mut LuaState, table: Val) {
    set_number_field(state, table, "sourceCounter", 0.0);
    set_string_field(state, table, "professionName", "");
    set_string_field(state, table, "expansionName", "");
}

/// The rank of the character in a skill line.
pub(super) fn skill_rank(state: &LuaState, line_id: i32) -> LineRank {
    let sim = borrow_state(state).expect("crafting state installed");
    line_rank(&sim.crafting, line_id)
}

/// Write the category to the supplied table, or to a new one. VERIFIED on Retail (clean-room
/// answer 150, item 6): a root has no `parentCategoryID`, and an old value of a supplied table stays.
pub(super) fn category_table(
    state: &mut LuaState,
    category: Option<&profession_data::RecipeCategory>,
    supplied: Val,
) -> Val {
    let Some(category) = category else {
        return Val::Nil;
    };

    let table = match supplied {
        Val::Table(_) => supplied,
        _ => create_table_with_capacity(state, CATEGORY_TABLE_HASH_FIELDS),
    };
    let name = create_string(state, category.name);
    table_set_static(
        state,
        table,
        "categoryID",
        Val::Num(category.category_id as f64),
    );
    table_set_static(state, table, "name", name);
    if category.parent_category_id > 0 {
        let parent = Val::Num(category.parent_category_id as f64);
        table_set_static(state, table, "parentCategoryID", parent);
    }
    table_set_static(state, table, "uiOrder", Val::Num(category.ui_order as f64));
    set_category_progress(state, table, category);
    table
}

/// The rank bar of a category. VERIFIED on Retail and Forever (clean-room answer 159, A.5): the flag
/// and the skill line are in `TradeSkillCategory`, and a category without a bar writes no values.
/// The start rank 0 is simulator state; it is not part of the other two values.
fn set_category_progress(
    state: &mut LuaState,
    table: Val,
    category: &profession_data::RecipeCategory,
) {
    set_bool_field(state, table, "hasProgressBar", category.has_progress_bar);
    if !category.has_progress_bar {
        return;
    }
    let rank = skill_rank(state, category.skill_line);
    for (key, value) in [
        ("skillLineCurrentLevel", rank.current),
        ("skillLineMaxLevel", rank.maximum),
        ("skillLineStartingRank", 0),
    ] {
        set_number_field(state, table, key, f64::from(value));
    }
}

pub(super) fn recipe_info_table(
    state: &mut LuaState,
    recipe: Option<&profession_data::RecipeEntry>,
) -> Val {
    let table = create_table_with_capacity(state, RECIPE_INFO_HASH_FIELDS);
    match recipe {
        Some(recipe) => {
            let (learned, favorite) = {
                let sim = borrow_state(state).expect("crafting state installed");
                let learned = profession_data::is_recipe_known(&sim.crafting, recipe.recipe_id);
                let favorites = &sim.crafting.recipe_favorites;
                (learned, favorites.contains(recipe.recipe_id))
            };
            set_bool_field(state, table, "learned", learned);
            populate_recipe_info_table(state, table, recipe, favorite);
        }
        None => populate_missing_recipe_info_table(state, table),
    }
    table
}

pub(super) fn reagent_info_table(
    state: &mut LuaState,
    reagent: Option<&profession_data::ReagentSlot>,
) -> Val {
    let Some(reagent) = reagent else {
        return Val::Nil;
    };

    let table = create_table_with_capacity(state, REAGENT_INFO_HASH_FIELDS);
    table_set_static(state, table, "itemID", Val::Num(reagent.item_id as f64));
    table_set_static(
        state,
        table,
        "numRequired",
        Val::Num(reagent.quantity as f64),
    );
    table_set_static(
        state,
        table,
        "quantityRequired",
        Val::Num(reagent.quantity as f64),
    );
    table_set_static(state, table, "reagentType", Val::Num(1.0));
    let name = borrow_state(state)
        .ok()
        .and_then(|sim| sim.item_info(reagent.item_id))
        .map(|item| item.name)
        .unwrap_or("Unknown");
    let name = create_string(state, name);
    table_set_static(state, table, "name", name);
    table
}

pub(super) fn recipe_schematic_table(
    state: &mut LuaState,
    recipe: Option<&profession_data::RecipeEntry>,
) -> Val {
    let Some(recipe) = recipe else {
        return Val::Nil;
    };

    let table = create_table_with_capacity(state, RECIPE_SCHEMATIC_HASH_FIELDS);
    state.push(table);
    populate_recipe_schematic_table(state, table, recipe);
    table
}

fn reagent_slot_schematic_table(
    state: &mut LuaState,
    recipe: &profession_data::RecipeEntry,
) -> Val {
    let slots = borrow_state(state)
        .expect("crafting state installed")
        .crafting
        .reagents
        .recipe_slots
        .get(&recipe.recipe_id)
        .cloned()
        .expect("catalog recipe has a host schematic");
    crate::c_api::crafting_tables::schematic_slots(state, &slots)
}

fn populate_profession_table(state: &mut LuaState, table: Val, line: ProfessionLine) {
    let base = line.base;
    let rank = skill_rank(state, line.id);
    let counter = borrow_state(state)
        .expect("crafting state installed")
        .crafting
        .source_counter;
    set_number_field(state, table, "sourceCounter", f64::from(counter));
    set_number_field(state, table, "profession", f64::from(base.profession));
    set_string_field(state, table, "professionName", line.name);
    set_string_field(state, table, "expansionName", line.expansion_name());
    if let Some(parent) = line.parent() {
        set_number_field(
            state,
            table,
            "parentProfessionID",
            f64::from(parent.profession_id),
        );
        set_string_field(state, table, "parentProfessionName", parent.name);
    }
    for (key, value) in [
        ("skillLevel", rank.current),
        ("maxSkillLevel", rank.maximum),
        ("skillModifier", base.skill_modifier),
        ("skillLineID", line.id),
        ("iconFileID", base.icon),
    ] {
        set_number_field(state, table, key, f64::from(value));
    }
}

fn populate_missing_recipe_info_table(state: &mut LuaState, table: Val) {
    set_number_field(state, table, "recipeID", 0.0);
    table_set_static(state, table, "name", Val::Nil);
    set_bool_field(state, table, "craftable", false);
}

fn populate_recipe_info_table(
    state: &mut LuaState,
    table: Val,
    recipe: &profession_data::RecipeEntry,
    favorite: bool,
) {
    set_number_field(state, table, "recipeID", recipe.recipe_id as f64);
    set_string_field(state, table, "name", recipe.name);
    set_bool_field(state, table, "craftable", recipe.craftable);
    if cfg!(any(
        feature = "retail-12-1-5",
        feature = "client-wowforever"
    )) {
        // R88h142: schema default for catalog recipes without an overriding capability.
        set_bool_field(state, table, "canCreateMultiple", true);
    }
    set_number_field(state, table, "categoryID", recipe.category_id as f64);
    set_number_field(state, table, "itemLevel", recipe.item_level as f64);
    populate_recipe_difficulty(state, table, recipe);
    set_bool_field(state, table, "favorite", favorite);
    let first_craft = crate::c_api::c_trade_skill_first_craft::is_first_craft(
        &borrow_state(state)
            .expect("crafting state installed")
            .crafting,
        recipe.recipe_id,
    );
    set_bool_field(state, table, "firstCraft", first_craft);
}

/// VERIFIED on Retail (clean-room answer 150, item 2): `maxTrivialLevel` is the grey rank.
fn populate_recipe_difficulty(
    state: &mut LuaState,
    table: Val,
    recipe: &profession_data::RecipeEntry,
) {
    let (difficulty, skill_ups, can_skill_up) = {
        let sim = borrow_state(state).expect("crafting state installed");
        (
            recipe.relative_difficulty(&sim.crafting) as i32,
            recipe.num_skill_ups(&sim.crafting),
            recipe.can_skill_up(&sim.crafting),
        )
    };
    set_number_field(state, table, "relativeDifficulty", f64::from(difficulty));
    set_number_field(state, table, "maxTrivialLevel", recipe.grey_rank as f64);
    set_number_field(state, table, "numSkillUps", f64::from(skill_ups));
    set_bool_field(state, table, "canSkillUp", can_skill_up);
}

fn populate_recipe_schematic_table(
    state: &mut LuaState,
    table: Val,
    recipe: &profession_data::RecipeEntry,
) {
    let reagent_slot_schematics = reagent_slot_schematic_table(state, recipe);
    set_number_field(state, table, "recipeID", recipe.recipe_id as f64);
    set_string_field(state, table, "name", recipe.name);
    if recipe.output_item_id == 0 {
        table_set_static(state, table, "outputItemID", Val::Nil);
    } else {
        set_number_field(state, table, "outputItemID", recipe.output_item_id as f64);
    }
    set_number_field(state, table, "quantityMin", recipe.output_quantity as f64);
    set_number_field(state, table, "quantityMax", recipe.output_quantity as f64);
    table_set_static(
        state,
        table,
        "reagentSlotSchematics",
        reagent_slot_schematics,
    );
}

pub(super) fn set_number_field(state: &mut LuaState, table: Val, key: &str, value: f64) {
    table_set(state, table, key, Val::Num(value));
}

fn set_bool_field(state: &mut LuaState, table: Val, key: &str, value: bool) {
    table_set(state, table, key, Val::Bool(value));
}

fn set_string_field(state: &mut LuaState, table: Val, key: &str, value: &str) {
    let string = create_string(state, value);
    table_set(state, table, key, string);
}

/// The selected line, or the first learned profession before a selection.
pub(super) fn selected_profession(state: &mut LuaState) -> Option<ProfessionLine> {
    let selected = borrow_state(state)
        .ok()
        .and_then(|sim| sim.crafting.selected_profession_id);
    let line = match selected {
        Some(id) => find_line(id)?,
        None => return first_learned_profession(state),
    };
    (!is_profession_unlearned(state, line.base.skill_line_id)).then_some(line)
}

/// The selected line, else the open profession without a child line.
///
/// VERIFIED on Retail and Forever (clean-room answer 159, A.4): the categories do not depend on the
/// child line. INFERRED: the same for the other callers, and on PTR. A pending change gives none.
pub(super) fn window_profession(state: &mut LuaState) -> Option<ProfessionLine> {
    selected_profession(state).or_else(|| open_profession(state))
}

fn open_profession(state: &LuaState) -> Option<ProfessionLine> {
    let sim = borrow_state(state).ok()?;
    let crafting = &sim.crafting;
    if crafting.data_source_change.is_some() {
        return None;
    }
    crafting.active_base_profession_id.and_then(find_line)
}

fn first_learned_profession(state: &LuaState) -> Option<ProfessionLine> {
    profession_data::PROFESSIONS
        .iter()
        .find(|p| !is_profession_unlearned(state, p.skill_line_id))
        .map(ProfessionLine::of_base)
}

pub(super) fn profession_slots(profession: i32) -> &'static [i32] {
    match profession {
        BLACKSMITHING_PROFESSION => PROF0_INVENTORY_SLOTS,
        MINING_PROFESSION => PROF1_INVENTORY_SLOTS,
        COOKING_PROFESSION => COOKING_INVENTORY_SLOTS,
        FISHING_PROFESSION => FISHING_INVENTORY_SLOTS,
        _ => &[],
    }
}

pub(super) fn profession_for_inventory_slot(slot: i32) -> Option<i32> {
    match slot {
        20..=22 => Some(BLACKSMITHING_PROFESSION),
        23..=25 => Some(MINING_PROFESSION),
        26 | 27 => Some(COOKING_PROFESSION),
        28 => Some(FISHING_PROFESSION),
        _ => None,
    }
}

pub(super) fn reagent_index_from_stack(state: &mut LuaState) -> LuaResult<usize> {
    let index = i32::from_stack(state, 2)?;
    Ok(index.saturating_sub(1) as usize)
}

pub(super) fn item_link_value(state: &mut LuaState, item_id: u32) -> Option<Val> {
    if item_id == 0 {
        return None;
    }

    let item = borrow_state(state).ok()?.item_info(item_id)?;
    Some(create_string(
        state,
        &format!(
            "|cffffffff|Hitem:{item_id}::::::::80:::::|h[{}]|h|r",
            item.name
        ),
    ))
}

pub(super) fn item_icon(state: &LuaState, item_id: u32) -> f64 {
    let icon = borrow_state(state)
        .ok()
        .and_then(|sim| sim.item_icon(item_id));
    f64::from(icon.unwrap_or(134400))
}
