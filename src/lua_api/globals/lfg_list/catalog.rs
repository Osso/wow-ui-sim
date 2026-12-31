use crate::c_api::helpers::set_table_array;
use crate::client_profile::ACTIVE;
use crate::lua_api::methods::{borrow_state, create_string, create_table, table_set};
use crate::lua_api::state_types::{
    LfgActivityInfo, LfgAdvancedFilter, LfgCategoryInfo, lfg_list_filter,
};
use crate::lua_bridge::FromStack;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
use std::collections::HashSet;

/// Honor levels came after the classic clients.
const HAS_HONOR_LEVELS: bool = cfg!(feature = "retail-12-1-5");
/// Retail raids.
const RAID_CATEGORY: i32 = 3;
/// Retail arenas and rated battlegrounds.
const RATED_PVP_CATEGORIES: [i32; 2] = [4, 9];
/// `Difficulty` IDs: dungeon, 10 and 25 players, then flexible raid; the last Mythic one is the
/// raid of 25 in Midnight.
const NORMAL_DIFFICULTIES: [i32; 4] = [1, 3, 4, 14];
const HEROIC_DIFFICULTIES: [i32; 4] = [2, 5, 6, 15];
const MYTHIC_DIFFICULTIES: [i32; 3] = [16, 23, 233];

fn find_activity(state: &LuaState, activity_id: u32) -> Option<LfgActivityInfo> {
    borrow_state(state)
        .ok()?
        .lfg_activities
        .iter()
        .find(|a| a.activity_id == activity_id)
        .cloned()
}

pub(super) fn get_activity_info_table(state: &mut LuaState) -> LuaResult<u32> {
    let activity_id = Option::<f64>::from_stack(state, 1)?.unwrap_or(0.0) as u32;
    let Some(act) = find_activity(state, activity_id) else {
        return Ok(0);
    };
    let info = create_table(state);
    set_activity_identity_fields(state, info, &act);
    set_activity_group_fields(state, info, &act);
    set_activity_filter_fields(state, info, &act);
    state.push(info);
    Ok(1)
}

fn set_activity_identity_fields(state: &mut LuaState, info: Val, act: &LfgActivityInfo) {
    let full_name = create_string(state, &act.full_name);
    let short_name = create_string(state, &act.short_name);
    table_set(state, info, "activityID", Val::Num(act.activity_id as f64));
    table_set(state, info, "fullName", full_name);
    table_set(state, info, "shortName", short_name);
}

fn set_activity_group_fields(state: &mut LuaState, info: Val, act: &LfgActivityInfo) {
    table_set(state, info, "categoryID", Val::Num(act.category_id as f64));
    table_set(
        state,
        info,
        "groupFinderActivityGroupID",
        Val::Num(act.group_id as f64),
    );
    let maximum = Val::Num(act.max_players as f64);
    table_set(state, info, "maxPlayers", maximum);
    // Forever 70707 LFGListInfoDocumentation.lua: GroupFinderActivityInfo.
    #[cfg(any(feature = "client-wowforever", feature = "retail-12-1-5"))]
    table_set(state, info, "maxNumPlayers", maximum);
    set_activity_level_fields(state, info, act);
}

/// LFGListInfoDocumentation.lua `GroupFinderActivityInfo` declares the three
/// level fields non-nil. Best guess: the supplied minimum level is also the
/// suggestion. The stored upper suggestion is 0 when not supplied (the `> 0`
/// guard in `LFGUtil_GetFilteredActivities`).
fn set_activity_level_fields(state: &mut LuaState, info: Val, act: &LfgActivityInfo) {
    let min_level = Val::Num(act.min_level as f64);
    table_set(state, info, "minLevel", min_level);
    table_set(state, info, "minLevelSuggestion", min_level);
    table_set(
        state,
        info,
        "maxLevelSuggestion",
        Val::Num(act.max_level_suggestion as f64),
    );
}

fn set_activity_filter_fields(state: &mut LuaState, info: Val, act: &LfgActivityInfo) {
    table_set(
        state,
        info,
        "displayType",
        Val::Num(act.display_type as f64),
    );
    table_set(state, info, "filters", Val::Num(act.filters as f64));
    table_set(
        state,
        info,
        "allowCrossFaction",
        Val::Bool(act.allow_cross_faction),
    );
    table_set(
        state,
        info,
        "ilvlSuggestion",
        Val::Num(act.item_level as f64),
    );
    set_activity_kind_fields(state, info, act);
}

