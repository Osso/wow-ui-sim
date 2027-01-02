//! Single values of followers.

use super::abilities::counters;
use super::identity::{
    FollowerKey, Selected, id_argument, id_text, owned, required_owned, row, select,
};
use super::info::{is_on_started_mission, owned_info, status_text};
use super::model::{FollowerRow, OwnedFollower, ability};
use crate::c_api::garrison_catalogue;
use crate::c_api::garrison_values::{duration_text, nonzero, push_number, push_optional_text};
use crate::c_api::helpers::set_table_array;
use crate::lua_api::methods::{borrow_state, create_table};
use crate::lua_bridge::{FromStack, stack_val};
use crate::server_time::server_time_seconds;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, RustFn, Val, runtime_error};
use sim_base::lua_api::globals::real::usage_errors::usage_error;
use sim_data::garrison_followers::{FollowerType, SetItem};

/// VERIFIED (answer 523-A), in copper.
pub(super) const ACTIVATION_COST: u64 = 2_500_000;
/// VERIFIED (answer 523-A).
const DAILY_ACTIVATIONS: u32 = 1;
const SECONDS_PER_DAY: i64 = 86_400;
const WEAPON_SLOT: u32 = 0;
const ARMOR_SLOT: u32 = 1;

pub(super) const CALLS: &[(&str, RustFn)] = &[
    ("GetFollowerActivationCost", |state| {
        push_number(state, ACTIVATION_COST as f64);
        Ok(1)
    }),
    ("GetNumFollowerDailyActivations", |state| {
        push_number(state, DAILY_ACTIVATIONS);
        Ok(1)
    }),
    ("GetFollowerLevel", |state| {
        owned_number(state, |_, own| own.level)
    }),
    ("GetFollowerXP", |state| {
        owned_number(state, |_, own| own.xp)
    }),
    ("GetFollowerQuality", |state| {
        owned_number(state, |_, own| own.quality)
    }),
    ("GetFollowerItemLevelAverage", |state| {
        owned_number(state, |_, own| own.item_level())
    }),
    ("GetFollowerLevelXP", |state| {
        owned_number(state, |of, own| of.xp_to_next(own.level, own.quality))
    }),
    ("GetFollowerPortraitIconID", |state| {
        owned_number(state, |of, _| of.side.icon)
    }),
    ("GetFollowerClassSpec", |state| {
        owned_number(state, |of, _| of.side.class_spec_id)
    }),
    ("GetFollowerDisplayID", |state| {
        owned_number(state, |of, _| of.side.display_id)
    }),
    ("GetFollowerPortraitIconIDByID", |state| {
        row_number(state, |of| of.side.icon)
    }),
    ("GetFollowerClassSpecByID", |state| {
        row_number(state, |of| of.side.class_spec_id)
    }),
    ("GetFollowerTypeByID", |state| {
        row_number(state, |of| of.row.follower_type)
    }),
    ("GetFollowerNameByID", |state| {
        row_text(state, |of| Some(of.name()))
    }),
    ("GetFollowerSourceTextByID", |state| {
        row_text(state, |of| {
            Some(of.side.source_text.as_str()).filter(|text| !text.is_empty())
        })
    }),
    ("GetFollowerClassSpecName", |state| {
        row_text(state, |of| Some(of.class_name().unwrap_or_default()))
    }),
    ("GetFollowerClassSpecAtlas", class_spec_atlas),
    ("GetFollowerName", |state| {
        let (of, follower) = required_owned(state)?;
        push_optional_text(state, Some(&follower.name(of)));
        Ok(1)
    }),
    ("GetFollowerStatus", |state| {
        let (_, follower) = required_owned(state)?;
        let status = status_text(state, &follower)?;
        push_optional_text(state, status);
        Ok(1)
    }),
    ("GetFollowerIsTroop", is_troop),
    ("IsFollowerCollected", is_collected),
    ("SearchForFollower", search),
    ("GetFollowerItems", items),
    ("GetFollowerModelItems", model_items),
    ("GetFollowerZoneSupportAbilities", |state| {
        // INFERRED: the published rows name no zone ability, so no follower has one.
        FollowerKey::from_stack(state, 1).map(|_| 0)
    }),
    ("GetFollowerMissionTimeLeft", |state| {
        let Some(left) = mission_time_left(state)? else {
            return Ok(0);
        };
        push_optional_text(state, Some(&duration_text(left)));
        Ok(1)
    }),
    ("GetFollowerMissionTimeLeftSeconds", |state| {
        let Some(left) = mission_time_left(state)? else {
            return Ok(0);
        };
        push_number(state, left as f64);
        Ok(1)
    }),
    ("IsFollowerOnCompletedMission", is_on_completed_mission),
    ("GetFollowerSoftCap", |state| {
        let cap = follower_type(state)?.map_or(0, |(_, row)| row.soft_cap);
        push_number(state, cap);
        Ok(1)
    }),
    ("IsAboveFollowerSoftCap", is_above_soft_cap),
    ("GetNumActiveFollowers", |state| {
        let count = active_followers(state, u32::from_stack(state, 1)?)?.len();
        push_number(state, count as u32);
        Ok(1)
    }),
    ("GetNumFollowersForMechanic", followers_for_mechanic),
    ("GetNumFollowerActivationsRemaining", |state| {
        let garrison_type = u32::from_stack(state, 1)?;
        if !garrison_catalogue::is_garrison_type(garrison_type) {
            return Ok(0);
        }
        let left = activations_left(state, garrison_type)?;
        push_number(state, left);
        Ok(1)
    }),
    ("GetFollowerInfoForBuilding", info_for_building),
    ("GetPossibleFollowersForBuilding", possible_for_building),
];

