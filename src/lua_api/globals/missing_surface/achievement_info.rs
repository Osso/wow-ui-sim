//! `C_AchievementInfo` probe surface backed by `SimState.achievements`
//! and `WorldState.earned_achievements`, plus legacy global achievement
//! helpers still used by older Blizzard code and tests.
//!
//! Migrates `C_AchievementInfo.GetAchievementInfo`,
//! `C_AchievementInfo.GetRewardItemID`, and
//! `C_AchievementInfo.IsValidAchievement` off the namespace stubs, then
//! layers the legacy globals (`GetAchievementInfo`,
//! `GetCategoryList`, `GetCategoryInfo`,
//! `GetCategoryNumAchievements`, `GetAchievementNumCriteria`,
//! `GetAchievementCriteriaInfo`) on top of the same seeded data.

mod categories;
mod category_points;
#[cfg(modern_retail_api)]
pub(crate) mod latest_lists;
mod registration;

use super::{ensure_namespace, set_table_array};
use crate::event::{Event, EventArg};
use crate::lua_api::globals::real::texture_result::push_texture;
use crate::lua_api::globals::unit_misc::existing_guid_for_unit;
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, create_string, frame_id_from_stack, val_to_string,
};
use crate::lua_api::state::{AchievementInfo, SimState};
use crate::lua_bridge::{FromStack, stack_val, table_set_rust_fn_static};
use categories::{
    AchievementCriterion, CategoryBucket, CategoryListKind, achievement_categories, categories_for,
    categories_for_view, category_id_for_achievement, collect_category_achievement_ids,
    criteria_for_achievement, criterion_at, criterion_by_id, find_category, next_achievement_id,
    previous_achievement_id,
};
use category_points::get_category_achievement_points;
use registration::register_legacy_achievement_globals;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;
use rilua::{LuaResult, Val};
use std::collections::HashSet;

const DEFAULT_PORTRAIT_PATH: &str = "Interface\\Icons\\Achievement_Character_Default";

pub(super) fn register_achievement_info_surface(state: &mut LuaState) -> LuaResult<()> {
    let table_ref = ensure_namespace(state, "C_AchievementInfo")?;
    table_set_rust_fn_static(
        state,
        table_ref,
        "GetAchievementInfo",
        c_achievement_info_get_achievement_info,
    )?;
    table_set_rust_fn_static(
        state,
        table_ref,
        "GetRewardItemID",
        c_achievement_info_get_reward_item_id,
    )?;
    table_set_rust_fn_static(
        state,
        table_ref,
        "IsValidAchievement",
        c_achievement_info_is_valid_achievement,
    )?;
    table_set_rust_fn_static(
        state,
        table_ref,
        "SetPortraitTexture",
        c_achievement_info_set_portrait_texture,
    )?;
    register_legacy_achievement_globals(state)?;
    Ok(())
}

fn c_achievement_info_get_achievement_info(state: &mut LuaState) -> LuaResult<u32> {
    let achievement_id = i32::from_stack(state, 1)?;
    let exists = {
        let sim = borrow_state(state)?;
        sim.achievements.contains_key(&achievement_id)
    };
    if !exists {
        return Ok(0);
    }
    push_achievement_info_for_id(state, achievement_id)
}

fn c_achievement_info_get_reward_item_id(state: &mut LuaState) -> LuaResult<u32> {
    let achievement_id = i32::from_stack(state, 1)?;
    let reward = borrow_state(state)?
        .achievements
        .get(&achievement_id)
        .and_then(|a| a.reward_item_id);
    match reward {
        Some(id) => state.push(Val::Num(id as f64)),
        None => state.push(Val::Nil),
    }
    Ok(1)
}

fn c_achievement_info_is_valid_achievement(state: &mut LuaState) -> LuaResult<u32> {
    // Lane retail-ui84 (INFERRED): a missing argument is simply not a valid
    // achievement; the original `AchievementFrame_SelectAchievement` consumer
    // guards on this predicate instead of erroring on an empty selection.
    if matches!(stack_val(state, 1), Val::Nil) {
        state.push(Val::Bool(false));
        return Ok(1);
    }
    let achievement_id = i32::from_stack(state, 1)?;
    let valid = borrow_state(state)?
        .achievements
        .contains_key(&achievement_id);
    state.push(Val::Bool(valid));
    Ok(1)
}

