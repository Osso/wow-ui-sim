#[cfg(trade_skill_ui_api)]
pub(crate) mod concentration;
#[cfg(feature = "client-mists")]
#[path = "professions_legacy_craft.rs"]
mod professions_legacy_craft;
mod professions_registration;
mod professions_tables;
mod professions_tracking;
#[path = "professions_recipe_needs.rs"]
mod recipe_needs;

use super::{ensure_namespace, set_table_array};
use crate::c_api::crafting_execution::{craft_recipe, recipe_is_craftable};
use crate::c_api::number_argument::truncated_integer;
use crate::lua_api::globals::profession_data::skill_lines::{
    ProfessionLine, all_line_ids, find_line, line_name, opened_child, ranked_child,
};
use crate::lua_api::globals::real::stdlib_arguments::coerce_number;
use crate::lua_api::globals::{profession_data, spellbook_data};
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, create_string, create_table, table_get, table_set,
};
use crate::lua_api::script_helpers::{fire_named_event_state, protected_lua_pcall_state};
use crate::lua_api::state_types::crafting::{CraftingState, RecipeSource};
use crate::lua_bridge::{FromStack, stack_val, table_set_rust_fn_static};
use crate::spell_description_resolver::resolve_spell_description;
#[cfg(feature = "client-mists")]
use professions_legacy_craft::register_legacy_craft_globals;
use professions_registration::{register_crafting_order_namespace, register_trade_skill_namespace};
pub(crate) use professions_tables::profession_table as profession_info_table;
pub(crate) use professions_tables::window_profession;
use professions_tables::{
    category_table, child_profession_tables, id_table, item_icon, item_link_value,
    profession_for_inventory_slot, profession_slots, profession_table, reagent_index_from_stack,
    reagent_info_table, recipe_info_table, recipe_schematic_table, selected_profession,
    set_number_field, skill_line_id_table, skill_rank,
};
use professions_tracking::{
    c_trade_skill_ui_get_recipes_tracked, c_trade_skill_ui_is_recipe_learned,
    c_trade_skill_ui_is_recipe_tracked, c_trade_skill_ui_set_recipe_tracked,
};
pub(crate) use recipe_needs::register_admin;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};

pub(super) const TRADE_SKILL_NAMESPACE: &str = "C_TradeSkillUI";
pub(super) const CRAFTING_ORDERS_NAMESPACE: &str = "C_CraftingOrders";
pub(super) const BLACKSMITHING_PROFESSION: i32 = 1;
pub(super) const MINING_PROFESSION: i32 = 6;
pub(super) const COOKING_PROFESSION: i32 = 9;
pub(super) const FISHING_PROFESSION: i32 = 10;
pub(super) const PROF0_INVENTORY_SLOTS: &[i32] = &[20, 21, 22];
pub(super) const PROF1_INVENTORY_SLOTS: &[i32] = &[23, 24, 25];
pub(super) const COOKING_INVENTORY_SLOTS: &[i32] = &[26, 27];
pub(super) const FISHING_INVENTORY_SLOTS: &[i32] = &[28];
const PROFESSION_INVENTORY_SLOTS: &[i32] = &[20, 21, 22, 23, 24, 25, 26, 27, 28];

pub(super) fn register_profession_surface(state: &mut LuaState) -> LuaResult<()> {
    register_trade_skill_namespace(state)?;
    crate::c_api::c_trade_skill_filter::register(state)?;
    register_crafting_order_namespace(state)?;
    table_set_rust_fn_static(
        state,
        state.global,
        "GetProfessions",
        get_professions_global,
    )?;
    table_set_rust_fn_static(
        state,
        state.global,
        "GetProfessionInfo",
        get_profession_info_global,
    )?;
    table_set_rust_fn_static(state, state.global, "AbandonSkill", abandon_skill)?;
    register_window_globals(state)?;
    register_profile_trainer_globals(state)?;
    Ok(())
}

/// Globals of the TradeSkillFrame and CraftFrame that these clients still use.
fn register_window_globals(state: &mut LuaState) -> LuaResult<()> {
    #[cfg(feature = "client-mists")]
    register_legacy_craft_globals(state)?;
    #[cfg(any(
        feature = "client-wrath",
        feature = "client-mists",
        feature = "client-era",
        feature = "client-anniversary"
    ))]
    {
        crate::lua_api::globals::real::classic_trade_skill::register(state)?;
        crate::lua_api::globals::real::classic_trainer::register(state)?;
    }
    #[cfg(any(feature = "client-era", feature = "client-anniversary"))]
    crate::lua_api::globals::real::classic_craft::register(state)?;
    let _ = state;
    Ok(())
}

