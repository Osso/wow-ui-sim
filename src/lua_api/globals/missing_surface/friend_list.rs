//! `C_FriendList` probe surface backed by social friend state.
//!
//! Blizzard's Friends frame only needs a tiny read surface in the sim:
//! friend counts, friend-by-index/name lookups, and the who-list row
//! probe used by the search UI.

use super::ensure_namespace;
use crate::c_api::c_friend_list::{
    build_friend_info_table, friends_in_display_order, show_friends,
};
use crate::lua_api::methods::{borrow_state, create_string, create_table, table_set_static};
use crate::lua_api::state::SocialFriend;
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

#[derive(Clone, Copy)]
struct FriendListRow {
    name: &'static str,
    level: i32,
    area: &'static str,
    class_name: &'static str,
    class_id: i32,
    race_str: &'static str,
    race_id: i32,
    gender: i32,
    full_guild_name: &'static str,
}

const FRIEND_LIST_ROWS: &[FriendListRow] = &[
    FriendListRow {
        name: "Alyth",
        level: 80,
        area: "Stormwind City",
        class_name: "Paladin",
        class_id: 2,
        race_str: "Human",
        race_id: 1,
        gender: 2,
        full_guild_name: "Heroes of Azeroth",
    },
    FriendListRow {
        name: "Brennor",
        level: 80,
        area: "Duskwood",
        class_name: "Warrior",
        class_id: 1,
        race_str: "Human",
        race_id: 1,
        gender: 2,
        full_guild_name: "Heroes of Azeroth",
    },
];

pub(super) fn register_friend_list_surface(state: &mut LuaState) -> LuaResult<()> {
    let table_ref = ensure_namespace(state, "C_FriendList")?;
    table_set_rust_fn_static(state, table_ref, "GetNumFriends", get_num_friends)?;
    table_set_rust_fn_static(
        state,
        table_ref,
        "GetNumOnlineFriends",
        get_num_online_friends,
    )?;
    table_set_rust_fn_static(state, table_ref, "GetNumIgnores", get_num_ignores)?;
    table_set_rust_fn_static(state, table_ref, "GetIgnoreName", get_ignore_name)?;
    table_set_rust_fn_static(
        state,
        table_ref,
        "GetFriendInfoByIndex",
        get_friend_info_by_index,
    )?;
    #[cfg(not(any(feature = "client-retail", feature = "client-ptr")))]
    table_set_rust_fn_static(
        state,
        table_ref,
        "GetFriendInfoByName",
        get_friend_info_by_name,
    )?;
    table_set_rust_fn_static(state, table_ref, "IsFriend", is_friend)?;
    table_set_rust_fn_static(state, table_ref, "GetWhoInfo", get_who_info)?;
    table_set_rust_fn_static(state, table_ref, "GetNumWhoResults", get_num_who_results)?;
    table_set_rust_fn_static(state, table_ref, "SetWhoToUi", set_who_to_ui)?;
    #[cfg(modern_retail_api)]
    if matches!(
        crate::client_profile::ACTIVE,
        crate::client_profile::ClientProfile::Ptr
            | crate::client_profile::ClientProfile::WowForever
    ) {
        table_set_rust_fn_static(state, table_ref, "GetWhoRaceFilters", get_who_race_filters)?;
    }
    table_set_rust_fn_static(state, table_ref, "ShowFriends", show_friends)?;
    crate::c_api::who_routing::register_c_friend_list(state, table_ref)
}

fn get_num_friends(state: &mut LuaState) -> LuaResult<u32> {
    let count = borrow_state(state)?.social_friends.len();
    state.push(Val::Num(count as f64));
    Ok(1)
}

fn get_num_online_friends(state: &mut LuaState) -> LuaResult<u32> {
    let count = borrow_state(state)?
        .social_friends
        .iter()
        .filter(|friend| friend.is_online)
        .count();
    state.push(Val::Num(count as f64));
    Ok(1)
}

fn get_num_ignores(state: &mut LuaState) -> LuaResult<u32> {
    #[cfg(any(
        feature = "retail-12-1-5",
        feature = "client-wowforever",
        feature = "client-wrath"
    ))]
    let count = borrow_state(state)?.social_ignores.len().min(50);
    #[cfg(not(any(
        feature = "retail-12-1-5",
        feature = "client-wowforever",
        feature = "client-wrath"
    )))]
    let count = 0;
    state.push(Val::Num(count as f64));
    Ok(1)
}

