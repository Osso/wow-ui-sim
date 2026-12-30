//! The recruiter of the inn: preferences, the offered followers and the choice of one.
//!
//! VERIFIED (answer 523-E): arguments, results and their order. The simulated server answers;
//! its rules are INFERRED. Contract: docs/specs/garrison-state.md.

use super::abilities::{ability_list, counters, is_trait, mechanic};
use super::identity::{player_is_horde, row};
use super::info::catalogue_info;
use super::model::{FollowerRow, OwnedFollower, ability};
use super::requests::announce_new;
use crate::c_api::c_garrison_mission_lists::clear_table;
use crate::c_api::c_player_interaction_manager::{RECRUITER_INTERACTION, clear_interaction_type};
use crate::c_api::garrison_catalogue;
use crate::c_api::garrison_values::{
    nonzero, push_number, push_optional_number, push_optional_text,
};
use crate::c_api::helpers::set_table_array;
use crate::c_api::number_argument::{NumberKind, read_usage_number};
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, create_string, create_table, table_set_static,
};
use crate::lua_api::timer_layout::defer_rust_event;
use crate::lua_bridge::{FromStack, TableBuilder, stack_val};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, RustFn, Val, runtime_error};
use sim_data::garrison_followers::Ability;
use std::collections::BTreeSet;

const GARRISON_FOLLOWER: u32 = 1;
const OFFERED: usize = 3;
/// VERIFIED: the range check allows one index more than the client has slots.
const ABILITY_INDICES: std::ops::RangeInclusive<i32> = 1..=4;

/// INFERRED flags of a trait: nobody gets it by chance, or only one faction does.
const NOT_BY_CHANCE: u32 = 1 << 1;
const HORDE_ONLY: u32 = 1 << 2;
const ALLIANCE_ONLY: u32 = 1 << 3;
const TEMPORARY: u32 = 1 << 6;

const PREFERENCES_USAGE: &str =
    "Usage: C_Garrison.SetRecruitmentPreferences(mechanicTypeID, traitID)";

pub(super) const CALLS: &[(&str, RustFn)] = &[
    ("CanGenerateRecruits", |state| {
        push_flag(state, |recruiter| recruiter.can_generate)
    }),
    ("CanSetRecruitmentPreference", |state| {
        push_flag(state, |recruiter| recruiter.can_set_preference)
    }),
    ("SetRecruitmentPreferences", set_preferences),
    ("GetRecruitmentPreferences", preferences),
    ("GetRecruiterAbilityList", preference_list),
    ("GetRecruiterAbilityCategories", trait_categories),
    ("GenerateRecruits", generate),
    ("GetAvailableRecruits", available),
    ("GetRecruitAbilities", recruit_abilities),
    ("RecruitFollower", recruit),
    ("CloseRecruitmentNPC", close),
];

/// What the server told the client when the recruiter opened.
#[derive(Clone, Debug, Default, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields, default)]
pub(super) struct Recruiter {
    can_generate: bool,
    can_set_preference: bool,
    preference: Preference,
    recruits: Vec<Recruit>,
}

/// 0 stands for no choice.
#[derive(Clone, Copy, Debug, Default, serde::Deserialize)]
#[serde(deny_unknown_fields, default)]
struct Preference {
    #[serde(rename = "mechanicTypeID")]
    mechanic: u32,
    #[serde(rename = "traitID")]
    trait_id: u32,
}

#[derive(Clone, Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Recruit {
    #[serde(rename = "garrFollowerID")]
    follower_id: u32,
    #[serde(rename = "abilityIDs")]
    abilities: Vec<u32>,
}

pub(super) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder.set_function("OpenGarrisonRecruiter", open)
}

/// `A_Admin.OpenGarrisonRecruiter([json])`. Without the argument the player can choose a
/// preference and see new recruits.
fn open(state: &mut LuaState) -> LuaResult<u32> {
    let recruiter = match Option::<String>::from_stack(state, 1)? {
        Some(input) => serde_json::from_str(&input)
            .map_err(|error| runtime_error(format!("OpenGarrisonRecruiter: {error}")))?,
        None => Recruiter {
            can_generate: true,
            can_set_preference: true,
            ..Recruiter::default()
        },
    };
    {
        let mut sim = borrow_state_mut(state)?;
        sim.garrison_followers.recruiter = recruiter;
        sim.active_player_interactions.insert(RECRUITER_INTERACTION);
    }
    let args = [Val::Num(f64::from(GARRISON_FOLLOWER))];
    dispatch_event_now(state, "GARRISON_RECRUITMENT_NPC_OPENED", &args)?;
    Ok(0)
}