fn register_profile_trainer_globals(state: &mut LuaState) -> LuaResult<()> {
    if crate::client_profile::ACTIVE.shares_retail_12_api() {
        crate::lua_api::globals::real::trainer_services::register_legacy_globals(state)?;
    }
    #[cfg(ptr_forever_api)]
    {
        let namespace = ensure_namespace(state, "C_Trainer")?;
        crate::c_api::trainer_service::register_trainer_namespace(state, namespace)?;
    }
    Ok(())
}

fn abandon_skill(state: &mut LuaState) -> LuaResult<u32> {
    let argument = i32::from_stack(state, 1)?;
    if let Some(skill_line_id) = abandoned_line(state, argument)? {
        abandon_profession_impl(state, skill_line_id);
        publish_profession_change(state);
    }
    Ok(0)
}

/// The skill window passes a row of its list (`wrath/FrameXML/StaticPopup.lua:2179`,
/// `Classic/GameDialogDefs.lua:1335`).
#[cfg(any(feature = "client-wrath", vanilla_client_api))]
fn abandoned_line(state: &LuaState, row: i32) -> LuaResult<Option<i32>> {
    use crate::lua_api::globals::real::legacy_skills::profession_at;
    Ok(profession_at(&*borrow_state(state)?, row))
}

/// The professions page passes the skill line.
#[cfg(not(any(feature = "client-wrath", vanilla_client_api)))]
fn abandoned_line(_state: &LuaState, skill_line_id: i32) -> LuaResult<Option<i32>> {
    Ok(Some(skill_line_id))
}

/// The skill list changed, and with it the spells of the profession in the spell book (INFERRED).
pub(crate) fn publish_profession_change(state: &mut LuaState) {
    fire_named_event_state(state, "SKILL_LINES_CHANGED", &[]);
    fire_named_event_state(state, "SPELLS_CHANGED", &[]);
}

pub(crate) fn abandon_profession_impl(state: &mut LuaState, skill_line_id: i32) {
    let mut sim = match borrow_state_mut(state) {
        Ok(s) => s,
        Err(_) => return,
    };
    sim.crafting.unlearned_profession_ids.insert(skill_line_id);
    sim.usability_watch.mark_dirty();
    if sim.crafting.active_base_profession_id == Some(skill_line_id) {
        sim.crafting.active_base_profession_id = None;
        sim.crafting.data_source_change = None;
    }
    sim.crafting.saved_child_lines.remove(&skill_line_id);
    let selected = sim.crafting.selected_profession_id.and_then(find_line);
    if selected.is_some_and(|line| line.base.skill_line_id == skill_line_id) {
        sim.crafting.selected_profession_id = None;
    }
}

pub(crate) fn relearn_profession_impl(state: &mut LuaState, skill_line_id: i32) {
    let mut sim = match borrow_state_mut(state) {
        Ok(s) => s,
        Err(_) => return,
    };
    sim.crafting.unlearned_profession_ids.remove(&skill_line_id);
    sim.usability_watch.mark_dirty();
}

fn c_crafting_orders_get_order_claim_info(state: &mut LuaState) -> LuaResult<u32> {
    let table = create_table(state);
    set_number_field(state, table, "claimsRemaining", 0.0);
    set_number_field(state, table, "secondsToRecharge", 0.0);
    state.push(table);
    Ok(1)
}

pub(crate) fn open_trade_skill_for_skill_line(
    state: &mut LuaState,
    skill_line_id: i32,
) -> LuaResult<bool> {
    borrow_state_mut(state)?.crafting.recipe_source = RecipeSource::Player;
    open_window(state, skill_line_id)
}

/// `ViewGuildRecipes(skillLineID)`. VERIFIED on Retail and Forever (answer 543): without recipes of
/// the guild for the line nothing happens, and it never gives a value. INFERRED: the same on Mists,
/// Era and Anniversary, whose captures have the name.
pub(crate) fn view_guild_recipes(state: &mut LuaState) -> LuaResult<u32> {
    let value = stack_val(state, 1);
    let number = coerce_number(state, value)
        .ok_or_else(|| rilua::runtime_error("Usage: ViewGuildRecipes(skillLineID)"))?;
    let skill_line_id = truncated_integer(number)?;
    {
        let crafting = &mut borrow_state_mut(state)?.crafting;
        if !crafting.guild_recipe_lines.contains(&skill_line_id) {
            return Ok(0);
        }
        crafting.recipe_source = RecipeSource::Guild;
    }
    open_window(state, skill_line_id)?;
    Ok(0)
}