fn get_ignore_name(state: &mut LuaState) -> LuaResult<u32> {
    let index = i32::from_stack(state, 1)?;
    #[cfg(not(any(
        feature = "retail-12-1-5",
        feature = "client-wowforever",
        feature = "client-wrath"
    )))]
    let _ = index;
    #[cfg(any(
        feature = "retail-12-1-5",
        feature = "client-wowforever",
        feature = "client-wrath"
    ))]
    let name = {
        let ignores = &borrow_state(state)?.social_ignores;
        index
            .checked_sub(1)
            .and_then(|index| usize::try_from(index).ok())
            .and_then(|index| ignores.get(index).cloned())
    };
    #[cfg(not(any(
        feature = "retail-12-1-5",
        feature = "client-wowforever",
        feature = "client-wrath"
    )))]
    let name: Option<String> = None;
    let value = name.map_or_else(|| Val::Nil, |name| create_string(state, &name));
    state.push(value);
    Ok(1)
}

fn get_friend_info_by_index(state: &mut LuaState) -> LuaResult<u32> {
    let index = i32::from_stack(state, 1)?;
    let Some(friend) = social_friend_by_display_index(state, index)? else {
        state.push(Val::Nil);
        return Ok(1);
    };
    let table = build_friend_info_table(state, &friend);
    state.push(table);
    Ok(1)
}

#[cfg(not(any(feature = "client-retail", feature = "client-ptr")))]
fn get_friend_info_by_name(state: &mut LuaState) -> LuaResult<u32> {
    let name = String::from_stack(state, 1)?;
    let friend = {
        let sim = borrow_state(state)?;
        sim.social_friends
            .iter()
            .find(|friend| friend.name == name)
            .cloned()
    };
    let Some(friend) = friend else {
        state.push(Val::Nil);
        return Ok(1);
    };
    let table = build_friend_info_table(state, &friend);
    state.push(table);
    Ok(1)
}

fn is_friend(state: &mut LuaState) -> LuaResult<u32> {
    let name = String::from_stack(state, 1)?;
    let is_friend = borrow_state(state)?
        .social_friends
        .iter()
        .any(|friend| friend.name == name);
    state.push(Val::Bool(is_friend));
    Ok(1)
}

fn get_who_info(state: &mut LuaState) -> LuaResult<u32> {
    let index = i32::from_stack(state, 1)?;
    let Some(row) = who_row_by_index(state, index)? else {
        state.push(Val::Nil);
        return Ok(1);
    };
    let who_info = build_who_info_table(state, row);
    state.push(who_info);
    Ok(1)
}

/// Best guess (UNVERIFIED native roster): the core playable races of the
/// character-create race fixture, keyed by ChrRaces ID.
/// See docs/specs/forever-lfg-vanilla-style-inputs.md.
#[cfg(modern_retail_api)]
const WHO_RACE_FILTERS: &[(i32, &str)] = &[
    (1, "Human"),
    (2, "Orc"),
    (3, "Dwarf"),
    (4, "Night Elf"),
    (5, "Undead"),
    (6, "Tauren"),
    (7, "Gnome"),
    (8, "Troll"),
    (9, "Goblin"),
    (10, "Blood Elf"),
    (11, "Draenei"),
    (22, "Worgen"),
    (24, "Pandaren"),
];

/// Returns a fresh `WhoFilter` array; the WhoList consumer sorts it in place.
#[cfg(modern_retail_api)]
fn get_who_race_filters(state: &mut LuaState) -> LuaResult<u32> {
    let filters = create_table(state);
    state.push(filters);
    let Val::Table(filters_ref) = filters else {
        return Ok(1);
    };
    for (index, (race_id, race_name)) in WHO_RACE_FILTERS.iter().enumerate() {
        let filter = create_table(state);
        if let Some(table) = state.gc.tables.get_mut(filters_ref) {
            let key = Val::Num((index + 1) as f64);
            let _ = table.raw_set(key, filter, &state.gc.string_arena);
        }
        state.gc.barrier_back(filters_ref);
        let name = create_string(state, race_name);
        table_set_static(state, filter, "name", name);
        table_set_static(state, filter, "ID", Val::Num(f64::from(*race_id)));
    }
    Ok(1)
}

fn get_num_who_results(state: &mut LuaState) -> LuaResult<u32> {
    let who_count = who_rows(&*borrow_state(state)?).count() as f64;
    state.push(Val::Num(who_count));
    state.push(Val::Num(who_count));
    Ok(2)
}

fn set_who_to_ui(state: &mut LuaState) -> LuaResult<u32> {
    let enabled = bool::from_stack(state, 1)?;
    crate::lua_api::methods::borrow_state_mut(state)?
        .who_routing
        .to_ui = enabled;
    Ok(0)
}

