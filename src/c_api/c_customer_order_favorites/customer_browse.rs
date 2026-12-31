//! Customer browse catalog projected from the simulator's order-eligible recipes.
use crate::client_profile::ACTIVE;
use crate::lua_api::globals::profession_data;
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, create_string, table_get, table_set, table_set_num,
    val_to_string,
};
use crate::lua_bridge::{FromStack, stack_val, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

// VERIFIED IDs: CraftingOrder + SkillLineAbility + TradeSkillCategory 12.1.5.70783,
// see data/db2/retail-12.1.5.70783/crafting-customer-catalog.tsv.
// INFERRED R88h119: customer categories are a local projection of eligible recipe categories.
struct Category {
    id: i32,
    name: &'static str,
    order: i32,
}
const CATEGORIES: &[Category] = &[
    Category {
        id: 1675,
        name: "Weapons",
        order: 50,
    },
    Category {
        id: 2227,
        name: "Profession Equipment",
        order: 70,
    },
    Category {
        id: 2012,
        name: "Competitor's Plate (PvP)",
        order: 80,
    },
];
struct OptionRecord {
    ability: i32,
    spell: i32,
    skill_up: i32,
    category: i32,
    house_id: i32,
}
const RECIPES: &[OptionRecord] = &[
    OptionRecord {
        ability: 46625,
        spell: 365729,
        skill_up: 2822,
        category: 1675,
        house_id: 1,
    },
    OptionRecord {
        ability: 46644,
        spell: 365730,
        skill_up: 2822,
        category: 1675,
        house_id: 1,
    },
    OptionRecord {
        ability: 49927,
        spell: 438914,
        skill_up: 2872,
        category: 2012,
        house_id: 1,
    },
    OptionRecord {
        ability: 49928,
        spell: 438915,
        skill_up: 2872,
        category: 2012,
        house_id: 1,
    },
    OptionRecord {
        ability: 52333,
        spell: 1229598,
        skill_up: 2907,
        category: 2227,
        house_id: 1,
    },
    OptionRecord {
        ability: 52334,
        spell: 1229599,
        skill_up: 2907,
        category: 2227,
        house_id: 1,
    },
];

/// The order recipes that the recipe table of the client has.
fn client_recipes() -> impl Iterator<Item = &'static OptionRecord> {
    RECIPES
        .iter()
        .filter(|row| profession_data::get_recipe(row.spell).is_some())
}

/// The categories with an order recipe of the client.
fn client_categories() -> impl Iterator<Item = &'static Category> {
    CATEGORIES
        .iter()
        .filter(|category| client_recipes().any(|row| row.category == category.id))
}

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    if !ACTIVE.shares_retail_12_api() {
        return Ok(());
    }
    // CraftingOrderUIDocumentation.lua:78,130,139,252,271 (Retail, PTR, Forever).
    let orders = crate::c_api::ensure_namespace(state, "C_CraftingOrders")?;
    for (name, function) in [
        ("ParseCustomerOptions", parse as rilua::RustFn),
        ("GetCustomerCategories", categories),
        ("GetCustomerOptions", options),
        ("OpenCustomerCraftingOrders", open),
        ("CloseCustomerCraftingOrders", close),
    ] {
        table_set_rust_fn_static(state, orders, name, function)?;
    }
    register_form_queries(state, orders)
}

fn register_form_queries(
    state: &mut LuaState,
    orders: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
) -> LuaResult<()> {
    table_set_rust_fn_static(
        state,
        orders,
        "CalculateCraftingOrderPostingFee",
        posting_fee,
    )?;
    let trade = crate::c_api::ensure_namespace(state, "C_TradeSkillUI")?;
    table_set_rust_fn_static(
        state,
        trade,
        "GetProfessionNameForSkillLineAbility",
        profession_name,
    )?;
    Ok(())
}

// VERIFIED: CraftingOrderHouse 12.1.5.70783 row 1 has three equal BaseDepositCost fields.
// INFERRED: project the row's base deposit for the three customer order types/durations.
fn posting_fee(state: &mut LuaState) -> LuaResult<u32> {
    let ability = i32::from_stack(state, 1)?;
    let kind = i32::from_stack(state, 2)?;
    let duration = i32::from_stack(state, 3)?;
    let fee = borrow_state(state)?
        .crafting
        .reagents
        .order_posting_fees
        .get(&(ability, kind, duration))
        .copied();
    let fee = fee
        .or_else(|| base_posting_fee(ability, kind, duration))
        .ok_or_else(|| {
            rilua::runtime_error("native-unknown: no supplied crafting order posting fee")
        })?;
    state.push(Val::Num(fee as f64));
    Ok(1)
}