/// `A_Admin.OpenTradeSkillFrom(skillLineID, source, ownerName)`.
fn open_trade_skill_from(state: &mut LuaState) -> LuaResult<u32> {
    let skill_line_id = i32::from_stack(state, 1)?;
    let owner = Option::<String>::from_stack(state, 3)?;
    let source = match String::from_stack(state, 2)?.as_str() {
        "player" => RecipeSource::Player,
        "guild" => RecipeSource::Guild,
        "guildMember" => RecipeSource::GuildMember,
        "linked" => RecipeSource::Linked(owner),
        "runeforging" => RecipeSource::Runeforging,
        other => {
            return Err(rilua::runtime_error(format!(
                "unknown recipe source: {other}"
            )));
        }
    };
    borrow_state_mut(state)?.crafting.recipe_source = source;
    let opened = open_window(state, skill_line_id)?;
    state.push(Val::Bool(opened));
    Ok(1)
}

fn open_window(state: &mut LuaState, skill_line_id: i32) -> LuaResult<bool> {
    if let Some(opened) = open_classic_window(state, skill_line_id)? {
        return Ok(opened);
    }
    let Some(profession) = profession_data::get_profession(skill_line_id) else {
        return Ok(false);
    };
    if crate::client_profile::ACTIVE.uses_retail_model() {
        // VERIFIED (simulator): OpenTradeSkill and profession-spell redirection share this helper.
        // INFERRED: mapping this helper to the native initialization clear is a model assumption.
        borrow_state_mut(state)?.recipe_rank_tooltip_cache.clear();
    }

    start_session(&mut borrow_state_mut(state)?.crafting, profession);
    ensure_professions_frame_loaded(state);
    fire_named_event_state(state, "TRADE_SKILL_LIST_UPDATE", &[]);
    show_professions_frame(state);
    // INFERRED: the selected Camelot ProfessionsFrame.lua:212–218 uses this
    // event to switch from the profession book to the active crafting page.
    fire_named_event_state(state, "TRADE_SKILL_SHOW", &[]);
    fire_named_event_state(state, "TRADE_SKILL_NAME_UPDATE", &[]);
    Ok(true)
}

/// VERIFIED on Retail and Forever (clean-room answer 159, A.2): to open the active profession again
/// does not change the selected line, or the missing one.
fn start_session(crafting: &mut CraftingState, base: &'static profession_data::ProfessionInfo) {
    // This open publishes its own list update.
    let pending = crafting.data_source_change.take().is_some();
    let keeps_line = match crafting.selected_profession_id {
        // A pending change still has to choose the line.
        Some(0) => !pending,
        id => id
            .and_then(find_line)
            .is_some_and(|line| line.base.skill_line_id == base.skill_line_id),
    };
    if keeps_line && crafting.active_base_profession_id == Some(base.skill_line_id) {
        return;
    }
    // INFERRED: this open applies its data source change in the call.
    crafting.source_counter += 1;
    crafting.selected_profession_id = Some(opened_line(crafting, base));
    crafting.active_base_profession_id = Some(base.skill_line_id);
}

/// The line that an open of `base` selects, 0 for none.
///
/// VERIFIED on Retail and Forever, INFERRED on PTR, for a recipe of another profession (clean-room
/// answer 232): without a candidate the child is 0, not the profession. INFERRED: the same for
/// `OpenTradeSkill`. The Classic clients have no child lines and keep the profession.
pub(crate) fn opened_line(
    crafting: &CraftingState,
    base: &'static profession_data::ProfessionInfo,
) -> i32 {
    let without_candidate = if crate::client_profile::ACTIVE.shares_retail_12_api() {
        0
    } else {
        base.skill_line_id
    };
    opened_child(crafting, base).map_or(without_candidate, |line| line.id)
}

/// Mists opens the TradeSkillFrame also for a profession without recipes here.
#[cfg(any(
    feature = "client-wrath",
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary"
))]
fn has_classic_window(skill_line_id: i32) -> bool {
    use crate::c_api::classic_professions::catalog;
    catalog::profession_name(skill_line_id as u32).is_some()
        || (cfg!(feature = "client-mists")
            && profession_data::get_profession(skill_line_id).is_some())
}

/// The Classic clients open their own windows for the modeled professions.
/// Returns `None` for other skill lines.
fn open_classic_window(state: &mut LuaState, skill_line_id: i32) -> LuaResult<Option<bool>> {
    #[cfg(any(
        feature = "client-wrath",
        feature = "client-mists",
        feature = "client-era",
        feature = "client-anniversary"
    ))]
    {
        use crate::lua_api::globals::real::classic_profession_values::open_window;
        if has_classic_window(skill_line_id) {
            {
                let mut sim = borrow_state_mut(state)?;
                sim.crafting.selected_profession_id = Some(skill_line_id);
                sim.crafting.active_base_profession_id = Some(skill_line_id);
            }
            open_window(state, skill_line_id as u32)?;
            return Ok(Some(true));
        }
    }
    let _ = (state, skill_line_id);
    Ok(None)
}

