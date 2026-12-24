//! Trade skill globals of the Vanilla, TBC and Wrath `TradeSkillFrame`.

use super::classic_profession_values::{
    self as values, Global, int_arg, push_checked, push_number, push_optional, push_text,
};
use crate::c_api::classic_professions::catalog::{self, Recipe};
use crate::c_api::classic_professions::list::{self, List, Row};
use crate::c_api::classic_professions::{self, Window};
use crate::lua_api::globals::profession_data;
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_api::script_helpers::fire_named_event_state;
use crate::lua_bridge::table_set_rust_fn_static;
#[cfg(not(feature = "client-era"))]
use crate::{lua_api::methods::val_to_string, lua_bridge::stack_val};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

/// Called by every client with a TradeSkillFrame.
const QUERIES: &[Global] = &[
    ("GetNumTradeSkills", get_num_trade_skills),
    ("GetFirstTradeSkill", get_first_trade_skill),
    ("GetTradeSkillInfo", get_trade_skill_info),
    ("GetTradeSkillLine", get_trade_skill_line),
    ("GetTradeSkillSelectionIndex", get_selection_index),
    ("GetTradeSkillCooldown", get_cooldown),
    ("GetTradeSkillIcon", get_icon),
    ("GetTradeSkillNumMade", get_num_made),
    ("GetTradeSkillNumReagents", get_num_reagents),
    ("GetTradeSkillReagentInfo", get_reagent_info),
    ("GetTradeSkillItemLink", get_item_link),
    ("GetTradeSkillReagentItemLink", get_reagent_item_link),
    ("GetTradeSkillRecipeLink", get_recipe_link),
    ("GetTradeSkillTools", get_tools),
    ("GetTradeskillRepeatCount", get_repeat_count),
];

const ACTIONS: &[Global] = &[
    ("SelectTradeSkill", select_trade_skill),
    ("DoTradeSkill", do_trade_skill),
    ("CloseTradeSkill", close_trade_skill),
    ("CollapseTradeSkillSubClass", collapse_header),
    ("ExpandTradeSkillSubClass", expand_header),
];

/// TBC and Wrath add descriptions and the name and level filters.
#[cfg(not(feature = "client-era"))]
const LATER: &[Global] = &[
    ("GetTradeSkillDescription", get_description),
    ("SetTradeSkillItemNameFilter", set_name_filter),
    ("SetTradeSkillItemLevelFilter", set_level_filter),
];

#[cfg(feature = "client-era")]
const LATER: &[Global] = &[];

/// Wrath and Mists add the link of the whole list and the filter checkboxes.
#[cfg(any(feature = "client-wrath", feature = "client-mists"))]
const LINKS: &[Global] = &[
    ("GetTradeSkillListLink", get_list_link),
    ("IsTradeSkillLinked", is_linked),
    ("StopTradeSkillRepeat", stop_repeat),
    ("TradeSkillOnlyShowMakeable", only_show_makeable),
];

#[cfg(not(any(feature = "client-wrath", feature = "client-mists")))]
const LINKS: &[Global] = &[];

/// `Mists/Blizzard_TradeSkillUI.lua:135-142`: the filter menu.
#[cfg(feature = "client-mists")]
const FILTER_MENU: &[Global] = &[
    ("GetOnlyShowMakeable", get_only_show_makeable),
    ("GetOnlyShowSkillUps", get_only_show_skill_ups),
    ("TradeSkillOnlyShowSkillUps", only_show_skill_ups),
];

#[cfg(not(feature = "client-mists"))]
const FILTER_MENU: &[Global] = &[];

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    let groups = [
        QUERIES,
        ACTIONS,
        super::classic_trade_skill_filters::GLOBALS,
        LATER,
        LINKS,
        FILTER_MENU,
    ];
    for (name, function) in groups.into_iter().flatten() {
        table_set_rust_fn_static(state, state.global, name, *function)?;
    }
    Ok(())
}

/// Rows of the open profession; `None` before a window was opened.
fn current_list(state: &LuaState) -> LuaResult<Option<List>> {
    let sim = borrow_state(state)?;
    let professions = &sim.classic_professions;
    Ok(professions
        .trade_line
        .map(|line| list::with_headers(&sim, &professions.trade, line)))
}

fn recipe_at(state: &LuaState, index: i32) -> LuaResult<Option<&'static Recipe>> {
    Ok(current_list(state)?.and_then(|list| list.recipe(index)))
}

/// Item of a row, or of one of its reagents (`reagent` above zero).
pub(crate) fn tooltip_item(
    state: &LuaState,
    index: i32,
    reagent: Option<i32>,
) -> LuaResult<Option<u32>> {
    let recipe = recipe_at(state, index)?;
    Ok(match reagent {
        Some(reagent) if reagent > 0 => values::reagent(recipe, reagent).map(|(item, _)| item.id),
        _ => recipe.map(|recipe| recipe.item).filter(|&item| item != 0),
    })
}

fn recipe_argument(state: &LuaState) -> LuaResult<Option<&'static Recipe>> {
    recipe_at(state, int_arg(state, 1))
}