fn c_achievement_info_set_portrait_texture(state: &mut LuaState) -> LuaResult<u32> {
    let Ok(texture_id) = frame_id_from_stack(state, 1) else {
        state.push(Val::Bool(false));
        return Ok(1);
    };
    let mut sim = borrow_state_mut(state)?;
    let Some(frame) = sim.widgets.get_mut_visual(texture_id) else {
        drop(sim);
        state.push(Val::Bool(false));
        return Ok(1);
    };
    frame.texture = Some(DEFAULT_PORTRAIT_PATH.to_string());
    frame.texture_file_data_id = None;
    frame.color_texture = None;
    frame.atlas = None;
    frame.atlas_tex_coords = None;
    drop(sim);
    state.push(Val::Bool(true));
    Ok(1)
}

// VERIFIED (70688, 70707 ordinary native paths): number-of-rewards is a
// boolean record-existence predicate; reward is the signed points byte or nil.
// INFERRED: the simulator achievement catalog represents that record lookup.
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn get_achievement_num_rewards(state: &mut LuaState) -> LuaResult<u32> {
    let id = i32::from_stack(state, 1)?;
    let exists = borrow_state(state)?.achievements.contains_key(&id);
    state.push(Val::Bool(exists));
    Ok(1)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn get_achievement_reward(state: &mut LuaState) -> LuaResult<u32> {
    let id = i32::from_stack(state, 1)?;
    // VERIFIED: the native ordinary path reads this number; its lookup role is UNKNOWN.
    let _index = i32::from_stack(state, 2)?;
    let value = borrow_state(state)?
        .achievements
        .get(&id)
        .map_or(Val::Nil, |info| achievement_points_value(info));
    state.push(value);
    Ok(1)
}

fn achievement_points_value(info: &AchievementInfo) -> Val {
    let points = if cfg!(any(
        feature = "retail-12-1-5",
        feature = "client-wowforever"
    )) {
        i32::from(info.points as i8)
    } else {
        info.points
    };
    Val::Num(f64::from(points))
}

fn get_achievement_info_global(state: &mut LuaState) -> LuaResult<u32> {
    let nargs = (state.top as i32 - state.base as i32).max(0);
    let first_arg = i32::from_stack(state, 1)?;

    if nargs >= 2 {
        let index = i32::from_stack(state, 2)?;
        let Some(category) = find_category(first_arg) else {
            return Ok(0);
        };
        let achievement_ids = indexed_category_achievements(state, category.category_id)?;
        let Some(achievement_id) = achievement_ids.get((index - 1).max(0) as usize).copied() else {
            return Ok(0);
        };
        return push_achievement_info_for_id(state, achievement_id);
    }

    // Wrath statistics and categories share numbers; its consumers pass an achievement here.
    let is_achievement = cfg!(feature = "client-wrath")
        && borrow_state(state)?.achievements.contains_key(&first_arg);
    if !is_achievement && let Some(category) = find_category(first_arg) {
        return push_category_as_achievement(state, category);
    }
    push_achievement_info_for_id(state, first_arg)
}

fn indexed_category_achievements(state: &LuaState, category_id: i32) -> LuaResult<Vec<i32>> {
    let mut ids = category_achievement_ids(state, category_id)?;
    // VERIFIED Wrath Blizzard_AchievementUI.lua:1360-1376: the filters use an offset, so
    // completed achievements come first.
    if cfg!(any(feature = "client-wowforever", feature = "client-wrath")) {
        let sim = borrow_state(state)?;
        ids.sort_by_key(|id| !sim.world.earned_achievements.contains(id));
    }
    Ok(ids)
}

/// Achievements of a category that the player can see.
fn category_achievement_ids(state: &LuaState, category_id: i32) -> LuaResult<Vec<i32>> {
    if !cfg!(feature = "client-wrath") {
        return Ok(collect_category_achievement_ids(category_id));
    }
    // VERIFIED Wrath Blizzard_AchievementUI.lua:1990: the panel adds the children.
    let mut ids = find_category(category_id)
        .map(|category| category.achievement_ids.to_vec())
        .unwrap_or_default();
    hide_other_faction(&*borrow_state(state)?, &mut ids);
    Ok(ids)
}

/// Wrath has some achievements for one faction only.
#[cfg(feature = "client-wrath")]
fn hide_other_faction(sim: &SimState, ids: &mut Vec<i32>) {
    crate::lua_api::globals::real::wrath_achievements::CATALOG.retain_player_faction(sim, ids);
}

#[cfg(not(feature = "client-wrath"))]
fn hide_other_faction(_: &SimState, _: &mut Vec<i32>) {}

fn push_category_as_achievement(state: &mut LuaState, category: &CategoryBucket) -> LuaResult<u32> {
    let name = create_string(state, category.name);
    let empty = create_string(state, "");
    state.push(Val::Num(category.category_id as f64));
    state.push(name);
    state.push(Val::Num(0.0));
    state.push(Val::Bool(false));
    state.push(Val::Nil);
    state.push(Val::Nil);
    state.push(Val::Nil);
    state.push(empty.clone());
    state.push(Val::Num(category.flags as f64));
    state.push(Val::Num(0.0));
    state.push(empty.clone());
    state.push(Val::Bool(false));
    state.push(Val::Bool(false));
    state.push(empty);
    state.push(Val::Bool(false));
    Ok(15)
}

fn get_category_list(state: &mut LuaState) -> LuaResult<u32> {
    push_category_list(state, CategoryListKind::Achievement);
    Ok(1)
}

fn get_guild_category_list(state: &mut LuaState) -> LuaResult<u32> {
    push_category_list(state, CategoryListKind::Guild);
    Ok(1)
}

fn get_statistics_category_list(state: &mut LuaState) -> LuaResult<u32> {
    push_category_list(state, CategoryListKind::Statistics);
    Ok(1)
}

fn get_category_info(state: &mut LuaState) -> LuaResult<u32> {
    let category_id = i32::from_stack(state, 1)?;
    let Some(category) = find_category(category_id) else {
        return Ok(0);
    };
    #[cfg(feature = "retail-12-1-5")]
    let category_name = sim_data_profile::achievement_summary_retail::ROOT_CATEGORY_NAMES
        .iter()
        .find(|(id, _)| *id == category_id)
        .map_or(category.name, |(_, name)| *name);
    #[cfg(not(feature = "retail-12-1-5"))]
    let category_name = category.name;
    let name = create_string(state, category_name);
    state.push(name);
    state.push(Val::Num(category.parent_id as f64));
    state.push(Val::Num(category.flags as f64));
    Ok(3)
}

fn get_achievement_category(state: &mut LuaState) -> LuaResult<u32> {
    let achievement_id = i32::from_stack(state, 1)?;
    match category_id_for_achievement(achievement_id) {
        Some(category_id) => state.push(Val::Num(category_id as f64)),
        None => state.push(Val::Nil),
    }
    Ok(1)
}

fn get_category_num_achievements(state: &mut LuaState) -> LuaResult<u32> {
    let category_id = i32::from_stack(state, 1)?;
    let Some(category) = find_category(category_id) else {
        push_category_counts(state, 0, 0);
        return Ok(3);
    };
    let achievement_ids = if cfg!(feature = "retail-12-1-5") {
        // Mainline AchievementFrame_GetCategoryTotalNumAchievements adds children.
        category.achievement_ids.to_vec()
    } else {
        category_achievement_ids(state, category.category_id)?
    };
    let completed = count_completed_achievements(state, &achievement_ids)?;
    push_category_counts(state, achievement_ids.len() as i32, completed);
    Ok(3)
}

fn get_achievement_num_criteria(state: &mut LuaState) -> LuaResult<u32> {
    let criteria_len = criteria_for_achievement(i32::from_stack(state, 1)?)
        .map(|criteria| criteria.len())
        .unwrap_or_default();
    state.push(Val::Num(criteria_len as f64));
    Ok(1)
}

fn get_achievement_criteria_info(state: &mut LuaState) -> LuaResult<u32> {
    let achievement_id = i32::from_stack(state, 1)?;
    let criterion_index = i32::from_stack(state, 2)?;
    push_criterion_result(
        state,
        achievement_id,
        criterion_at(achievement_id, criterion_index),
    )
}

fn get_achievement_criteria_info_by_id(state: &mut LuaState) -> LuaResult<u32> {
    let achievement_id = i32::from_stack(state, 1)?;
    let criterion_id = i32::from_stack(state, 2)?;
    push_criterion_result(
        state,
        achievement_id,
        criterion_by_id(achievement_id, criterion_id),
    )
}

fn push_criterion_result(
    state: &mut LuaState,
    achievement_id: i32,
    criterion: Option<&AchievementCriterion>,
) -> LuaResult<u32> {
    let Some(criterion) = criterion else {
        state.push(Val::Nil);
        return Ok(1);
    };
    push_criterion_multiret(state, achievement_id, criterion)?;
    Ok(13)
}

fn get_previous_achievement(state: &mut LuaState) -> LuaResult<u32> {
    let achievement_id = i32::from_stack(state, 1)?;
    match previous_achievement_id(achievement_id) {
        Some(previous_id) => state.push(Val::Num(previous_id as f64)),
        None => state.push(Val::Nil),
    }
    Ok(1)
}

fn get_next_achievement(state: &mut LuaState) -> LuaResult<u32> {
    let achievement_id = i32::from_stack(state, 1)?;
    match next_achievement_id(achievement_id) {
        Some(next_id) => {
            let completed = {
                let sim = borrow_state(state)?;
                is_achievement_completed(&sim.world.earned_achievements, next_id)
            };
            state.push(Val::Num(next_id as f64));
            state.push(Val::Bool(completed));
        }
        None => {
            state.push(Val::Nil);
            state.push(Val::Bool(false));
        }
    }
    Ok(2)
}

fn get_latest_completed_achievements(state: &mut LuaState) -> LuaResult<u32> {
    let guild_view = bool::from_stack(state, 1).unwrap_or(false);
    let earned_ids = {
        let sim = borrow_state(state)?;
        let mut rows: Vec<_> = sim
            .world
            .earned_achievements
            .iter()
            .copied()
            .filter(|id| {
                sim.achievements
                    .get(id)
                    .is_some_and(|info| info.is_guild == guild_view)
            })
            .filter_map(|id| {
                sim.world
                    .achievement_completion_dates
                    .get(&id)
                    .map(|date| (id, *date))
            })
            .collect();
        rows.sort_by_key(|(id, date)| {
            (
                std::cmp::Reverse((date.year, date.month, date.day, date.hour, date.minute)),
                *id,
            )
        });
        rows.into_iter().map(|(id, _)| id).collect::<Vec<_>>()
    };
    let count = earned_ids.len() as u32;

    for achievement_id in &earned_ids {
        state.push(Val::Num((*achievement_id) as f64));
    }
    Ok(count)
}

fn get_achievement_guild_rep(state: &mut LuaState) -> LuaResult<u32> {
    let achievement_id = i32::from_stack(state, 1)?;
    let entry = borrow_state(state)?
        .achievement_guild_rep
        .get(&achievement_id)
        .cloned()
        .unwrap_or_default();
    state.push(Val::Bool(entry.requires_rep));
    // VERIFIED (Retail 70688 and Forever 70707): no requirement returns one false.
    if !entry.requires_rep && crate::client_profile::ACTIVE.shares_retail_12_api() {
        return Ok(1);
    }
    state.push(Val::Bool(entry.has_rep));
    state.push(match entry.rep_level {
        Some(level) => Val::Num(level as f64),
        None => Val::Nil,
    });
    Ok(3)
}

fn get_statistic(state: &mut LuaState) -> LuaResult<u32> {
    let nargs = (state.top as i32 - state.base as i32).max(0);
    if nargs >= 2 {
        return get_indexed_statistic(state);
    }
    let achievement_id = i32::from_stack(state, 1)?;
    let entry = read_statistic_value(state, achievement_id)?;
    match entry {
        Some(stat) => {
            let quantity = create_string(state, &stat.quantity);
            state.push(quantity);
            state.push(Val::Bool(stat.is_counter));
        }
        None => {
            state.push(Val::Nil);
            state.push(Val::Bool(false));
        }
    }
    Ok(2)
}

fn get_indexed_statistic(state: &mut LuaState) -> LuaResult<u32> {
    let category = i32::from_stack(state, 1)?;
    let index = i32::from_stack(state, 2)?;
    let id = usize::try_from(index.saturating_sub(1))
        .ok()
        .and_then(|index| categories::indexed_statistic_id(category, index));
    let entry = match id {
        Some(id) => read_statistic_value(state, id)?,
        None => None,
    };
    let quantity = entry.map_or(Val::Nil, |stat| create_string(state, &stat.quantity));
    state.push(quantity);
    state.push(Val::Bool(id.is_none()));
    state.push(id.map_or(Val::Nil, |id| Val::Num(f64::from(id))));
    Ok(3)
}

fn read_statistic_value(
    state: &LuaState,
    id: i32,
) -> LuaResult<Option<crate::lua_api::state::AchievementStatistic>> {
    let sim = borrow_state(state)?;
    if let Some(stat) = sim.achievement_statistics.get(&id) {
        return Ok(Some(stat.clone()));
    }
    #[cfg(feature = "retail-12-1-5")]
    if let Some(quantity) = retail_statistic_quantity(&sim, id) {
        return Ok(Some(crate::lua_api::state::AchievementStatistic {
            quantity: quantity.to_string(),
            is_counter: true,
        }));
    }
    Ok(None)
}

#[cfg(feature = "retail-12-1-5")]
fn retail_statistic_quantity(sim: &crate::lua_api::state::SimState, id: i32) -> Option<usize> {
    // INFERRED: these are current supplied scenario observations, not lifetime DB2 values.
    if id == 98 {
        return Some(sim.quest_log_entries.completed_quest_ids.len());
    }
    let quality = match id {
        14897 => 2,
        14898 => 3,
        14899 => 4,
        14900 => 5,
        14901 => 7,
        _ => return None,
    };
    Some(
        sim.player
            .equipped_items
            .values()
            .filter_map(|item| sim.item_info(item.item_id))
            .filter(|item| item.quality == quality)
            .count(),
    )
}

fn achievement_ids_for_view(sim: &SimState, is_guild_view: bool) -> Vec<i32> {
    let categories = categories_for_view(is_guild_view);
    let mut ids: Vec<_> = (categories.iter())
        .flat_map(|category| category.achievement_ids.iter().copied())
        .collect();
    hide_other_faction(sim, &mut ids);
    ids
}

fn get_num_completed_achievements(state: &mut LuaState) -> LuaResult<u32> {
    let is_guild_view = bool::from_stack(state, 1).unwrap_or(false);
    let ids = achievement_ids_for_view(&*borrow_state(state)?, is_guild_view);
    let total = ids.len();
    let completed = count_completed_achievements(state, &ids)?;
    state.push(Val::Num(total as f64));
    state.push(Val::Num(completed as f64));
    Ok(2)
}

fn get_achievement_link(state: &mut LuaState) -> LuaResult<u32> {
    let Some(achievement_id) = achievement_id_from_stack(state, 1) else {
        state.push(Val::Nil);
        return Ok(1);
    };
    let link = {
        let sim = borrow_state(state)?;
        build_achievement_link(&sim, achievement_id)
    };
    let value = match link {
        Some(link) => create_string(state, &link),
        None => Val::Nil,
    };
    state.push(value);
    Ok(1)
}

fn build_achievement_link(sim: &crate::lua_api::SimState, id: i32) -> Option<String> {
    let info = sim.achievements.get(&id)?;
    let guid = crate::lua_api::state::SEEDED_LOCAL_CHARACTER_GUID;
    let (completed, month, day, year) = achievement_link_completion(sim, id, info.is_guild);
    Some(format!(
        "|cffffff00|Hachievement:{id}:{guid}:{completed}:{month}:{day}:{year}:0:0:0:0|h[{}]|h|r",
        info.name
    ))
}

fn achievement_link_completion(
    sim: &crate::lua_api::SimState,
    id: i32,
    guild: bool,
) -> (u8, i32, i32, i32) {
    use crate::client_profile::ACTIVE;
    if !ACTIVE.uses_retail_model() || guild {
        return (1, 1, 15, 2025);
    }
    // R88h261: older ordinary self-link uses the completion record; staged
    // missing date fields are INFERRED. Live criteria words remain UNKNOWN.
    let date = sim
        .world
        .achievement_completion_dates
        .get(&id)
        .filter(|_| sim.world.earned_achievements.contains(&id));
    date.map_or((0, 0, 0, -1), |date| {
        (1, i32::from(date.month), i32::from(date.day), date.year)
    })
}

fn achievement_id_from_stack(state: &LuaState, index: i32) -> Option<i32> {
    let value = stack_val(state, index);
    match value {
        Val::Num(id) => Some(id as i32),
        Val::Str(_) => val_to_string(state, value)?.parse::<i32>().ok(),
        _ => None,
    }
}

fn set_achievement_comparison_unit(state: &mut LuaState) -> LuaResult<u32> {
    let unit = String::from_stack(state, 1).ok().filter(|s| !s.is_empty());
    let Some(unit) = unit else {
        state.push(Val::Bool(false));
        return Ok(1);
    };
    {
        let mut sim = borrow_state_mut(state)?;
        // The payload is the inspected GUID, so a unit that does not exist gets no reply.
        if let Some(guid) = existing_guid_for_unit(&sim, &unit) {
            sim.events.push(Event {
                name: "INSPECT_ACHIEVEMENT_READY".to_string(),
                args: vec![EventArg::String(guid)],
            });
        }
        sim.achievement_comparison_unit = Some(unit);
    }
    state.push(Val::Bool(true));
    Ok(1)
}

fn clear_achievement_comparison_unit(state: &mut LuaState) -> LuaResult<u32> {
    borrow_state_mut(state)?.achievement_comparison_unit = None;
    Ok(0)
}

fn get_achievement_comparison_info(state: &mut LuaState) -> LuaResult<u32> {
    let achievement_id = i32::from_stack(state, 1)?;
    let date = {
        let sim = borrow_state(state)?;
        if sim.achievement_comparison_unit.is_none() {
            None
        } else if !sim
            .achievement_comparison_data
            .earned
            .contains(&achievement_id)
        {
            None
        } else {
            Some(
                sim.achievement_comparison_data
                    .completion_dates
                    .get(&achievement_id)
                    .copied()
                    .unwrap_or((0, 0, 0)),
            )
        }
    };
    let Some((month, day, year)) = date else {
        state.push(Val::Bool(false));
        state.push(Val::Nil);
        state.push(Val::Nil);
        state.push(Val::Nil);
        return Ok(4);
    };
    state.push(Val::Bool(true));
    state.push(Val::Num(month as f64));
    state.push(Val::Num(day as f64));
    state.push(Val::Num(year as f64));
    Ok(4)
}

fn get_comparison_achievement_points(state: &mut LuaState) -> LuaResult<u32> {
    let total: i32 = {
        let sim = borrow_state(state)?;
        if sim.achievement_comparison_unit.is_none() {
            0
        } else {
            achievement_categories()
                .iter()
                .flat_map(|category| category.achievement_ids.iter())
                .filter(|id| sim.achievement_comparison_data.earned.contains(id))
                .filter_map(|id| sim.achievements.get(id))
                .map(|info| info.points)
                .sum()
        }
    };
    state.push(Val::Num(total as f64));
    Ok(1)
}

fn get_comparison_category_num_achievements(state: &mut LuaState) -> LuaResult<u32> {
    let category_id = i32::from_stack(state, 1)?;
    let achievement_ids = category_achievement_ids(state, category_id)?;
    let completed = {
        let sim = borrow_state(state)?;
        if sim.achievement_comparison_unit.is_none() {
            0
        } else {
            achievement_ids
                .iter()
                .filter(|id| sim.achievement_comparison_data.earned.contains(id))
                .count() as i32
        }
    };
    state.push(Val::Num(completed as f64));
    Ok(1)
}

fn get_comparison_statistic(state: &mut LuaState) -> LuaResult<u32> {
    let achievement_id = i32::from_stack(state, 1)?;
    let quantity = {
        let sim = borrow_state(state)?;
        if sim.achievement_comparison_unit.is_none() {
            None
        } else {
            sim.achievement_comparison_data
                .statistics
                .get(&achievement_id)
                .cloned()
        }
    };
    match quantity {
        Some(text) => {
            let val = create_string(state, &text);
            state.push(val);
        }
        None => state.push(Val::Nil),
    }
    Ok(1)
}

fn get_guild_achievement_num_members(state: &mut LuaState) -> LuaResult<u32> {
    let achievement_id = i32::from_stack(state, 1)?;
    let count = borrow_state(state)?
        .guild_achievement_members
        .get(&achievement_id)
        .map(|members| members.len() as i32)
        .unwrap_or(0);
    state.push(Val::Num(count as f64));
    Ok(1)
}

fn get_guild_achievement_members(_state: &mut LuaState) -> LuaResult<u32> {
    Ok(0)
}

fn get_guild_achievement_member_info(state: &mut LuaState) -> LuaResult<u32> {
    let achievement_id = i32::from_stack(state, 1)?;
    let index = i32::from_stack(state, 2)?;
    let name = {
        let sim = borrow_state(state)?;
        sim.guild_achievement_members
            .get(&achievement_id)
            .and_then(|members| {
                usize::try_from(index - 1)
                    .ok()
                    .and_then(|idx| members.get(idx))
            })
            .cloned()
    };
    match name {
        Some(text) => {
            let val = create_string(state, &text);
            state.push(val);
        }
        None => state.push(Val::Nil),
    }
    Ok(1)
}

fn set_achievement_search_string(state: &mut LuaState) -> LuaResult<u32> {
    let query = String::from_stack(state, 1).unwrap_or_default();
    search_achievements(state, query)?;
    if cfg!(feature = "client-wowforever") {
        publish_search_result(state)?;
    }
    state.push(Val::Bool(true));
    Ok(1)
}

fn search_achievements(state: &LuaState, query: String) -> LuaResult<()> {
    let mut sim = borrow_state_mut(state)?;
    let filtered_ids = match_achievements_by_query(&sim.achievements, &query);
    let count = filtered_ids.len() as i32;
    sim.achievement_search.query = query;
    sim.achievement_search.progress = count;
    sim.achievement_search.size = count;
    sim.achievement_search.filtered_ids = filtered_ids;
    Ok(())
}

fn publish_search_result(state: &mut LuaState) -> LuaResult<()> {
    crate::lua_api::globals::state_backed_queries::dispatch_event_now(
        state,
        "ACHIEVEMENT_SEARCH_UPDATED",
        &[],
    )
}

fn match_achievements_by_query(
    achievements: &::std::collections::HashMap<i32, AchievementInfo>,
    query: &str,
) -> Vec<i32> {
    // INFERRED R88h97: an empty Camelot search selects the entire challenge
    // catalog. The selected original OnShow consumer rebuilds this search.
    if query.is_empty() && !cfg!(feature = "client-wowforever") {
        return Vec::new();
    }
    let needle = query.to_lowercase();
    let mut matches: Vec<i32> = achievements
        .values()
        .filter(|info| crate::c_api::forever_talents::challenge_in_source_set(info.achievement_id))
        .filter(|info| info.name.to_lowercase().contains(&needle))
        .map(|info| info.achievement_id)
        .collect();
    matches.sort();
    matches
}

fn get_achievement_search_progress(state: &mut LuaState) -> LuaResult<u32> {
    let progress = borrow_state(state)?.achievement_search.progress;
    state.push(Val::Num(progress as f64));
    Ok(1)
}

fn get_achievement_search_size(state: &mut LuaState) -> LuaResult<u32> {
    let size = borrow_state(state)?.achievement_search.size;
    state.push(Val::Num(size as f64));
    Ok(1)
}

fn get_num_filtered_achievements(state: &mut LuaState) -> LuaResult<u32> {
    let count = borrow_state(state)?.achievement_search.filtered_ids.len() as i32;
    state.push(Val::Num(count as f64));
    Ok(1)
}

fn get_filtered_achievement_id(state: &mut LuaState) -> LuaResult<u32> {
    let index = i32::from_stack(state, 1)?;
    let id = {
        let sim = borrow_state(state)?;
        usize::try_from(index - 1)
            .ok()
            .and_then(|idx| sim.achievement_search.filtered_ids.get(idx).copied())
    };
    match id {
        Some(value) => state.push(Val::Num(value as f64)),
        None => state.push(Val::Nil),
    }
    Ok(1)
}

fn set_focused_achievement(state: &mut LuaState) -> LuaResult<u32> {
    let achievement_id = i32::from_stack(state, 1).ok();
    borrow_state_mut(state)?.focused_achievement = achievement_id;
    Ok(0)
}

fn get_total_achievement_points(state: &mut LuaState) -> LuaResult<u32> {
    let is_guild_view = bool::from_stack(state, 1).unwrap_or(false);
    let categories = categories_for_view(is_guild_view);
    let total_points: i32 = {
        let sim = borrow_state(state)?;
        categories
            .iter()
            .flat_map(|category| category.achievement_ids.iter())
            .filter(|achievement_id| sim.world.earned_achievements.contains(achievement_id))
            .filter_map(|achievement_id| sim.achievements.get(achievement_id))
            .map(|info| info.points)
            .sum()
    };
    state.push(Val::Num(total_points as f64));
    Ok(1)
}

fn push_achievement_info_for_id(state: &mut LuaState, achievement_id: i32) -> LuaResult<u32> {
    let row = {
        let sim = borrow_state(state)?;
        let info = sim
            .achievements
            .get(&achievement_id)
            .cloned()
            .unwrap_or(AchievementInfo {
                achievement_id,
                name: String::new(),
                points: 0,
                description: String::new(),
                flags: 0,
                icon: 0,
                reward_text: String::new(),
                is_guild: false,
                is_statistic: false,
                reward_item_id: None,
            });
        let completed = sim.world.earned_achievements.contains(&achievement_id);
        let date = sim
            .world
            .achievement_completion_dates
            .get(&achievement_id)
            .copied()
            .filter(|_| completed);
        (info, completed, date)
    };
    push_achievement_multiret(state, &row.0, row.1, row.2);
    Ok(15)
}

fn push_category_list(state: &mut LuaState, kind: CategoryListKind) {
    let table_ref = state.gc.alloc_table(Table::new());
    let table = Val::Table(table_ref);
    for (index, category) in categories_for(kind).iter().enumerate() {
        set_table_array(
            state,
            table,
            (index + 1) as i64,
            Val::Num(category.category_id as f64),
        );
    }
    state.push(table);
}

fn count_completed_achievements(state: &mut LuaState, achievement_ids: &[i32]) -> LuaResult<i32> {
    let sim = borrow_state(state)?;
    Ok(achievement_ids
        .iter()
        .filter(|achievement_id| {
            is_achievement_completed(&sim.world.earned_achievements, **achievement_id)
        })
        .count() as i32)
}

fn is_achievement_completed(earned_achievements: &HashSet<i32>, achievement_id: i32) -> bool {
    earned_achievements.contains(&achievement_id)
}

fn push_category_counts(state: &mut LuaState, total: i32, completed: i32) {
    state.push(Val::Num(total as f64));
    state.push(Val::Num(completed as f64));
    state.push(Val::Num((total - completed) as f64));
}

fn push_criterion_multiret(
    state: &mut LuaState,
    achievement_id: i32,
    criterion: &AchievementCriterion,
) -> LuaResult<()> {
    let completed = borrow_state(state)?
        .world
        .earned_achievements
        .contains(&achievement_id);
    let quantity = if completed {
        criterion.required_quantity
    } else {
        0
    };
    let name = create_string(state, criterion.name);
    let char_name = create_string(state, "");
    let quantity_string = create_string(
        state,
        &format!("{quantity}/{}", criterion.required_quantity),
    );
    state.push(name);
    state.push(Val::Num(0.0));
    state.push(Val::Bool(completed));
    state.push(Val::Num(quantity as f64));
    state.push(Val::Num(criterion.required_quantity as f64));
    state.push(char_name);
    state.push(Val::Num(0.0));
    state.push(Val::Num(0.0));
    state.push(quantity_string);
    state.push(Val::Num(criterion.id as f64));
    state.push(Val::Bool(true));
    state.push(Val::Num(0.0));
    state.push(Val::Num(0.0));
    Ok(())
}

fn push_achievement_multiret(
    state: &mut LuaState,
    info: &AchievementInfo,
    completed: bool,
    date: Option<crate::c_api::c_calendar::CivilDateTime>,
) {
    let name = create_string(state, &info.name);
    let description = create_string(state, &info.description);
    let reward_text = create_string(state, &info.reward_text);
    let earned_by = create_string(state, if completed { "player" } else { "" });

    state.push(Val::Num(info.achievement_id as f64));
    state.push(name);
    state.push(achievement_points_value(info));
    state.push(Val::Bool(completed));
    push_completion_date(state, date);
    state.push(description);
    state.push(Val::Num(info.flags as f64));
    push_texture(state, info.icon as u32);
    state.push(reward_text);
    state.push(Val::Bool(info.is_guild));
    state.push(Val::Bool(completed));
    state.push(earned_by);
    state.push(Val::Bool(info.is_statistic));
}

fn push_completion_date(
    state: &mut LuaState,
    date: Option<crate::c_api::c_calendar::CivilDateTime>,
) {
    for value in date
        .map(|date| [i32::from(date.month), i32::from(date.day), date.year])
        .map(|values| values.map(|value| Val::Num(f64::from(value))))
        .unwrap_or([Val::Nil, Val::Nil, Val::Nil])
    {
        state.push(value);
    }
}