/// INFERRED: the kinds follow from the category, the difficulty and the keystone dungeon.
fn set_activity_kind_fields(state: &mut LuaState, info: Val, act: &LfgActivityInfo) {
    let is_pvp = act.filters & lfg_list_filter::PVP != 0;
    let is_rated = RATED_PVP_CATEGORIES.contains(&act.category_id);
    let is_raid = act.category_id == RAID_CATEGORY;
    let is_current = act.expansion == ACTIVE.current_expansion_level();
    for (field, value) in [
        ("isPvpActivity", is_pvp),
        ("isRatedPvpActivity", is_rated),
        ("useHonorLevel", is_pvp && !is_rated && HAS_HONOR_LEVELS),
        ("isCurrentRaidActivity", is_raid && is_current),
        ("isMythicPlusActivity", act.challenge_map_id.is_some()),
        (
            "isNormalActivity",
            NORMAL_DIFFICULTIES.contains(&act.difficulty_id),
        ),
        (
            "isHeroicActivity",
            HEROIC_DIFFICULTIES.contains(&act.difficulty_id),
        ),
        (
            "isMythicActivity",
            MYTHIC_DIFFICULTIES.contains(&act.difficulty_id),
        ),
    ] {
        table_set(state, info, field, Val::Bool(value));
    }
    table_set(state, info, "mapID", Val::Num(f64::from(act.map_id)));
    table_set(
        state,
        info,
        "difficultyID",
        Val::Num(f64::from(act.difficulty_id)),
    );
}

/// `GetAvailableCategories(filters?)` -> category IDs in their order. A category is available when
/// one of its activities is.
pub(super) fn get_available_categories(state: &mut LuaState) -> LuaResult<u32> {
    let filters = Option::<f64>::from_stack(state, 1)?.unwrap_or(0.0) as u32;
    let ids = {
        let sim = borrow_state(state)?;
        let used: HashSet<i32> = sim
            .available_lfg_activities(filters)
            .map(|a| a.category_id)
            .collect();
        let rows = sim.lfg_category_info.iter();
        ordered_ids(
            rows.filter(|(id, _)| used.contains(id))
                .map(|(&id, info)| (info.order, id)),
        )
    };
    push_ids(state, &ids)
}

/// `GetLfgCategoryInfo(categoryID)` -> table or nil.
pub(super) fn get_lfg_category_info(state: &mut LuaState) -> LuaResult<u32> {
    let category_id = Option::<f64>::from_stack(state, 1)?.unwrap_or(0.0) as i32;
    let info_opt = borrow_state(state)?
        .lfg_category_info
        .get(&category_id)
        .cloned();
    let Some(info) = info_opt else {
        state.push(Val::Nil);
        return Ok(1);
    };
    let table = create_table(state);
    set_lfg_category_info_fields(state, table, &info);
    state.push(table);
    Ok(1)
}

fn set_lfg_category_info_fields(state: &mut LuaState, table: Val, info: &LfgCategoryInfo) {
    let name = create_string(state, &info.name);
    table_set(state, table, "name", name);
    set_lfg_category_info_flags(state, table, info);
    if !info.search_prompt.is_empty() {
        let prompt = create_string(state, &info.search_prompt);
        table_set(state, table, "searchPromptOverride", prompt);
    }
}

fn set_lfg_category_info_flags(state: &mut LuaState, table: Val, info: &LfgCategoryInfo) {
    table_set(
        state,
        table,
        "separateRecommended",
        Val::Bool(info.separate_recommended),
    );
    table_set(
        state,
        table,
        "preferCurrentArea",
        Val::Bool(info.prefer_current_area),
    );
    table_set(
        state,
        table,
        "allowCrossFaction",
        Val::Bool(info.allow_cross_faction),
    );
    table_set(
        state,
        table,
        "autoChooseActivity",
        Val::Bool(info.auto_choose_activity),
    );
    table_set(
        state,
        table,
        "showPlaystyleDropdown",
        Val::Bool(info.show_playstyle_dropdown),
    );
}