pub(super) fn update_window(
    state: &mut LuaState,
    change: impl FnOnce(&mut Window),
) -> LuaResult<()> {
    change(&mut borrow_state_mut(state)?.classic_professions.trade);
    fire_named_event_state(state, "TRADE_SKILL_UPDATE", &[]);
    Ok(())
}

fn get_num_trade_skills(state: &mut LuaState) -> LuaResult<u32> {
    let shown = current_list(state)?.map_or(0, |list| list.shown);
    push_number(state, shown as u32);
    Ok(1)
}

fn get_first_trade_skill(state: &mut LuaState) -> LuaResult<u32> {
    let first = current_list(state)?.map_or(0, |list| list.first_recipe());
    push_number(state, first as u32);
    Ok(1)
}

/// `name, type, numAvailable, isExpanded, altVerb`; Mists adds
/// `numSkillUps, indentLevel, showProgressBar`.
fn get_trade_skill_info(state: &mut LuaState) -> LuaResult<u32> {
    let index = int_arg(state, 1);
    match current_list(state)?
        .as_ref()
        .and_then(|list| list.row(index))
    {
        Some(Row::Header { name, expanded }) => push_header(state, name, *expanded),
        Some(Row::Recipe(recipe)) => push_recipe(state, recipe)?,
        None => {
            for value in [Val::Nil, Val::Nil, Val::Num(0.0), Val::Nil, Val::Nil] {
                state.push(value);
            }
        }
    }
    if cfg!(feature = "client-mists") {
        push_number(state, 1);
        push_number(state, 0);
        state.push(Val::Bool(false));
        return Ok(8);
    }
    Ok(5)
}

fn push_header(state: &mut LuaState, name: &str, expanded: bool) {
    push_text(state, name);
    push_text(state, "header");
    push_number(state, 0);
    push_checked(state, expanded);
    state.push(Val::Nil);
}

fn push_recipe(state: &mut LuaState, recipe: &Recipe) -> LuaResult<()> {
    let (difficulty, available) = {
        let sim = borrow_state(state)?;
        let rank = sim.classic_professions.rank(recipe.skill_line);
        (
            classic_professions::difficulty(recipe, rank),
            classic_professions::available(&sim, recipe),
        )
    };
    push_text(state, recipe.name);
    push_text(state, difficulty);
    push_number(state, available);
    state.push(Val::Nil);
    if recipe.item == 0 {
        push_text(state, "Enchant");
    } else {
        state.push(Val::Nil);
    }
    Ok(())
}

/// The catalogue names its professions; other lines take the profession name.
fn line_name(line: u32) -> Option<&'static str> {
    catalog::profession_name(line)
        .or_else(|| profession_data::get_profession(line as i32).map(|profession| profession.name))
}

/// `name, rank, maxRank` of the open profession; `"UNKNOWN", 0, 0` without one.
fn get_trade_skill_line(state: &mut LuaState) -> LuaResult<u32> {
    let (line, rank, max) = {
        let sim = borrow_state(state)?;
        let professions = &sim.classic_professions;
        match professions.trade_line {
            Some(line) => (
                line_name(line),
                professions.rank(line),
                professions.max_rank(),
            ),
            None => (None, 0, 0),
        }
    };
    push_text(state, line.unwrap_or("UNKNOWN"));
    push_number(state, rank);
    push_number(state, max);
    Ok(3)
}

fn get_selection_index(state: &mut LuaState) -> LuaResult<u32> {
    let selected = borrow_state(state)?.classic_professions.trade.selected;
    let index = current_list(state)?.map_or(0, |list| list.index_of(selected));
    push_number(state, index as u32);
    Ok(1)
}

fn select_trade_skill(state: &mut LuaState) -> LuaResult<u32> {
    let selected = recipe_argument(state)?.map(|recipe| recipe.spell);
    borrow_state_mut(state)?.classic_professions.trade.selected = selected;
    Ok(0)
}

/// No modeled recipe has a cooldown.
fn get_cooldown(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Nil);
    Ok(1)
}

fn get_icon(state: &mut LuaState) -> LuaResult<u32> {
    match recipe_argument(state)? {
        Some(recipe) => push_number(state, values::recipe_icon(recipe)),
        None => state.push(Val::Nil),
    }
    Ok(1)
}