pub(crate) fn ensure_professions_frame_loaded(state: &mut LuaState) {
    if !matches!(
        LuaApiMut::get_global_val(state, "ProfessionsFrame"),
        Val::Nil
    ) {
        return;
    }
    call_global_function(state, "ProfessionsFrame_LoadUI", &[]);
}

pub(crate) fn show_professions_frame(state: &mut LuaState) {
    let frame = LuaApiMut::get_global_val(state, "ProfessionsFrame");
    if matches!(frame, Val::Nil) {
        return;
    }

    let show_ui_panel = LuaApiMut::get_global_val(state, "ShowUIPanel");
    if matches!(show_ui_panel, Val::Function(_)) {
        let _ = protected_lua_pcall_state(state, show_ui_panel, &[frame]);
        return;
    }

    let show_method = table_get(state, frame, "Show");
    if matches!(show_method, Val::Function(_)) {
        let _ = protected_lua_pcall_state(state, show_method, &[frame]);
    }
}

fn call_global_function(state: &mut LuaState, name: &str, args: &[Val]) {
    let function = LuaApiMut::get_global_val(state, name);
    if !matches!(function, Val::Function(_)) {
        return;
    }
    let _ = protected_lua_pcall_state(state, function, args);
}

fn c_trade_skill_ui_get_all_profession_trade_skill_lines(state: &mut LuaState) -> LuaResult<u32> {
    let lines = all_line_ids();
    let table = if lines.is_empty() {
        skill_line_id_table(state)
    } else {
        id_table(state, &lines)
    };
    state.push(table);
    Ok(1)
}

fn c_trade_skill_ui_get_all_recipe_ids(state: &mut LuaState) -> LuaResult<u32> {
    let recipe_ids: Vec<i32> = profession_data::listed_recipes(&borrow_state(state)?.crafting)
        .map(|recipe| recipe.recipe_id)
        .collect();
    let table = id_table(state, &recipe_ids);
    state.push(table);
    Ok(1)
}

fn c_trade_skill_ui_get_base_profession_info(state: &mut LuaState) -> LuaResult<u32> {
    // INFERRED: Forever TradeSkillUIDocumentation.lua:130 declares a nonnil
    // record; OpenProfessionUIToSkillLine must distinguish an unopened session.
    let base = borrow_state(state)?.crafting.active_base_profession_id;
    let table = profession_table(state, base.and_then(find_line));
    state.push(table);
    Ok(1)
}

fn c_trade_skill_ui_get_category_info(state: &mut LuaState) -> LuaResult<u32> {
    let category_id = i32::from_stack(state, 1)?;
    let supplied = Val::from_stack(state, 2).unwrap_or(Val::Nil);
    let table = category_table(state, profession_data::get_category(category_id), supplied);
    state.push(table);
    Ok(1)
}

fn c_trade_skill_ui_get_child_profession_info(state: &mut LuaState) -> LuaResult<u32> {
    let profession = selected_profession(state);
    let table = profession_table(state, profession);
    state.push(table);
    Ok(1)
}

fn c_trade_skill_ui_get_child_profession_infos(state: &mut LuaState) -> LuaResult<u32> {
    let table = child_profession_tables(state);
    state.push(table);
    Ok(1)
}

fn c_trade_skill_ui_get_crafting_order_count(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Num(0.0));
    Ok(1)
}

/// `C_TradeSkillUI.GetDependentReagents(reagent) -> CraftingReagent[]`.
///
/// Always returns an array (possibly empty). Returning nil here would crash
/// callers that wrap the result in `ipairs`, e.g.
/// `ProfessionsRecipeTransactionMixin:AreDependentReagentsAllocated`.
fn c_trade_skill_ui_get_dependent_reagents(state: &mut LuaState) -> LuaResult<u32> {
    let reagent = Val::from_stack(state, 1).unwrap_or(Val::Nil);
    let item_id = reagent_item_id(state, reagent);
    let dependents = dependent_reagents_for_item(item_id);
    let table = dependent_reagent_table(state, dependents);
    state.push(table);
    Ok(1)
}

fn reagent_item_id(state: &mut LuaState, reagent: Val) -> Option<u32> {
    match reagent {
        Val::Table(_) => match table_get(state, reagent, "itemID") {
            Val::Num(n) if n > 0.0 => Some(n as u32),
            _ => None,
        },
        _ => None,
    }
}

fn dependent_reagents_for_item(item_id: Option<u32>) -> &'static [profession_data::ReagentSlot] {
    item_id
        .map(profession_data::find_reagent_dependents)
        .unwrap_or(&[])
}