/// `GetAvailableActivityGroups(categoryID, filters?)` -> group IDs in their order. A group is
/// available when one of its activities is.
pub(super) fn get_available_activity_groups(state: &mut LuaState) -> LuaResult<u32> {
    let category_id = Option::<f64>::from_stack(state, 1)?.unwrap_or(0.0) as i32;
    let filters = Option::<f64>::from_stack(state, 2)?.unwrap_or(0.0) as u32;
    let ids = {
        let sim = borrow_state(state)?;
        let used: HashSet<u32> = sim
            .available_lfg_activities(filters)
            .filter(|activity| activity.category_id == category_id)
            .map(|activity| activity.group_id)
            .collect();
        let rows = sim.lfg_activity_groups.iter();
        ordered_ids(
            rows.filter(|group| used.contains(&group.group_id))
                .map(|group| (group.order_index, group.group_id as i32)),
        )
    };
    push_ids(state, &ids)
}

/// `GetAvailableActivities(categoryID?, groupID?, filters?, searchTerm?)` -> activity IDs in their order.
pub(super) fn get_available_activities(state: &mut LuaState) -> LuaResult<u32> {
    let category_id = Option::<f64>::from_stack(state, 1)?.map(|v| v as i32);
    let group_id = Option::<f64>::from_stack(state, 2)?.map(|v| v as u32);
    let filters = Option::<f64>::from_stack(state, 3)?.unwrap_or(0.0) as u32;
    let term = Option::<String>::from_stack(state, 4)?.map(|term| term.to_lowercase());
    let ids = {
        let sim = borrow_state(state)?;
        ordered_ids(
            sim.available_lfg_activities(filters)
                .filter(|a| category_id.is_none_or(|id| a.category_id == id))
                .filter(|a| group_id.is_none_or(|id| a.group_id == id))
                .filter(|a| {
                    term.as_ref()
                        .is_none_or(|term| a.full_name.to_lowercase().contains(term.as_str()))
                })
                .map(|a| (a.order_index, a.activity_id as i32)),
        )
    };
    push_ids(state, &ids)
}

/// The IDs by order, then by ID.
fn ordered_ids(rows: impl Iterator<Item = (i32, i32)>) -> Vec<i32> {
    let mut rows: Vec<_> = rows.collect();
    rows.sort_unstable();
    rows.into_iter().map(|(_, id)| id).collect()
}

fn push_ids(state: &mut LuaState, ids: &[i32]) -> LuaResult<u32> {
    let table = create_table(state);
    state.push(table);
    for (index, id) in ids.iter().enumerate() {
        set_table_array(state, table, index as i64 + 1, Val::Num(f64::from(*id)));
    }
    Ok(1)
}

/// `GetActivityGroupInfo(groupID)` -> (name, orderIndex) or nothing.
pub(super) fn get_activity_group_info(state: &mut LuaState) -> LuaResult<u32> {
    let group_id = Option::<f64>::from_stack(state, 1)?.unwrap_or(0.0) as u32;
    let found = borrow_state(state)?
        .lfg_activity_groups
        .iter()
        .find(|g| g.group_id == group_id)
        .map(|g| (g.name.clone(), g.order_index));
    let Some((name, order_index)) = found else {
        return Ok(0);
    };
    let name_val = create_string(state, &name);
    state.push(name_val);
    state.push(Val::Num(order_index as f64));
    Ok(2)
}

/// `GetActivityFullName(activityID, questID?, showWarmode?)` -> string.
pub(super) fn get_activity_full_name(state: &mut LuaState) -> LuaResult<u32> {
    let activity_id = Option::<f64>::from_stack(state, 1)?.unwrap_or(0.0) as u32;
    let name = borrow_state(state)?
        .lfg_activities
        .iter()
        .find(|a| a.activity_id == activity_id)
        .map(|a| a.full_name.clone())
        .unwrap_or_default();
    let val = create_string(state, &name);
    state.push(val);
    Ok(1)
}

/// `GetPlaystyleString(playstyle, generalPlaystyle, activityInfo)` -> string.
///
/// Retail always returns a string. The current sim seeds modern
/// `generalPlaystyle` values, so map those first and fall back to the legacy
/// `playstyle` enum only when no general playstyle is provided.
pub(super) fn get_playstyle_string(state: &mut LuaState) -> LuaResult<u32> {
    let playstyle = Option::<f64>::from_stack(state, 1)?.unwrap_or(0.0) as i32;
    let general_playstyle = Option::<f64>::from_stack(state, 2)?.unwrap_or(0.0) as i32;
    let label = match general_playstyle {
        1 => "Learning",
        2 => "Relaxed",
        3 => "Focused",
        4 => "Expert",
        _ => match playstyle {
            1 => "Standard",
            2 => "Casual",
            3 => "Hardcore",
            _ => "",
        },
    };
    let val = create_string(state, label);
    state.push(val);
    Ok(1)
}