fn close(state: &mut LuaState) -> LuaResult<u32> {
    clear_interaction_type(state, RECRUITER_INTERACTION)?;
    Ok(0)
}

fn push_flag(state: &mut LuaState, flag: fn(&Recruiter) -> bool) -> LuaResult<u32> {
    let value = flag(&borrow_state(state)?.garrison_followers.recruiter);
    state.push(Val::Bool(value));
    Ok(1)
}

fn is_open(state: &LuaState) -> LuaResult<bool> {
    let sim = borrow_state(state)?;
    Ok(sim
        .active_player_interactions
        .contains(&RECRUITER_INTERACTION))
}

fn preference_arguments(state: &LuaState) -> LuaResult<Preference> {
    let id = |index| read_usage_number(state, index, NumberKind::Int32, PREFERENCES_USAGE);
    Ok(Preference {
        mechanic: id(1)? as u32,
        trait_id: id(2)? as u32,
    })
}

fn set_preferences(state: &mut LuaState) -> LuaResult<u32> {
    let preference = preference_arguments(state)?;
    if is_open(state)? {
        let mut sim = borrow_state_mut(state)?;
        sim.garrison_followers.recruiter.preference = preference;
    }
    Ok(0)
}

fn preferences(state: &mut LuaState) -> LuaResult<u32> {
    let preference = borrow_state(state)?.garrison_followers.recruiter.preference;
    let of_mechanic = mechanic(preference.mechanic).map(|row| {
        (
            true,
            &row.name,
            &row.description,
            row.icon,
            preference.mechanic,
        )
    });
    let of_trait = || {
        let row = ability(preference.trait_id)?;
        Some((
            false,
            &row.name,
            &row.description,
            row.icon,
            preference.trait_id,
        ))
    };
    let Some((is_mechanic, name, description, icon, id)) = of_mechanic.or_else(of_trait) else {
        return Ok(0);
    };
    state.push(Val::Bool(is_mechanic));
    push_optional_text(state, Some(name));
    push_optional_text(state, Some(description));
    push_optional_number(state, nonzero(icon));
    push_number(state, id);
    Ok(5)
}

/// INFERRED: the mechanics that an ability of a garrison follower counters.
fn offered_mechanics() -> BTreeSet<u32> {
    let rows = garrison_catalogue::followers().into_iter();
    rows.flat_map(|rows| &rows.abilities)
        .filter(|(_, row)| row.follower_type == GARRISON_FOLLOWER && !is_trait(row))
        .flat_map(|(id, _)| counters(*id))
        .map(|(effect, _)| effect.mechanic_id)
        .collect()
}

/// INFERRED: the traits that a garrison follower of this faction can get by chance.
fn offered_traits(horde: bool) -> impl Iterator<Item = (u32, &'static Ability)> {
    let other_faction = if horde { ALLIANCE_ONLY } else { HORDE_ONLY };
    let excluded = NOT_BY_CHANCE | TEMPORARY | other_faction;
    let rows = garrison_catalogue::followers().into_iter();
    rows.flat_map(|rows| &rows.abilities)
        .filter(move |(_, row)| {
            row.follower_type == GARRISON_FOLLOWER && is_trait(row) && row.flags & excluded == 0
        })
        .map(|(id, row)| (*id, row))
}

fn category_name(row: &Ability) -> Option<&'static str> {
    let categories = &garrison_catalogue::followers()?.categories;
    categories.get(&row.category_id).map(String::as_str)
}