fn dependent_reagent_table(
    state: &mut LuaState,
    dependents: &[profession_data::ReagentSlot],
) -> Val {
    let table = create_table(state);
    for (index, dep) in dependents.iter().enumerate() {
        let entry = create_table(state);
        table_set(state, entry, "itemID", Val::Num(dep.item_id as f64));
        table_set(
            state,
            entry,
            "quantityRequired",
            Val::Num(dep.quantity as f64),
        );
        set_table_array(state, table, (index + 1) as i64, entry);
    }
    table
}

fn c_trade_skill_ui_get_categories(state: &mut LuaState) -> LuaResult<u32> {
    let category_ids = match window_profession(state) {
        Some(line) => {
            profession_data::get_primary_category_ids(&borrow_state(state)?.crafting, line.base)
        }
        None => Vec::new(),
    };
    for category_id in &category_ids {
        state.push(Val::Num(*category_id as f64));
    }
    Ok(category_ids.len() as u32)
}

fn c_trade_skill_ui_get_profession_info_by_recipe_id(state: &mut LuaState) -> LuaResult<u32> {
    let recipe_id = i32::from_stack(state, 1)?;
    let profession = profession_data::get_line_for_recipe(recipe_id);
    let table = profession_table(state, profession);
    state.push(table);
    Ok(1)
}

fn c_trade_skill_ui_get_profession_by_inventory_slot(state: &mut LuaState) -> LuaResult<u32> {
    let slot = i32::from_stack(state, 1)?;
    match profession_for_inventory_slot(slot) {
        Some(profession) => state.push(Val::Num(profession as f64)),
        None => state.push(Val::Nil),
    }
    Ok(1)
}

fn c_trade_skill_ui_get_profession_inventory_slots(state: &mut LuaState) -> LuaResult<u32> {
    let table = create_table(state);
    for (index, slot) in PROFESSION_INVENTORY_SLOTS.iter().enumerate() {
        set_table_array(state, table, (index + 1) as i64, Val::Num(*slot as f64));
    }
    state.push(table);
    Ok(1)
}

fn c_trade_skill_ui_get_profession_skill_line_id(state: &mut LuaState) -> LuaResult<u32> {
    let profession_id = i32::from_stack(state, 1)?;
    state.push(Val::Num(f64::from(profession_skill_line_id(profession_id))));
    Ok(1)
}

fn profession_skill_line_id(profession_id: i32) -> i32 {
    profession_data::PROFESSIONS
        .iter()
        .find(|profession| profession.profession == profession_id)
        .map(|profession| profession.skill_line_id)
        .unwrap_or(profession_id)
}

fn c_trade_skill_ui_get_trade_skill_display_name(state: &mut LuaState) -> LuaResult<u32> {
    let skill_line_id = i32::from_stack(state, 1)?;
    let display_name = line_name(skill_line_id).unwrap_or("");
    let name = create_string(state, display_name);
    state.push(name);
    Ok(1)
}

fn c_trade_skill_ui_get_profession_slots(state: &mut LuaState) -> LuaResult<u32> {
    let profession = i32::from_stack(state, 1)?;
    let slots = profession_slots(profession);
    let table = create_table(state);
    for (index, slot) in slots.iter().enumerate() {
        set_table_array(state, table, (index + 1) as i64, Val::Num(*slot as f64));
    }
    state.push(table);
    Ok(1)
}

fn c_trade_skill_ui_get_professions(state: &mut LuaState) -> LuaResult<u32> {
    let table = skill_line_id_table(state);
    state.push(table);
    Ok(1)
}

fn is_profession_unlearned(state: &LuaState, skill_line_id: i32) -> bool {
    borrow_state(state)
        .map(|s| s.crafting.unlearned_profession_ids.contains(&skill_line_id))
        .unwrap_or(false)
}

/// `PROFESSIONS` indices of the two learned primaries; survivors fill from slot 1.
fn primary_profession_indices(state: &LuaState) -> [Option<usize>; 2] {
    let mut primaries = profession_data::PROFESSIONS
        .iter()
        .enumerate()
        .filter(|(_, profession)| !is_profession_unlearned(state, profession.skill_line_id))
        .map(|(index, _)| index);
    [primaries.next(), primaries.next()]
}

/// Skill lines of the first and second primary professions.
pub(crate) fn primary_profession_skill_lines(state: &LuaState) -> [Option<i32>; 2] {
    primary_profession_indices(state)
        .map(|index| index.map(|index| profession_data::PROFESSIONS[index].skill_line_id))
}