fn base_posting_fee(ability: i32, kind: i32, duration: i32) -> Option<u64> {
    let row = client_recipes().find(|row| row.ability == ability)?;
    if !(0..=2).contains(&kind) || !(0..=2).contains(&duration) {
        return None;
    }
    // All three columns of the pinned house row are equal; native adjustments are unknown.
    (row.house_id == 1).then_some(50000)
}

fn profession_name(state: &mut LuaState) -> LuaResult<u32> {
    let ability = i32::from_stack(state, 1)?;
    let profession = borrow_state(state)?
        .crafting
        .reagents
        .order_recipes
        .get(&ability)
        .and_then(|&spell| profession_data::get_profession_for_recipe(spell));
    let profession = profession.ok_or_else(|| {
        rilua::runtime_error(format!(
            "native-unknown: no profession catalog mapping for skill line ability {ability}"
        ))
    })?;
    let name = create_string(state, profession.name);
    state.push(name);
    Ok(1)
}

pub(crate) fn order_recipe_mapping() -> impl Iterator<Item = (i32, i32)> {
    client_recipes().map(|row| (row.ability, row.spell))
}

fn parse(state: &mut LuaState) -> LuaResult<u32> {
    borrow_state_mut(state)?
        .crafting
        .reagents
        .customer_options_parsed = true;
    dispatch_event_now(state, "CRAFTINGORDERS_CUSTOMER_OPTIONS_PARSED", &[])?;
    Ok(0)
}
fn open(state: &mut LuaState) -> LuaResult<u32> {
    borrow_state_mut(state)?
        .crafting
        .reagents
        .customer_session_open = true;
    Ok(0)
}
fn close(state: &mut LuaState) -> LuaResult<u32> {
    let mut sim = borrow_state_mut(state)?;
    sim.crafting.reagents.customer_session_open = false;
    sim.crafting.reagents.customer_options_parsed = false;
    sim.crafting.reagents.customer_order_request = None;
    Ok(0)
}
fn number(state: &mut LuaState, table: Val, key: &str, value: i32) {
    table_set(state, table, key, Val::Num(f64::from(value)));
}
fn text(state: &mut LuaState, table: Val, key: &str, value: &str) {
    let value = create_string(state, value);
    table_set(state, table, key, value);
}
fn push_entry(state: &mut LuaState, list: Val, index: usize, entry: Val) {
    if let Val::Table(list) = list {
        table_set_num(state, list, (index + 1) as f64, entry);
    }
}
fn categories(state: &mut LuaState) -> LuaResult<u32> {
    let list = crate::c_api::crafting_tables::rooted_table(state);
    if borrow_state(state)?
        .crafting
        .reagents
        .customer_options_parsed
    {
        for (index, row) in client_categories().enumerate() {
            let entry = crate::c_api::crafting_tables::rooted_table(state);
            number(state, entry, "categoryID", row.id);
            number(state, entry, "uiSortOrder", row.order);
            number(state, entry, "type", 0); // Enum.CraftingOrderCustomerCategoryType.Primary
            text(state, entry, "categoryName", row.name);
            push_entry(state, list, index, entry);
        }
    }
    state.push(list);
    Ok(1)
}
fn optional_num(state: &mut LuaState, table: Val, key: &str) -> Option<i32> {
    match table_get(state, table, key) {
        Val::Num(n) => Some(n as i32),
        _ => None,
    }
}
fn flag(state: &mut LuaState, table: Val, key: &str) -> bool {
    table_get(state, table, key) == Val::Bool(true)
}
struct Search {
    text: String,
    category: Option<i32>,
    nested: bool,
    favorites: bool,
    current_expansion: bool,
    usable: bool,
    min: i32,
    max: i32,
    qualities: [bool; 7],
}
fn read_search(state: &mut LuaState, params: Val) -> Search {
    let filters = table_get(state, params, "categoryFilters");
    let search_text = table_get(state, params, "searchText");
    let quality_keys = [
        "includePoor",
        "includeCommon",
        "includeUncommon",
        "includeRare",
        "includeEpic",
        "includeLegendary",
        "includeArtifact",
    ];
    Search {
        text: val_to_string(state, search_text)
            .unwrap_or_default()
            .to_lowercase(),
        category: optional_num(state, filters, "primaryCategoryID"),
        nested: optional_num(state, filters, "secondaryCategoryID").is_some()
            || optional_num(state, filters, "tertiaryCategoryID").is_some(),
        favorites: flag(state, params, "isFavoritesSearch"),
        current_expansion: flag(state, params, "currentExpansionOnly"),
        usable: flag(state, params, "usableOnly"),
        min: optional_num(state, params, "minLevel").unwrap_or(0),
        max: optional_num(state, params, "maxLevel").unwrap_or(0),
        qualities: quality_keys.map(|key| flag(state, params, key)),
    }
}
struct ResultRow {
    option: &'static OptionRecord,
    recipe: &'static profession_data::RecipeEntry,
    item: &'static crate::items::ItemInfo,
    can_use: bool,
}
fn matches_search(
    search: &Search,
    entry: &ResultRow,
    favorites: &std::collections::HashSet<i32>,
) -> bool {
    if search.favorites {
        return favorites.contains(&entry.option.spell);
    }
    let item = entry.item;
    if search.nested
        || search
            .category
            .is_some_and(|id| id != entry.option.category)
    {
        return false;
    }
    if !entry.recipe.name.to_lowercase().contains(&search.text)
        && !item.name.to_lowercase().contains(&search.text)
    {
        return false;
    }
    matches_item_filters(search, entry)
}