/// `GetRecruiterAbilityList(traits [, table])`. VERIFIED: the table of the caller is emptied and
/// filled again.
fn preference_list(state: &mut LuaState) -> LuaResult<u32> {
    let Val::Bool(traits) = stack_val(state, 1) else {
        let usage = "Usage: C_Garrison.GetRecruiterAbilityList(traits [, table])";
        return Err(runtime_error(usage));
    };
    let list = match stack_val(state, 2) {
        Val::Table(table) => {
            clear_table(state, table)?;
            Val::Table(table)
        }
        _ => create_table(state),
    };
    if traits {
        fill_traits(state, list)?;
    } else {
        fill_mechanics(state, list);
    }
    state.push(list);
    Ok(1)
}

fn fill_traits(state: &mut LuaState, list: Val) -> LuaResult<()> {
    let horde = player_is_horde(state)?;
    for (index, (id, row)) in offered_traits(horde).enumerate() {
        let entry = preference_entry(state, id, &row.name, &row.description, row.icon);
        if let Some(category) = category_name(row) {
            let category = create_string(state, category);
            table_set_static(state, entry, "category", category);
        }
        set_table_array(state, list, index as i64 + 1, entry);
    }
    Ok(())
}

fn fill_mechanics(state: &mut LuaState, list: Val) {
    let rows = offered_mechanics().into_iter();
    let rows = rows.filter_map(|id| Some((id, mechanic(id)?)));
    for (index, (id, row)) in rows.enumerate() {
        let entry = preference_entry(state, id, &row.name, &row.description, row.icon);
        set_table_array(state, list, index as i64 + 1, entry);
    }
}

fn preference_entry(
    state: &mut LuaState,
    id: u32,
    name: &str,
    description: &str,
    icon: u32,
) -> Val {
    let entry = create_table(state);
    table_set_static(state, entry, "id", Val::Num(f64::from(id)));
    let name = create_string(state, name);
    table_set_static(state, entry, "name", name);
    let description = create_string(state, description);
    table_set_static(state, entry, "description", description);
    table_set_static(state, entry, "icon", Val::Num(f64::from(icon)));
    entry
}

/// INFERRED: the names of the categories that the offered traits have.
fn trait_categories(state: &mut LuaState) -> LuaResult<u32> {
    let traits = offered_traits(player_is_horde(state)?);
    let categories: BTreeSet<_> = traits
        .filter_map(|(_, row)| Some((row.category_id, category_name(row)?)))
        .collect();
    let list = create_table(state);
    for (index, (_, name)) in categories.into_iter().enumerate() {
        let name = create_string(state, name);
        set_table_array(state, list, index as i64 + 1, name);
    }
    state.push(list);
    Ok(1)
}

/// The server answers after the call: the original window waits for the event.
fn generate(state: &mut LuaState) -> LuaResult<u32> {
    let preference = preference_arguments(state)?;
    let is_allowed = borrow_state(state)?
        .garrison_followers
        .recruiter
        .can_generate;
    if !is_open(state)? || !is_allowed {
        return Ok(0);
    }
    let recruits = new_recruits(state, preference)?;
    {
        let mut sim = borrow_state_mut(state)?;
        let recruiter = &mut sim.garrison_followers.recruiter;
        recruiter.can_generate = false;
        recruiter.recruits = recruits;
    }
    defer_rust_event(
        state,
        recruits_generated,
        "GARRISON_RECRUITMENT_FOLLOWERS_GENERATED",
    )?;
    Ok(0)
}

fn recruits_generated(state: &mut LuaState) -> LuaResult<u32> {
    dispatch_event_now(state, "GARRISON_RECRUITMENT_FOLLOWERS_GENERATED", &[])?;
    Ok(0)
}

/// INFERRED: a recruit has no other source and is no template, which has the highest quality.
/// The choice has no chance, so that a run gives the same recruits each time: those that counter
/// the wanted mechanic come first, then the others by ID.
fn new_recruits(state: &LuaState, preference: Preference) -> LuaResult<Vec<Recruit>> {
    let horde = player_is_horde(state)?;
    let sim = borrow_state(state)?;
    let owned: BTreeSet<_> = sim
        .garrison_followers
        .owned
        .iter()
        .map(|own| own.follower_id)
        .collect();
    let ids = garrison_catalogue::followers().into_iter();
    let ids = ids.flat_map(|rows| rows.followers.keys());
    let mut candidates: Vec<_> = ids
        .filter(|id| !owned.contains(id))
        .filter_map(|id| FollowerRow::find(*id, horde))
        .filter(is_recruit)
        .collect();
    candidates.sort_by_key(|of| !counters_mechanic(of, preference.mechanic));
    let offered = candidates.iter().take(OFFERED).enumerate();
    Ok(offered
        .map(|(slot, of)| Recruit {
            follower_id: of.id,
            abilities: recruit_ability_ids(of, slot, preference.trait_id, horde),
        })
        .collect())
}

