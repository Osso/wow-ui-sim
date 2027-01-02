//! The abilities and traits of followers.

use super::identity::{FollowerKey, Selected, required_owned, row, select};
use super::model::ability;
use crate::c_api::garrison_catalogue;
use crate::c_api::garrison_values::{
    nonzero, push_number, push_optional_number, push_optional_text,
};
use crate::c_api::helpers::set_table_array;
use crate::lua_api::methods::{create_string, create_table, table_set_num, table_set_static};
use crate::lua_bridge::FromStack;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, RustFn, Val, runtime_error};
use sim_data::garrison_followers::{Ability, AbilityEffect, Mechanic};

const TRAIT: u32 = 1 << 0;
const TEMPORARY: u32 = 1 << 6;
const SPECIALIZATION: u32 = 1 << 9;
const EMPTY_SLOT: u32 = 1 << 10;
/// INFERRED from the rows: the effect with this action counters its mechanic.
pub(in crate::c_api) const COUNTER: u32 = 0;

pub(super) const CALLS: &[(&str, RustFn)] = &[
    ("GetFollowerAbilities", follower_abilities),
    ("GetFollowerAbilityInfo", ability_info),
    ("GetFollowerAbilityName", |state| {
        let ability = required_ability(state)?.1;
        push_optional_text(state, Some(&ability.name));
        Ok(1)
    }),
    ("GetFollowerAbilityDescription", |state| {
        let ability = required_ability(state)?.1;
        push_optional_text(state, Some(&ability.description));
        Ok(1)
    }),
    ("GetFollowerAbilityIcon", |state| {
        let ability = required_ability(state)?.1;
        push_optional_number(state, nonzero(ability.icon));
        Ok(1)
    }),
    ("GetFollowerAbilityIsTrait", |state| {
        let ability = required_ability(state)?.1;
        state.push(Val::Bool(ability.flags & TRAIT != 0));
        Ok(1)
    }),
    ("GetFollowerAbilityCounterMechanicInfo", counter_mechanic),
    ("GetFollowerAbilityAtIndex", |state| {
        at_index(state, is_plain)
    }),
    ("GetFollowerTraitAtIndex", |state| at_index(state, is_trait)),
    ("GetFollowerSpecializationAtIndex", |state| {
        at_index(state, is_specialization)
    }),
    ("GetFollowerAbilityAtIndexByID", |state| {
        at_index_by_id(state, is_plain)
    }),
    ("GetFollowerTraitAtIndexByID", |state| {
        at_index_by_id(state, is_trait)
    }),
    ("GetFollowerRecentlyGainedAbilityIDs", |state| {
        recently_gained(state, false)
    }),
    ("GetFollowerRecentlyGainedTraitIDs", |state| {
        recently_gained(state, true)
    }),
];

pub(in crate::c_api) fn is_trait(ability: &Ability) -> bool {
    ability.flags & TRAIT != 0
}

pub(in crate::c_api) fn is_specialization(ability: &Ability) -> bool {
    ability.flags & SPECIALIZATION != 0
}

pub(in crate::c_api) fn is_temporary(ability: &Ability) -> bool {
    ability.flags & TEMPORARY != 0
}

fn is_plain(ability: &Ability) -> bool {
    ability.flags & (TRAIT | SPECIALIZATION) == 0
}

/// Argument 1 as the ID of an ability, which must exist.
fn required_ability(state: &LuaState) -> LuaResult<(u32, &'static Ability)> {
    let id = u32::from_stack(state, 1)?;
    let ability = ability(id).ok_or_else(|| runtime_error("Invalid garrAbilityID"))?;
    Ok((id, ability))
}

pub(in crate::c_api) fn effects_of(
    ability_id: u32,
) -> impl Iterator<Item = &'static AbilityEffect> {
    let rows = garrison_catalogue::followers();
    let effects = rows.into_iter().flat_map(|rows| &rows.effects);
    effects.filter(move |effect| effect.ability_id == ability_id)
}

/// The mechanics that an ability counters.
pub(in crate::c_api) fn counters(
    ability_id: u32,
) -> impl Iterator<Item = (&'static AbilityEffect, &'static Mechanic)> {
    let countering = effects_of(ability_id).filter(|effect| effect.action == COUNTER);
    countering.filter_map(|effect| Some((effect, mechanic(effect.mechanic_id)?)))
}

pub(in crate::c_api) fn mechanic(id: u32) -> Option<&'static Mechanic> {
    garrison_catalogue::followers()?.mechanics.get(&id)
}

fn ability_info(state: &mut LuaState) -> LuaResult<u32> {
    let (id, ability) = required_ability(state)?;
    let info = ability_table(state, id, ability);
    state.push(info);
    Ok(1)
}