/// `HasActivityList()` -> bool. True when the activity catalog is seeded.
pub(super) fn has_activity_list(state: &mut LuaState) -> LuaResult<u32> {
    let has = !borrow_state(state)?.lfg_activities.is_empty();
    state.push(Val::Bool(has));
    Ok(1)
}

/// `C_LFGList.GetAvailableRoles()`, on Wrath the global `GetAvailableRoles()`: INFERRED the roles of the
/// class of the player.
pub(crate) fn get_available_roles(state: &mut LuaState) -> LuaResult<u32> {
    let class_index = borrow_state(state)?.player.class_index;
    for role in crate::lua_api::game_data::class_roles(class_index) {
        state.push(Val::Bool(role));
    }
    Ok(3)
}

/// `GetAdvancedFilter()` -> table mirroring `LfgAdvancedFilter`.
pub(super) fn get_advanced_filter(state: &mut LuaState) -> LuaResult<u32> {
    let filter = borrow_state(state)?.lfg_advanced_filter.clone();
    let info = create_table(state);
    set_advanced_filter_role_fields(state, info, &filter);
    table_set(
        state,
        info,
        "minimumRating",
        Val::Num(filter.minimum_rating as f64),
    );
    set_advanced_filter_activities(state, info, &filter.activities);
    set_advanced_filter_difficulty_fields(state, info, &filter);
    set_advanced_filter_playstyle_fields(state, info, &filter);
    state.push(info);
    Ok(1)
}

fn set_advanced_filter_role_fields(state: &mut LuaState, info: Val, filter: &LfgAdvancedFilter) {
    table_set(state, info, "needsTank", Val::Bool(filter.needs_tank));
    table_set(state, info, "needsHealer", Val::Bool(filter.needs_healer));
    table_set(state, info, "needsDamage", Val::Bool(filter.needs_damage));
    table_set(
        state,
        info,
        "needsMyClass",
        Val::Bool(filter.needs_my_class),
    );
    table_set(state, info, "hasTank", Val::Bool(filter.has_tank));
    table_set(state, info, "hasHealer", Val::Bool(filter.has_healer));
}

fn set_advanced_filter_activities(state: &mut LuaState, info: Val, activities: &[u32]) {
    let activities_table = u32_array_table(state, activities);
    table_set(state, info, "activities", activities_table);
}

pub(crate) fn u32_array_table(state: &mut LuaState, values: &[u32]) -> Val {
    let table = create_table(state);
    let Val::Table(table_ref) = table else {
        return table;
    };
    for (index, value) in values.iter().enumerate() {
        if let Some(table) = state.gc.tables.get_mut(table_ref) {
            let _ = table.raw_set(
                Val::Num(index as f64 + 1.0),
                Val::Num(*value as f64),
                &state.gc.string_arena,
            );
        }
    }
    state.gc.barrier_back(table_ref);
    table
}

fn set_advanced_filter_difficulty_fields(
    state: &mut LuaState,
    info: Val,
    filter: &LfgAdvancedFilter,
) {
    table_set(
        state,
        info,
        "difficultyNormal",
        Val::Bool(filter.difficulty_normal),
    );
    table_set(
        state,
        info,
        "difficultyHeroic",
        Val::Bool(filter.difficulty_heroic),
    );
    table_set(
        state,
        info,
        "difficultyMythic",
        Val::Bool(filter.difficulty_mythic),
    );
    table_set(
        state,
        info,
        "difficultyMythicPlus",
        Val::Bool(filter.difficulty_mythic_plus),
    );
}

fn set_advanced_filter_playstyle_fields(
    state: &mut LuaState,
    info: Val,
    filter: &LfgAdvancedFilter,
) {
    table_set(
        state,
        info,
        "generalPlaystyle1",
        Val::Bool(filter.general_playstyle1),
    );
    table_set(
        state,
        info,
        "generalPlaystyle2",
        Val::Bool(filter.general_playstyle2),
    );
    table_set(
        state,
        info,
        "generalPlaystyle3",
        Val::Bool(filter.general_playstyle3),
    );
    table_set(
        state,
        info,
        "generalPlaystyle4",
        Val::Bool(filter.general_playstyle4),
    );
}