fn get_professions_global(state: &mut LuaState) -> LuaResult<u32> {
    let to_slot =
        |index: Option<usize>| index.map_or(Val::Nil, |index| Val::Num((index + 1) as f64));
    let [first, second] = primary_profession_indices(state);
    state.push(to_slot(first));
    state.push(to_slot(second));
    state.push(Val::Nil);
    state.push(Val::Nil);
    state.push(Val::Nil);
    Ok(5)
}

fn get_profession_info_global(state: &mut LuaState) -> LuaResult<u32> {
    let index = i32::from_stack(state, 1)?;
    let Some(profession) = visible_global_profession(state, index) else {
        state.push(Val::Nil);
        return Ok(1);
    };
    push_global_profession_info(state, profession)?;
    Ok(11)
}

fn visible_global_profession(
    state: &mut LuaState,
    index: i32,
) -> Option<&'static profession_data::ProfessionInfo> {
    let profession = global_profession(index)?;
    (!is_profession_unlearned(state, profession.skill_line_id)).then_some(profession)
}

/// VERIFIED on Retail and Forever (clean-room answer 159, A.1): the ranks and the last name are of the
/// selected line, the seventh value is the profession. The last name is INFERRED on the Classic
/// clients, which have no lines for expansions.
fn push_global_profession_info(
    state: &mut LuaState,
    profession: &'static profession_data::ProfessionInfo,
) -> LuaResult<()> {
    let name = create_string(state, profession.name);
    let icon = create_string(state, profession_icon_path(profession.profession_id));
    let child = ranked_child(&borrow_state(state)?.crafting, profession);
    let skill_line_name = create_string(state, child.map_or(profession.name, |line| line.name));
    let rank = skill_rank(state, profession.skill_line_id);
    let catalogue = spellbook_data::catalogue_for_lua(state);
    let (spell_offset, num_spells) = profession_spellbook_position(catalogue, profession.name);

    state.push(name);
    state.push(icon);
    state.push(Val::Num(f64::from(rank.current)));
    state.push(Val::Num(f64::from(rank.maximum)));
    state.push(Val::Num(num_spells as f64));
    state.push(Val::Num(spell_offset));
    state.push(Val::Num(profession.skill_line_id as f64));
    state.push(Val::Num(profession.skill_modifier as f64));
    state.push(Val::Num(0.0));
    state.push(Val::Num(0.0));
    state.push(skill_line_name);
    Ok(())
}

fn c_trade_skill_ui_get_num_recipes(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Num(profession_data::RECIPES.len() as f64));
    Ok(1)
}

fn c_trade_skill_ui_get_num_trade_skills(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Num(profession_data::RECIPES.len() as f64));
    Ok(1)
}

fn global_profession(index: i32) -> Option<&'static profession_data::ProfessionInfo> {
    usize::try_from(index.saturating_sub(1))
        .ok()
        .and_then(profession_data::get_profession_by_index)
}

fn profession_spellbook_position(
    lines: &[spellbook_data::SkillLineData],
    name: &str,
) -> (f64, usize) {
    let Some((index, line)) = lines.iter().enumerate().find(|(_, line)| line.name == name) else {
        return (0.0, 0);
    };
    let offset = spellbook_data::line_offset(lines, index as i32 + 1);
    let opens_window =
        |spell: u32| spellbook_data::profession_skill_line_for_spell(spell).is_some();
    let items = line
        .spells
        .iter()
        .take_while(|entry| opens_window(entry.spell_id))
        .count();
    (f64::from(offset), items)
}

fn profession_icon_path(profession_id: i32) -> &'static str {
    match profession_id {
        164 => "Interface\\Icons\\Trade_BlackSmithing",
        186 => "Interface\\Icons\\Trade_Mining",
        _ => "Interface\\Icons\\INV_Scroll_04",
    }
}

fn c_trade_skill_ui_get_recipe_info(state: &mut LuaState) -> LuaResult<u32> {
    let recipe_id = i32::from_stack(state, 1)?;
    let recipe = profession_data::get_recipe(recipe_id);
    let table = recipe_info_table(state, recipe);
    state.push(table);
    Ok(1)
}

/// VERIFIED (clean-room 508-A): the ability ID is looked up in the client data. INFERRED: an unknown
/// ID gives nil, and no open profession window is needed.
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn recipe_info_for_ability(state: &mut LuaState) -> LuaResult<u32> {
    let ability = i32::from_stack(state, 1)?;
    let recipe = {
        let sim = borrow_state(state)?;
        let recipe_id = sim.crafting.reagents.order_recipes.get(&ability).copied();
        recipe_id.and_then(profession_data::get_recipe)
    };
    let info = match recipe {
        Some(recipe) => recipe_info_table(state, Some(recipe)),
        None => Val::Nil,
    };
    state.push(info);
    Ok(1)
}