/// 3.3.5 `GetWhoInfo`: name, guild, level, race, class, zone, classFileName.
#[cfg(feature = "client-wrath")]
pub(crate) fn get_who_info_tuple(state: &mut LuaState) -> LuaResult<u32> {
    let index = i32::from_stack(state, 1)?;
    let Some(row) = who_row_by_index(state, index)? else {
        return Ok(0);
    };
    let file_name = row.class_name.to_uppercase().replace(' ', "");
    for text in [row.name, row.full_guild_name] {
        let value = create_string(state, text);
        state.push(value);
    }
    state.push(Val::Num(f64::from(row.level)));
    for text in [row.race_str, row.class_name, row.area, file_name.as_str()] {
        let value = create_string(state, text);
        state.push(value);
    }
    Ok(7)
}

/// Who rows in the order set by the last `C_FriendList.SortWho`.
fn who_row_by_index(state: &LuaState, index: i32) -> LuaResult<Option<&'static FriendListRow>> {
    let Some(zero_based) = index.checked_sub(1).and_then(|i| usize::try_from(i).ok()) else {
        return Ok(None);
    };
    let sim = borrow_state(state)?;
    let mut rows: Vec<_> = who_rows(&sim).collect();
    if let Some(sort) = sim.who_routing.sort.as_ref() {
        rows.sort_by(|a, b| who_sort_key(a, &sort.key).cmp(&who_sort_key(b, &sort.key)));
        if !sort.ascending {
            rows.reverse();
        }
    }
    Ok(rows.get(zero_based).copied())
}

fn who_rows(sim: &crate::lua_api::SimState) -> impl Iterator<Item = &'static FriendListRow> {
    use crate::client_profile::{ACTIVE, ClientProfile};
    let query = matches!(
        ACTIVE,
        ClientProfile::Retail
            | ClientProfile::Ptr
            | ClientProfile::WowForever
            | ClientProfile::Wrath
    )
    .then(|| {
        sim.who_routing
            .ui_query
            .as_deref()
            .unwrap_or("")
            .trim()
            .to_lowercase()
    });
    FRIEND_LIST_ROWS.iter().filter(move |row| {
        !sim.who_routing.excluded_classes.contains(&row.class_id)
            && !sim.who_routing.excluded_races.contains(&row.race_id)
            && query
                .as_deref()
                .is_none_or(|query| matches_who_query(row, query))
    })
}

fn matches_who_query(row: &FriendListRow, query: &str) -> bool {
    use crate::c_api::who_routing::{matches_local_row, matches_retail_typed_filter};
    if crate::client_profile::ACTIVE.uses_retail_model() {
        if let Some(matched) =
            matches_retail_typed_filter(row.class_name, row.race_str, row.level, query)
        {
            return matched;
        }
    }
    matches_local_row(row.name, row.area, row.level, query)
}

/// Sort keys of the Who list consumers (`WhoList.lua:9-11`, `FriendsFrame`
/// column `sortType`s). INFERRED: an unknown key keeps the response order.
fn who_sort_key(row: &FriendListRow, key: &str) -> (i32, &'static str) {
    match key {
        "name" => (0, row.name),
        "level" => (row.level, ""),
        "class" => (0, row.class_name),
        "zone" => (0, row.area),
        "guild" => (0, row.full_guild_name),
        "race" => (0, row.race_str),
        _ => (0, ""),
    }
}

fn social_friend_by_display_index(
    state: &mut LuaState,
    index: i32,
) -> LuaResult<Option<SocialFriend>> {
    let Some(zero_based) = usize::try_from(index - 1).ok() else {
        return Ok(None);
    };
    let friends = friends_in_display_order(&borrow_state(state)?.social_friends);
    Ok(friends.get(zero_based).cloned())
}

fn build_who_info_table(state: &mut LuaState, row: &FriendListRow) -> Val {
    let table = create_table(state);
    let full_name = create_string(state, row.name);
    let name = create_string(state, row.name);
    let class_str = create_string(state, row.class_name);
    let filename = create_string(state, &row.class_name.to_uppercase());
    let area = create_string(state, row.area);
    let race_str = create_string(state, row.race_str);
    let full_guild_name = create_string(state, row.full_guild_name);
    table_set_static(state, table, "fullName", full_name);
    table_set_static(state, table, "name", name);
    table_set_static(state, table, "level", Val::Num(row.level as f64));
    table_set_static(state, table, "classStr", class_str);
    table_set_static(state, table, "filename", filename);
    table_set_static(state, table, "area", area);
    table_set_static(state, table, "raceStr", race_str);
    table_set_static(state, table, "gender", Val::Num(row.gender as f64));
    table_set_static(state, table, "fullGuildName", full_guild_name);
    table
}