fn matches_item_filters(search: &Search, entry: &ResultRow) -> bool {
    let item = entry.item;
    if search.current_expansion && i32::from(item.expansion_id) != ACTIVE.current_expansion_level()
    {
        return false;
    }
    if search.usable && !entry.can_use {
        return false;
    }
    let required_level = i32::from(item.required_level);
    if required_level < search.min || (search.max > 0 && required_level > search.max) {
        return false;
    }
    search
        .qualities
        .get(usize::from(item.quality))
        .copied()
        .unwrap_or(false)
}
fn rows(state: &LuaState, search: &Search) -> LuaResult<Vec<ResultRow>> {
    let sim = borrow_state(state)?;
    if !sim.crafting.reagents.customer_options_parsed {
        return Ok(Vec::new());
    }
    let rows = client_recipes()
        .filter_map(|option| {
            let recipe = profession_data::get_recipe(option.spell)?;
            let item = sim.item_info(recipe.output_item_id)?;
            let can_use = sim.player.level as i32 >= i32::from(item.required_level);
            Some(ResultRow {
                option,
                recipe,
                item,
                can_use,
            })
        })
        .filter(|row| matches_search(search, row, &sim.crafting.customer_order_favorites))
        .collect();
    Ok(rows)
}
fn option_table(state: &mut LuaState, row: &ResultRow) -> Val {
    let table = crate::c_api::crafting_tables::rooted_table(state);
    let r = row.option;
    let item = row.item;
    number(state, table, "skillLineAbilityID", r.ability);
    number(state, table, "professionID", 164); // Blacksmithing SkillLine.ID, proven by ability rows.
    number(state, table, "skillUpSkillLineID", r.skill_up);
    number(state, table, "spellID", r.spell);
    number(state, table, "itemID", row.recipe.output_item_id as i32);
    text(state, table, "itemName", item.name);
    number(state, table, "primaryCategoryID", r.category);
    number(state, table, "iLvlMin", i32::from(item.item_level));
    number(state, table, "quality", i32::from(item.quality));
    number(state, table, "level", i32::from(item.required_level));
    number(state, table, "expansionID", i32::from(item.expansion_id));
    table_set(state, table, "canUse", Val::Bool(row.can_use));
    table_set(state, table, "bindOnPickup", Val::Bool(item.bonding == 1));
    table
}
fn options(state: &mut LuaState) -> LuaResult<u32> {
    let params = stack_val(state, 1);
    let search = read_search(state, params);
    let rows = rows(state, &search)?;
    let result = crate::c_api::crafting_tables::rooted_table(state);
    let list = crate::c_api::crafting_tables::rooted_table(state);
    for (index, row) in rows.iter().enumerate() {
        let entry = option_table(state, row);
        push_entry(state, list, index, entry);
    }
    table_set(state, result, "options", list);
    state.push(result);
    Ok(1)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The recipe table of WoW Forever has no recipe with crafting orders.
    #[test]
    fn only_a_client_with_the_recipes_has_customer_orders() {
        let (recipes, categories) = if ACTIVE.uses_retail_model() {
            (RECIPES.len(), CATEGORIES.len())
        } else {
            (0, 0)
        };
        assert_eq!(client_recipes().count(), recipes);
        assert_eq!(client_categories().count(), categories);
    }
}