fn c_trade_skill_ui_get_recipe_description(state: &mut LuaState) -> LuaResult<u32> {
    let recipe_id = i32::from_stack(state, 1)?;
    let description = match u32::try_from(recipe_id) {
        Ok(spell_id) => resolve_spell_description(&*borrow_state(state)?, spell_id),
        Err(_) => String::new(),
    };
    let description = create_string(state, &description);
    state.push(description);
    Ok(1)
}

fn c_trade_skill_ui_get_recipe_item_link(state: &mut LuaState) -> LuaResult<u32> {
    let recipe_id = i32::from_stack(state, 1)?;
    let link = profession_data::get_recipe(recipe_id)
        .and_then(|recipe| item_link_value(state, recipe.output_item_id));
    state.push(link.unwrap_or(Val::Nil));
    Ok(1)
}

fn c_trade_skill_ui_get_recipe_output_item_data(state: &mut LuaState) -> LuaResult<u32> {
    let recipe_id = i32::from_stack(state, 1)?;
    let recipe = profession_data::get_recipe(recipe_id);
    let table = create_table(state);
    if let Some(recipe) = recipe {
        let link = item_link_value(state, recipe.output_item_id).unwrap_or(Val::Nil);
        table_set(state, table, "hyperlink", link);
        let icon = item_icon(state, recipe.output_item_id);
        set_number_field(state, table, "icon", icon);
        if recipe.output_item_id == 0 {
            table_set(state, table, "itemID", Val::Nil);
        } else {
            set_number_field(state, table, "itemID", recipe.output_item_id as f64);
        }
    }
    state.push(table);
    Ok(1)
}

fn c_trade_skill_ui_get_recipe_num_reagents(state: &mut LuaState) -> LuaResult<u32> {
    let recipe_id = i32::from_stack(state, 1)?;
    let count = profession_data::get_recipe(recipe_id)
        .map(|recipe| recipe.reagents.len())
        .unwrap_or(0);
    state.push(Val::Num(count as f64));
    Ok(1)
}

fn c_trade_skill_ui_get_recipe_reagent_info(state: &mut LuaState) -> LuaResult<u32> {
    let recipe_id = i32::from_stack(state, 1)?;
    let reagent_index = reagent_index_from_stack(state)?;
    let reagent = profession_data::get_recipe(recipe_id)
        .and_then(|recipe| recipe.reagents.get(reagent_index));
    let table = reagent_info_table(state, reagent);
    state.push(table);
    Ok(1)
}

fn c_trade_skill_ui_get_recipe_reagent_item_link(state: &mut LuaState) -> LuaResult<u32> {
    let recipe_id = i32::from_stack(state, 1)?;
    let reagent_index = reagent_index_from_stack(state)?;
    let link = profession_data::get_recipe(recipe_id)
        .and_then(|recipe| recipe.reagents.get(reagent_index))
        .and_then(|reagent| item_link_value(state, reagent.item_id));
    state.push(link.unwrap_or(Val::Nil));
    Ok(1)
}

fn c_trade_skill_ui_get_recipe_schematic(state: &mut LuaState) -> LuaResult<u32> {
    let recipe_id = i32::from_stack(state, 1)?;
    let recipe = profession_data::get_recipe(recipe_id);
    let table = recipe_schematic_table(state, recipe);
    state.push(table);
    Ok(1)
}

fn c_trade_skill_ui_is_recipe_craftable(state: &mut LuaState) -> LuaResult<u32> {
    let recipe_id = i32::from_stack(state, 1)?;
    let count = Option::<i32>::from_stack(state, 2)?.unwrap_or(1).max(1);
    let craftable = recipe_is_craftable(state, recipe_id, count);
    state.push(Val::Bool(craftable));
    Ok(1)
}

fn c_trade_skill_ui_is_recipe_in_skill_line(state: &mut LuaState) -> LuaResult<u32> {
    let recipe_id = i32::from_stack(state, 1)?;
    let skill_line_id = i32::from_stack(state, 2)?;
    let in_skill_line = profession_data::get_recipe(recipe_id)
        .zip(find_line(skill_line_id))
        .is_some_and(|(recipe, line)| recipe.is_in_line(line));
    state.push(Val::Bool(in_skill_line));
    Ok(1)
}

fn c_trade_skill_ui_craft_recipe(state: &mut LuaState) -> LuaResult<u32> {
    let recipe_id = i32::from_stack(state, 1)?;
    let count = Option::<i32>::from_stack(state, 2)?.unwrap_or(1).max(1);
    let success = craft_recipe(state, recipe_id, count)?;
    state.push(Val::Bool(success));
    Ok(1)
}

/// The line of the window, or the first profession of the catalogue.
fn selected_or_first_line(state: &mut LuaState) -> ProfessionLine {
    window_profession(state)
        .unwrap_or_else(|| ProfessionLine::of_base(&profession_data::PROFESSIONS[0]))
}

