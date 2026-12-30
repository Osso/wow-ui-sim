//! Which followers of the player help on a mission.

use super::chance::{counters_mechanic, weight_at};
use super::party::{Party, with_party};
use super::party_reads::push_json;
use crate::c_api::c_garrison_followers::abilities::{
    counters, effects_of, is_specialization, is_trait,
};
use crate::c_api::c_garrison_followers::identity::{id_argument, id_text, owned};
use crate::c_api::c_garrison_followers::model::{OwnedFollower, ability};
use crate::c_api::c_garrison_followers::reads::owned_of_type;
use crate::lua_bridge::FromStack;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, RustFn, Val};
use serde_json::{Map, Value, json};

pub(super) const CALLS: &[(&str, RustFn)] = &[
    ("GetBuffedFollowersForMission", |state| {
        let one_per_ability = Option::<bool>::from_stack(state, 2)?.unwrap_or(false);
        with_party(state, |state, party| {
            rows_by_follower(state, party, |follower| {
                counter_rows(party, follower, one_per_ability)
            })
        })
    }),
    ("GetFollowersTraitsForMission", |state| {
        with_party(state, |state, party| {
            rows_by_follower(state, party, |follower| trait_rows(party, follower))
        })
    }),
    // No follower ability of the rows is a spell that the player casts on a mission.
    ("GetFollowersSpellsForMission", |state| {
        with_party(state, |state, party| {
            rows_by_follower(state, party, |_| Vec::new())
        })
    }),
    ("IsMechanicFullyCountered", is_fully_countered),
];

/// Pushes the rows of each owned follower by its ID text. A follower without a row is left out.
fn rows_by_follower(
    state: &mut LuaState,
    party: &Party,
    rows: impl Fn(&OwnedFollower) -> Vec<Value>,
) -> LuaResult<u32> {
    let followers = owned_of_type(state, party.mission.follower_type_id)?;
    let rows = followers
        .iter()
        .map(|(_, follower)| (id_text(follower.db_id), rows(follower)))
        .filter(|(_, rows)| !rows.is_empty())
        .map(|(id, rows)| (id, Value::Array(rows)));
    let table = Value::Object(rows.collect::<Map<_, _>>());
    push_json(state, &table);
    Ok(1)
}

/// The abilities that counter an enemy of the mission. INFERRED: a page that shows abilities in
/// place of mechanics gets one row for an ability, any other page one for each mechanic.
fn counter_rows(party: &Party, follower: &OwnedFollower, one_per_ability: bool) -> Vec<Value> {
    let mut rows = Vec::new();
    for &id in &follower.abilities {
        let Some(ability) = ability(id) else {
            continue;
        };
        let useful = counters(id).filter(|(effect, _)| party.has_mechanic(effect.mechanic_id));
        let limit = if one_per_ability { 1 } else { usize::MAX };
        rows.extend(useful.take(limit).map(|(effect, mechanic)| {
            json!({
                "name": ability.name,
                "description": ability.description,
                "icon": ability.icon,
                "counterName": mechanic.name,
                "counterID": effect.mechanic_id,
                "counterIcon": mechanic.icon,
                "factor": effect.base_weight,
                "isSpecialization": is_specialization(ability),
            })
        }));
    }
    rows
}

/// The traits that change this mission.
fn trait_rows(party: &Party, follower: &OwnedFollower) -> Vec<Value> {
    let abilities = follower.abilities.iter().copied();
    let traits = abilities.filter(|id| ability(*id).is_some_and(is_trait));
    traits
        .filter(|id| effects_of(*id).any(|effect| party.applies(effect)))
        .map(|id| json!({ "traitID": id }))
        .collect()
}

/// `IsMechanicFullyCountered(missionID, followerID, mechanicTypeID, abilityID)`. INFERRED: the
/// ability at the bias of the follower weighs as much as the mechanic.
fn is_fully_countered(state: &mut LuaState) -> LuaResult<u32> {
    let follower = id_argument(state, 2)?;
    let (mechanic_type, ability_id) = <(u32, u32)>::from_stack(state, 3)?;
    if mechanic_type == 0 || ability_id == 0 {
        return Ok(0);
    }
    with_party(state, |state, party| {
        let Some((of, own)) = owned(state, follower)? else {
            return Ok(0);
        };
        let bias = party.bias(of, &own).value();
        let weight: f64 = effects_of(ability_id)
            .filter(|effect| counters_mechanic(effect, mechanic_type))
            .map(|effect| weight_at(effect, bias))
            .sum();
        let of_type = party
            .mechanics()
            .filter(|mechanic| mechanic.mechanic_type == mechanic_type);
        let wanted = of_type.map(|mechanic| mechanic.factor).fold(0.0, f64::max);
        state.push(Val::Bool(weight > 0.0 && weight >= wanted));
        Ok(1)
    })
}