fn owned_number(
    state: &mut LuaState,
    value: fn(FollowerRow, &OwnedFollower) -> u32,
) -> LuaResult<u32> {
    let (of, follower) = required_owned(state)?;
    push_number(state, value(of, &follower));
    Ok(1)
}

fn row_number(state: &mut LuaState, value: fn(FollowerRow) -> u32) -> LuaResult<u32> {
    let id = u32::from_stack(state, 1)?;
    let Some(of) = row(state, id)? else {
        return Ok(0);
    };
    push_number(state, value(of));
    Ok(1)
}

fn row_text(
    state: &mut LuaState,
    value: fn(&FollowerRow) -> Option<&'static str>,
) -> LuaResult<u32> {
    let id = u32::from_stack(state, 1)?;
    let Some(of) = row(state, id)? else {
        return Ok(0);
    };
    push_optional_text(state, value(&of));
    Ok(1)
}

/// INFERRED: the fallback text of a class without an atlas is empty.
fn class_spec_atlas(state: &mut LuaState) -> LuaResult<u32> {
    let id = u32::from_stack(state, 1)?;
    let class = garrison_catalogue::followers().and_then(|rows| rows.class_specs.get(&id));
    push_optional_text(state, Some(class.map_or("", |class| &class.atlas)));
    Ok(1)
}

fn is_troop(state: &mut LuaState) -> LuaResult<u32> {
    let key = FollowerKey::from_stack(state, 1)?;
    let Some(selected) = select(state, key)? else {
        return Ok(0);
    };
    state.push(Val::Bool(selected.row().is_troop()));
    Ok(1)
}

fn is_collected(state: &mut LuaState) -> LuaResult<u32> {
    let id = u32::from_stack(state, 1)?;
    let collected = {
        let sim = borrow_state(state)?;
        let mut owned = sim.garrison_followers.owned.iter();
        owned.any(|follower| follower.follower_id == id)
    };
    state.push(Val::Bool(collected));
    Ok(1)
}

/// INFERRED from the search box of the follower list: the name, the class, and the names of the
/// abilities and of the mechanics that they counter, in any letter case.
fn search(state: &mut LuaState) -> LuaResult<u32> {
    let key = FollowerKey::from_stack(state, 1)?;
    let wanted = text_or_number(state, 2)?.to_lowercase();
    let found = select(state, key)?.is_some_and(|selected| {
        let mut texts = searched_texts(&selected);
        texts.any(|text| text.to_lowercase().contains(&wanted))
    });
    state.push(Val::Bool(found));
    Ok(1)
}

fn searched_texts(selected: &Selected) -> impl Iterator<Item = String> {
    let of = selected.row();
    let name = match selected {
        Selected::Row(of) => of.name().to_owned(),
        Selected::Owned(of, follower) => follower.name(*of),
    };
    let abilities = selected.abilities().iter();
    let ability_texts = abilities.flat_map(|&id| {
        let own = ability(id).map(|row| row.name.clone());
        own.into_iter()
            .chain(counters(id).map(|(_, mechanic)| mechanic.name.clone()))
    });
    [name, of.class_name().unwrap_or_default().to_owned()]
        .into_iter()
        .chain(ability_texts)
}