pub(in crate::c_api) fn ability_table(
    state: &mut LuaState,
    id: u32,
    ability: &'static Ability,
) -> Val {
    let table = create_table(state);
    table_set_static(state, table, "id", Val::Num(f64::from(id)));
    for (key, text) in [
        ("name", &ability.name),
        ("description", &ability.description),
    ] {
        let text = create_string(state, text);
        table_set_static(state, table, key, text);
    }
    set_icon(state, table, ability.icon);
    for (key, flag) in [
        ("isTrait", TRAIT),
        ("isSpecialization", SPECIALIZATION),
        ("temporary", TEMPORARY),
        ("isEmptySlot", EMPTY_SLOT),
    ] {
        table_set_static(state, table, key, Val::Bool(ability.flags & flag != 0));
    }
    let categories = garrison_catalogue::followers().map(|rows| &rows.categories);
    if let Some(category) = categories.and_then(|rows| rows.get(&ability.category_id)) {
        let category = create_string(state, category);
        table_set_static(state, table, "category", category);
    }
    let counters = counter_table(state, id);
    table_set_static(state, table, "counters", counters);
    table
}

fn set_icon(state: &mut LuaState, table: Val, icon: u32) {
    if icon != 0 {
        table_set_static(state, table, "icon", Val::Num(f64::from(icon)));
    }
}

/// The counters by the ID of their mechanic, as the original mission page reads them.
fn counter_table(state: &mut LuaState, ability_id: u32) -> Val {
    let table = create_table(state);
    let Val::Table(counters_table) = table else {
        unreachable!("create_table returns a table")
    };
    for (effect, mechanic) in counters(ability_id) {
        let counter = create_table(state);
        let name = create_string(state, &mechanic.name);
        table_set_static(state, counter, "name", name);
        let description = create_string(state, &mechanic.description);
        table_set_static(state, counter, "description", description);
        set_icon(state, counter, mechanic.icon);
        table_set_static(state, counter, "factor", Val::Num(effect.base_weight));
        let key = f64::from(effect.mechanic_id);
        table_set_num(state, counters_table, key, counter);
    }
    table
}

/// INFERRED: an ability without a counter gives nothing.
fn counter_mechanic(state: &mut LuaState) -> LuaResult<u32> {
    let (id, _) = required_ability(state)?;
    let Some((effect, mechanic)) = counters(id).next() else {
        return Ok(0);
    };
    push_number(state, effect.mechanic_id);
    push_optional_text(state, Some(&mechanic.name));
    push_optional_number(state, nonzero(mechanic.icon));
    push_number(state, effect.base_weight);
    Ok(4)
}

/// An array of the ability tables; IDs without a row are left out.
pub(in crate::c_api) fn ability_list(state: &mut LuaState, ids: &[u32]) -> Val {
    let list = create_table(state);
    let known = ids.iter().filter_map(|&id| Some((id, ability(id)?)));
    for (index, (id, ability)) in known.enumerate() {
        let info = ability_table(state, id, ability);
        set_table_array(state, list, index as i64 + 1, info);
    }
    list
}

fn follower_abilities(state: &mut LuaState) -> LuaResult<u32> {
    let key = FollowerKey::from_stack(state, 1)?;
    let Some(selected) = select(state, key)? else {
        return Ok(0);
    };
    let list = ability_list(state, selected.abilities());
    state.push(list);
    Ok(1)
}

fn at_index(state: &mut LuaState, wanted: fn(&Ability) -> bool) -> LuaResult<u32> {
    let (_, follower) = required_owned(state)?;
    push_nth(state, &follower.abilities, wanted)
}

fn at_index_by_id(state: &mut LuaState, wanted: fn(&Ability) -> bool) -> LuaResult<u32> {
    let id = u32::from_stack(state, 1)?;
    match row(state, id)? {
        Some(of) => push_nth(state, &of.side.abilities, wanted),
        None => Ok(0),
    }
}

/// The ID with the one-based index of argument 2 among the wanted abilities, or 0.
fn push_nth(state: &mut LuaState, ids: &[u32], wanted: fn(&Ability) -> bool) -> LuaResult<u32> {
    let index = i32::from_stack(state, 2)?;
    let id = nth_ability(ids, index, wanted);
    push_number(state, id.unwrap_or(0));
    Ok(1)
}

fn nth_ability(ids: &[u32], index: i32, wanted: fn(&Ability) -> bool) -> Option<u32> {
    let before = usize::try_from(index).ok()?.checked_sub(1)?;
    let mut matching = ids.iter().filter(|id| ability(**id).is_some_and(wanted));
    matching.nth(before).copied()
}

/// Pairs of ability ID and server time.
fn recently_gained(state: &mut LuaState, traits: bool) -> LuaResult<u32> {
    let key = FollowerKey::from_stack(state, 1)?;
    let Some(Selected::Owned(_, follower)) = select(state, key)? else {
        return Ok(0);
    };
    let gained = follower.gained.iter();
    let wanted = gained.filter(|(id, _)| ability(*id).is_some_and(|row| is_trait(row) == traits));
    let mut results = 0;
    for &(id, time) in wanted {
        push_number(state, id);
        push_number(state, time as f64);
        results += 2;
    }
    Ok(results)
}