/// INFERRED: the link names the profession and has the rank of the selected line.
fn c_trade_skill_ui_get_trade_skill_list_link(state: &mut LuaState) -> LuaResult<u32> {
    let line = selected_or_first_line(state);
    let rank = skill_rank(state, line.id);
    let link = format!(
        "|cff71d5ff|Htrade:{}:{}:{}|h[{}]|h|r",
        line.base.profession_id, rank.current, rank.maximum, line.base.name
    );
    let link = create_string(state, &link);
    state.push(link);
    Ok(1)
}

fn c_trade_skill_ui_get_trade_skill_texture(state: &mut LuaState) -> LuaResult<u32> {
    let icon = Option::<i32>::from_stack(state, 1)?
        .and_then(find_line)
        .map_or(profession_data::PROFESSIONS[0].icon, |line| line.base.icon);
    state.push(Val::Num(f64::from(icon)));
    Ok(1)
}

fn c_trade_skill_ui_is_data_source_changing(state: &mut LuaState) -> LuaResult<u32> {
    let changing = borrow_state(state)?.crafting.data_source_change.is_some();
    state.push(Val::Bool(changing));
    Ok(1)
}

fn c_trade_skill_ui_is_npc_crafting(state: &mut LuaState) -> LuaResult<u32> {
    let is_open = borrow_state(state)?.crafting.garrison_trade_skill_npc_open;
    state.push(Val::Bool(is_open));
    Ok(1)
}

fn push_source_is(state: &mut LuaState, source: &RecipeSource) -> LuaResult<u32> {
    let is_open = borrow_state(state)?.crafting.recipe_source == *source;
    state.push(Val::Bool(is_open));
    Ok(1)
}

fn c_trade_skill_ui_is_runeforging(state: &mut LuaState) -> LuaResult<u32> {
    push_source_is(state, &RecipeSource::Runeforging)
}

fn c_trade_skill_ui_is_trade_skill_guild(state: &mut LuaState) -> LuaResult<u32> {
    push_source_is(state, &RecipeSource::Guild)
}

fn c_trade_skill_ui_is_trade_skill_guild_member(state: &mut LuaState) -> LuaResult<u32> {
    push_source_is(state, &RecipeSource::GuildMember)
}

/// Whether the window shows the recipes of a profession link, and the name of their owner.
pub(crate) fn is_trade_skill_linked(state: &mut LuaState) -> LuaResult<u32> {
    let source = borrow_state(state)?.crafting.recipe_source.clone();
    let (is_linked, owner) = match source {
        RecipeSource::Linked(owner) => (true, owner),
        _ => (false, None),
    };
    let owner = owner.map_or(Val::Nil, |name| create_string(state, &name));
    state.push(Val::Bool(is_linked));
    state.push(owner);
    Ok(2)
}

fn c_trade_skill_ui_is_trade_skill_ready(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Bool(true));
    Ok(1)
}

fn c_trade_skill_ui_open_trade_skill(state: &mut LuaState) -> LuaResult<u32> {
    let skill_line_id = i32::from_stack(state, 1)?;
    let opened = open_trade_skill_for_skill_line(state, skill_line_id)?;
    state.push(Val::Bool(opened));
    Ok(1)
}

fn c_trade_skill_ui_close_trade_skill(state: &mut LuaState) -> LuaResult<u32> {
    let was_open = {
        let crafting = &mut borrow_state_mut(state)?.crafting;
        crafting.data_source_change = None;
        crafting.recipe_source = RecipeSource::Player;
        crafting.active_base_profession_id.take().is_some()
    };
    if was_open {
        fire_named_event_state(state, "TRADE_SKILL_CLOSE", &[]);
    }
    Ok(0)
}

/// VERIFIED on Retail (clean-room answer 231, Q3): the call selects and saves a line of the current
/// profession, also during the change to that profession, and sends no event. Any other id changes
/// nothing and is no error.
fn c_trade_skill_ui_set_profession_child_skill_line_id(state: &mut LuaState) -> LuaResult<u32> {
    let skill_line_id = i32::from_stack(state, 1)?;
    let Some(line) = find_line(skill_line_id) else {
        return Ok(0);
    };
    let mut sim = borrow_state_mut(state)?;
    let crafting = &mut sim.crafting;
    let current = crafting.active_base_profession_id;
    if let Some(base) = line.parent()
        && current == Some(base.skill_line_id)
    {
        crafting.selected_profession_id = Some(skill_line_id);
        crafting
            .saved_child_lines
            .insert(base.skill_line_id, skill_line_id);
    }
    Ok(0)
}