/// Lua text; a number counts as its text.
pub(super) fn text_or_number(state: &LuaState, index: i32) -> LuaResult<String> {
    match stack_val(state, index) {
        Val::Num(number) => Ok(number.to_string()),
        _ => String::from_stack(state, index),
    }
}

// The items.

/// INFERRED: the item of the highest step that the item level of the slot reaches.
fn slot_item(set_id: u32, slot: u32, item_level: u32) -> u32 {
    let rows = garrison_catalogue::followers().map(|rows| rows.set_items.iter());
    let reached = |row: &&SetItem| {
        (row.set_id, row.slot) == (set_id, slot) && row.min_item_level <= item_level
    };
    let best = rows
        .into_iter()
        .flatten()
        .filter(reached)
        .max_by_key(|row| row.min_item_level);
    best.map_or(0, |row| row.item_id)
}

/// INFERRED: the set of the follower wins over the one of its class.
fn item_set(of: FollowerRow) -> u32 {
    let of_class = || of.class_spec().map_or(0, |class| class.item_set_id);
    nonzero(of.side.item_set_id).unwrap_or_else(of_class)
}

/// Weapon item, its level, armor item, its level (the order in which the stock tab reads them).
fn items(state: &mut LuaState) -> LuaResult<u32> {
    let Some((of, follower)) = owned(state, id_argument(state, 1)?)? else {
        return Ok(0);
    };
    for (slot, level) in slot_levels(&follower) {
        push_number(state, slot_item(item_set(of), slot, level));
        push_number(state, level);
    }
    Ok(4)
}

fn slot_levels(follower: &OwnedFollower) -> [(u32, u32); 2] {
    [
        (WEAPON_SLOT, follower.weapon_item_level),
        (ARMOR_SLOT, follower.armor_item_level),
    ]
}

/// INFERRED: the items that the model wears, which are the ones of `GetFollowerItems`.
fn model_items(state: &mut LuaState) -> LuaResult<u32> {
    let Some((of, follower)) = owned(state, id_argument(state, 1)?)? else {
        return Ok(0);
    };
    let list = create_table(state);
    let worn = slot_levels(&follower).map(|(slot, level)| slot_item(item_set(of), slot, level));
    let worn = worn.into_iter().filter(|id| *id != 0);
    for (index, id) in worn.enumerate() {
        set_table_array(state, list, index as i64 + 1, Val::Num(f64::from(id)));
    }
    state.push(list);
    Ok(1)
}

// The mission of a follower.

/// The seconds until its started mission ends; `None` for a follower that is on no mission.
fn mission_time_left(state: &LuaState) -> LuaResult<Option<i64>> {
    let Some((_, follower)) = owned(state, id_argument(state, 1)?)? else {
        return Ok(None);
    };
    if !is_on_started_mission(state, &follower)? {
        return Ok(None);
    }
    let sim = borrow_state(state)?;
    let mission = follower
        .mission
        .and_then(|place| sim.garrison_mission_lists.mission(place.mission_id));
    Ok(mission.map(|mission| mission.seconds_left(server_time_seconds() as i64)))
}

/// `false` for a catalogue follower and for an unknown one.
fn is_on_completed_mission(state: &mut LuaState) -> LuaResult<u32> {
    let completed = match FollowerKey::from_stack(state, 1)? {
        FollowerKey::Row(_) => false,
        FollowerKey::Owned(_) => mission_time_left(state)? == Some(0),
    };
    state.push(Val::Bool(completed));
    Ok(1)
}

// Counts of a follower type.

/// VERIFIED (answer 523-A): the low byte of argument 1 selects the row.
pub(super) fn follower_type(state: &LuaState) -> LuaResult<Option<(u32, &'static FollowerType)>> {
    let id = u32::from_stack(state, 1)? & 0xff;
    let rows = garrison_catalogue::followers();
    Ok(rows.and_then(|rows| Some((id, rows.follower_types.get(&id)?))))
}

/// INFERRED from the stock follower count: neither inactive followers nor troops count.
fn active_followers(state: &LuaState, follower_type: u32) -> LuaResult<Vec<OwnedFollower>> {
    let of_type = owned_of_type(state, follower_type)?.into_iter();
    let active = of_type.filter(|(of, follower)| !follower.is_inactive && !of.is_troop());
    Ok(active.map(|(_, follower)| follower).collect())
}