fn get_num_made(state: &mut LuaState) -> LuaResult<u32> {
    let (min, max) = recipe_argument(state)?.map_or((1, 1), |recipe| {
        (recipe.min_made.max(1), recipe.max_made.max(1))
    });
    push_number(state, min);
    push_number(state, max);
    Ok(2)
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

fn get_recipe_link(state: &mut LuaState) -> LuaResult<u32> {
    let link = recipe_argument(state)?.map(values::recipe_link);
    push_optional(state, link)
}

fn get_tools(state: &mut LuaState) -> LuaResult<u32> {
    let recipe = recipe_argument(state)?;
    values::push_tools(state, recipe)
}

/// Crafting completes at once, so no repeat count stays.
fn get_repeat_count(state: &mut LuaState) -> LuaResult<u32> {
    push_number(state, 1);
    Ok(1)
}

fn do_trade_skill(state: &mut LuaState) -> LuaResult<u32> {
    let count = match int_arg(state, 2) {
        0 => 1,
        count => count.max(0) as u32,
    };
    if let Some(recipe) = recipe_argument(state)? {
        values::craft(state, recipe, count, "TRADE_SKILL_UPDATE")?;
    }
    Ok(0)
}

fn close_trade_skill(state: &mut LuaState) -> LuaResult<u32> {
    fire_named_event_state(state, "TRADE_SKILL_CLOSE", &[]);
    Ok(0)
}

fn collapse_header(state: &mut LuaState) -> LuaResult<u32> {
    set_collapsed(state, true)
}

fn expand_header(state: &mut LuaState) -> LuaResult<u32> {
    set_collapsed(state, false)
}

/// Index zero means every header.
fn set_collapsed(state: &mut LuaState, collapsed: bool) -> LuaResult<u32> {
    let index = int_arg(state, 1);
    let Some(list) = current_list(state)? else {
        return Ok(0);
    };
    let names = list.header_names(index);
    update_window(state, |window| {
        for name in names {
            if collapsed {
                window.collapsed.insert(name);
            } else {
                window.collapsed.remove(&name);
            }
        }
    })?;
    Ok(0)
}

#[cfg(not(feature = "client-era"))]
fn get_description(state: &mut LuaState) -> LuaResult<u32> {
    let text = recipe_argument(state)?
        .filter(|recipe| !recipe.description.is_empty())
        .map(|recipe| recipe.description.to_string());
    push_optional(state, text)
}

#[cfg(not(feature = "client-era"))]
fn set_name_filter(state: &mut LuaState) -> LuaResult<u32> {
    let filter = val_to_string(state, stack_val(state, 1)).unwrap_or_default();
    {
        let mut sim = borrow_state_mut(state)?;
        let window = &mut sim.classic_professions.trade;
        if window.name_filter == filter {
            return Ok(0);
        }
        window.name_filter = filter;
    }
    fire_named_event_state(state, "TRADE_SKILL_FILTER_UPDATE", &[]);
    Ok(0)
}

#[cfg(not(feature = "client-era"))]
fn set_level_filter(state: &mut LuaState) -> LuaResult<u32> {
    let levels = (
        int_arg(state, 1).max(0) as u32,
        int_arg(state, 2).max(0) as u32,
    );
    if borrow_state(state)?.classic_professions.trade.levels != levels {
        update_window(state, |window| window.levels = levels)?;
    }
    Ok(0)
}

#[cfg(any(feature = "client-wrath", feature = "client-mists"))]
fn only_show_makeable(state: &mut LuaState) -> LuaResult<u32> {
    let makeable = values::flag_arg(state, 1);
    if borrow_state(state)?.classic_professions.trade.makeable_only != makeable {
        update_window(state, |window| window.makeable_only = makeable)?;
    }
    Ok(0)
}

#[cfg(any(feature = "client-wrath", feature = "client-mists"))]
fn get_list_link(state: &mut LuaState) -> LuaResult<u32> {
    let link = {
        let sim = borrow_state(state)?;
        let professions = &sim.classic_professions;
        professions.trade_line.and_then(|line| {
            Some(format!(
                "|cffffd000|Htrade:{line}:{}:{}|h[{}]|h|r",
                professions.rank(line),
                professions.max_rank(),
                catalog::profession_name(line)?
            ))
        })
    };
    push_optional(state, link)
}

/// Links of other characters are not modeled.
#[cfg(any(feature = "client-wrath", feature = "client-mists"))]
fn is_linked(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Bool(false));
    Ok(1)
}

/// Crafting completes at once, so nothing repeats.
#[cfg(any(feature = "client-wrath", feature = "client-mists"))]
fn stop_repeat(_state: &mut LuaState) -> LuaResult<u32> {
    Ok(0)
}

#[cfg(feature = "client-mists")]
fn only_show_skill_ups(state: &mut LuaState) -> LuaResult<u32> {
    let skill_ups = values::flag_arg(state, 1);
    if borrow_state(state)?
        .classic_professions
        .trade
        .skill_ups_only
        != skill_ups
    {
        update_window(state, |window| window.skill_ups_only = skill_ups)?;
    }
    Ok(0)
}

#[cfg(feature = "client-mists")]
fn get_only_show_makeable(state: &mut LuaState) -> LuaResult<u32> {
    let makeable = borrow_state(state)?.classic_professions.trade.makeable_only;
    state.push(Val::Bool(makeable));
    Ok(1)
}

#[cfg(feature = "client-mists")]
fn get_only_show_skill_ups(state: &mut LuaState) -> LuaResult<u32> {
    let skill_ups = borrow_state(state)?
        .classic_professions
        .trade
        .skill_ups_only;
    state.push(Val::Bool(skill_ups));
    Ok(1)
}