fn is_recruit(of: &FollowerRow) -> bool {
    const RARE: u32 = 3;
    of.row.follower_type == GARRISON_FOLLOWER
        && of.row.quality <= RARE
        && of.side.source_text.is_empty()
        && !of.side.abilities.is_empty()
}

fn counters_mechanic(of: &FollowerRow, wanted: u32) -> bool {
    let mut countered = of.side.abilities.iter().flat_map(|id| counters(*id));
    countered.any(|(effect, _)| effect.mechanic_id == wanted)
}

/// The abilities of the row, then as many traits as the quality has: the wanted one first.
fn recruit_ability_ids(of: &FollowerRow, slot: usize, wanted: u32, horde: bool) -> Vec<u32> {
    let mut traits: Vec<_> = offered_traits(horde).map(|(id, _)| id).skip(slot).collect();
    traits.retain(|id| *id != wanted);
    if offered_traits(horde).any(|(id, _)| id == wanted) {
        traits.insert(0, wanted);
    }
    traits.truncate(of.trait_count() as usize);
    [of.side.abilities.clone(), traits].concat()
}

fn available(state: &mut LuaState) -> LuaResult<u32> {
    let horde = player_is_horde(state)?;
    let rows: Vec<_> = {
        let sim = borrow_state(state)?;
        let recruits = sim.garrison_followers.recruiter.recruits.iter();
        recruits
            .filter_map(|recruit| FollowerRow::find(recruit.follower_id, horde))
            .collect()
    };
    let list = create_table(state);
    for (index, of) in rows.into_iter().enumerate() {
        let info = catalogue_info(state, of);
        set_table_array(state, list, index as i64 + 1, info);
    }
    state.push(list);
    Ok(1)
}

/// The recruit in the slot with a one-based index.
fn recruit_at(state: &LuaState, index: i32) -> LuaResult<Option<Recruit>> {
    let sim = borrow_state(state)?;
    let recruits = &sim.garrison_followers.recruiter.recruits;
    Ok(recruits.get(index as usize - 1).cloned())
}

fn recruit_abilities(state: &mut LuaState) -> LuaResult<u32> {
    let usage = "Usage: C_Garrison.GetRecruitAbilities(index)";
    let index = read_usage_number(state, 1, NumberKind::Int32, usage)? as i32;
    if !ABILITY_INDICES.contains(&index) {
        return Err(runtime_error("index out of range"));
    }
    let Some(recruit) = recruit_at(state, index)? else {
        return Ok(0);
    };
    let list = ability_list(state, &recruit.abilities);
    state.push(list);
    Ok(1)
}

/// VERIFIED (answer 523-A): the indices 1 to 3, although the error text says something else.
fn recruit(state: &mut LuaState) -> LuaResult<u32> {
    let usage = "Usage: C_Garrison.RecruitFollower(followerIndex)";
    let index = read_usage_number(state, 1, NumberKind::Int32, usage)? as i32;
    if !(1..=OFFERED as i32).contains(&index) {
        return Err(runtime_error("0 <= followerIndex < 3"));
    }
    let Some(recruit) = recruit_at(state, index)? else {
        return Ok(0);
    };
    if !is_open(state)? {
        return Ok(0);
    }
    let Some(of) = row(state, recruit.follower_id)? else {
        return Ok(0);
    };
    let follower = {
        let mut sim = borrow_state_mut(state)?;
        sim.garrison_followers.recruiter.recruits.clear();
        let abilities = recruit.abilities;
        sim.garrison_followers
            .add(of, |own: &mut OwnedFollower| own.abilities = abilities)
    };
    announce_new(state, of, &follower)?;
    dispatch_event_now(state, "GARRISON_RECRUIT_FOLLOWER_RESULT", &[])?;
    Ok(0)
}