pub(in crate::c_api) fn owned_of_type(
    state: &LuaState,
    follower_type: u32,
) -> LuaResult<Vec<(FollowerRow, OwnedFollower)>> {
    let horde = super::identity::player_is_horde(state)?;
    let sim = borrow_state(state)?;
    let owned = sim.garrison_followers.owned.iter();
    let known = owned.filter_map(|follower| {
        let of = FollowerRow::find(follower.follower_id, horde)?;
        (of.row.follower_type == follower_type).then(|| (of, follower.clone()))
    });
    Ok(known.collect())
}

fn is_above_soft_cap(state: &mut LuaState) -> LuaResult<u32> {
    let Some((id, row)) = follower_type(state)? else {
        return Ok(0);
    };
    let count = active_followers(state, id)?.len();
    state.push(Val::Bool(count > row.soft_cap as usize));
    Ok(1)
}

/// INFERRED: the active followers with an ability that counters the mechanic.
fn followers_for_mechanic(state: &mut LuaState) -> LuaResult<u32> {
    let Some((id, _)) = follower_type(state)? else {
        let usage = "Usage: C_Garrison.GetNumFollowersForMechanic(followerType, mechanicID)";
        return Err(usage_error(state, 1, usage));
    };
    let followers = active_followers(state, id)?;
    let mechanic = u32::from_stack(state, 2)?;
    let counters_it = |id: &u32| counters(*id).any(|(effect, _)| effect.mechanic_id == mechanic);
    let count = followers
        .iter()
        .filter(|follower| follower.abilities.iter().any(counters_it))
        .count();
    push_number(state, count as u32);
    Ok(1)
}

/// INFERRED: the count starts again with each day of the server time.
pub(super) fn activations_left(state: &LuaState, garrison_type: u32) -> LuaResult<u32> {
    let sim = borrow_state(state)?;
    let last = sim.garrison_followers.activation_days.get(&garrison_type);
    let used = last == Some(&today());
    Ok(DAILY_ACTIVATIONS - u32::from(used))
}

pub(super) fn today() -> i64 {
    server_time_seconds() as i64 / SECONDS_PER_DAY
}

// The follower of a building.

fn info_for_building(state: &mut LuaState) -> LuaResult<u32> {
    let plot = u32::from_stack(state, 1)?;
    let working = {
        let sim = borrow_state(state)?;
        let mut owned = sim.garrison_followers.owned.iter();
        owned
            .find(|follower| follower.plot_id == Some(plot))
            .map(|follower| follower.db_id)
    };
    let Some((of, follower)) = working.map_or(Ok(None), |id| owned(state, id))? else {
        return Ok(0);
    };
    let status = status_text(state, &follower)?;
    push_optional_text(state, Some(&follower.name(of)));
    push_number(state, follower.level);
    push_number(state, follower.quality);
    push_optional_text(state, Some(&id_text(follower.db_id)));
    push_optional_text(state, Some(&id_text(u64::from(of.id))));
    push_optional_text(state, status);
    push_number(state, of.side.icon);
    Ok(7)
}

fn possible_for_building(state: &mut LuaState) -> LuaResult<u32> {
    let Some((id, _)) = follower_type(state)? else {
        return Err(runtime_error("Unknown follower type"));
    };
    let plot = u32::from_stack(state, 2)?;
    let wanted = building_ability(state, plot)?;
    let fitting: Vec<_> = owned_of_type(state, id)?
        .into_iter()
        .filter(|(_, follower)| wanted.is_some_and(|id| follower.abilities.contains(&id)))
        .collect();
    let list = create_table(state);
    for (index, (of, follower)) in fitting.iter().enumerate() {
        let info = owned_info(state, *of, follower)?;
        set_table_array(state, list, index as i64 + 1, info);
    }
    state.push(list);
    Ok(1)
}

/// INFERRED: the ability that the row of the building names lets a follower work in it.
pub(super) fn building_ability(state: &LuaState, plot: u32) -> LuaResult<Option<u32>> {
    let building = borrow_state(state)?
        .garrison_landing_page
        .building_on_plot(plot);
    let row = building.and_then(garrison_catalogue::building);
    Ok(row.and_then(|row| nonzero(row.ability_id)))
}
