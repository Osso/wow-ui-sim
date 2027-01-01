//! What the party of a mission changes: chance, time, cost and buffs.

use super::chance::{Bias, Outcome, TROOPS_DIE, TROOPS_RECOVER};
use super::encounters::encounters;
use super::party::{Party, with_party};
use crate::c_api::c_garrison_followers::identity::{id_argument, id_text, owned};
use crate::c_api::garrison_values::{duration_text, push_number, push_optional_text};
use crate::c_api::helpers::allocate_lua_value_from_json;
use crate::lua_api::methods::{borrow_state, create_table, table_set_num};
use crate::lua_bridge::FromStack;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, RustFn, Val};
use serde_json::{Value, json};
use std::collections::BTreeMap;

/// The key of the gold multiplier among the currency multipliers.
const GOLD: u32 = 0;

pub(super) const CALLS: &[(&str, RustFn)] = &[
    ("GetMissionSuccessChance", success_chance),
    ("GetPartyMissionInfo", |state| {
        with_party(state, party_mission_info)
    }),
    ("GetPartyBuffs", |state| {
        with_party(state, |state, party| {
            let buffs = buff_list(&party.outcome());
            push_json(state, &buffs);
            state.push(Val::Bool(party.environment_is_countered()));
            Ok(2)
        })
    }),
    ("GetPartyMentorLevels", |state| {
        with_party(state, |state, party| {
            let (level, item_level) = party.mentor_levels();
            push_number(state, level);
            push_number(state, item_level);
            Ok(2)
        })
    }),
    ("GetMissionCost", |state| {
        with_party(state, |state, party| {
            push_number(state, party.row.cost);
            push_number(state, party.outcome().cost);
            Ok(2)
        })
    }),
    ("GetMissionTimes", |state| with_party(state, mission_times)),
    ("GetNumFollowersOnMission", follower_count),
    ("CanOpenMissionChest", can_open_chest),
    ("AreMissionFollowerRequirementsMet", |state| {
        with_party(state, |state, party| {
            state.push(Val::Bool(party.has_required_followers()));
            Ok(1)
        })
    }),
    ("GetFollowerBiasForMission", |state| {
        with_bias(state, |bias| bias.value())
    }),
    ("GetFollowerUnderBiasReason", |state| {
        with_bias(state, |bias| f64::from(bias.reason()))
    }),
    ("GetMissionDisplayIDs", |state| {
        with_party(state, display_ids)
    }),
    ("GetMissionUncounteredMechanics", |state| {
        with_party(state, uncountered_mechanics)
    }),
];

pub(super) fn push_json(state: &mut LuaState, value: &Value) {
    let value = allocate_lua_value_from_json(state, value);
    state.push(value);
}

impl Party {
    pub fn environment_is_countered(&self) -> bool {
        let environment = self.row.environment_mechanic_type;
        environment != 0 && self.counter_weight(environment) > 0.0
    }

    /// The chance of the start, or the one of the party now.
    pub fn success_chance(&self) -> u32 {
        let stored = self.mission.success_chance;
        stored.unwrap_or_else(|| self.outcome().chance)
    }
}

fn success_chance(state: &mut LuaState) -> LuaResult<u32> {
    let id = u32::from_stack(state, 1)?;
    let chance = Party::find(state, id)?.map_or(0, |party| party.success_chance());
    push_number(state, chance);
    Ok(1)
}

fn party_mission_info(state: &mut LuaState, party: &Party) -> LuaResult<u32> {
    let outcome = party.outcome();
    push_optional_text(state, Some(&duration_text(outcome.seconds)));
    push_number(state, outcome.seconds as f64);
    state.push(Val::Bool(is_faster(party, &outcome)));
    push_number(state, party.success_chance());
    push_json(state, &buff_list(&outcome));
    push_json(state, &mission_effects(party, &outcome));
    push_number(state, outcome.xp_bonus);
    push_multipliers(state, &outcome.currency_multipliers);
    push_number(
        state,
        *outcome.currency_multipliers.get(&GOLD).unwrap_or(&1.0),
    );
    Ok(9)
}

fn is_faster(party: &Party, outcome: &Outcome) -> bool {
    outcome.seconds < i64::from(party.row.duration_seconds)
}

/// The ID text of the follower and the ability, one after the other, as the stock mission page
/// reads them.
fn buff_list(outcome: &Outcome) -> Value {
    let pairs = outcome.buffs.iter();
    pairs
        .flat_map(|(follower, ability)| [json!(id_text(*follower)), json!(ability)])
        .collect()
}

fn mission_effects(party: &Party, outcome: &Outcome) -> Value {
    json!({
        "environmentMechanicCountered": party.environment_is_countered(),
        "hasBonusLootNegativeEffect": outcome.loses_bonus_loot(),
        "hasSuccessChanceNegativeEffect": outcome.lowers_chance(),
        "hasMissionTimeNegativeEffect": outcome.seconds > i64::from(party.row.duration_seconds),
        "hasKillTroopsEffect": outcome.has(TROOPS_DIE),
        "hasRessurectTroopsEffect": outcome.has(TROOPS_RECOVER),
    })
}

fn push_multipliers(state: &mut LuaState, multipliers: &BTreeMap<u32, f64>) {
    let list = create_table(state);
    let Val::Table(table) = list else {
        unreachable!("create_table returns a table")
    };
    for (currency, multiplier) in multipliers
        .iter()
        .filter(|(currency, _)| **currency != GOLD)
    {
        table_set_num(state, table, f64::from(*currency), Val::Num(*multiplier));
    }
    state.push(list);
}

/// INFERRED: the whole time, the travel time (the rows have none) and the time of the row.
fn mission_times(state: &mut LuaState, party: &Party) -> LuaResult<u32> {
    let outcome = party.outcome();
    push_optional_text(state, Some(&duration_text(outcome.seconds)));
    push_number(state, outcome.seconds as f64);
    state.push(Val::Bool(is_faster(party, &outcome)));
    push_optional_text(state, Some(&duration_text(0)));
    push_number(state, 0u32);
    state.push(Val::Bool(false));
    let base = i64::from(party.row.duration_seconds);
    push_optional_text(state, Some(&duration_text(base)));
    Ok(7)
}

fn follower_count(state: &mut LuaState) -> LuaResult<u32> {
    let id = u32::from_stack(state, 1)?;
    let count = {
        let sim = borrow_state(state)?;
        if sim.garrison_mission_lists.mission(id).is_none() {
            return Ok(0);
        }
        sim.garrison_followers.on_mission(id).count()
    };
    push_number(state, count as u32);
    Ok(1)
}

fn can_open_chest(state: &mut LuaState) -> LuaResult<u32> {
    let id = u32::from_stack(state, 1)?;
    let mission = borrow_state(state)?
        .garrison_mission_lists
        .mission(id)
        .cloned();
    let Some(mission) = mission else {
        return Ok(0);
    };
    state.push(Val::Bool(mission.completed));
    Ok(1)
}

fn with_bias(state: &mut LuaState, value: impl FnOnce(Bias) -> f64) -> LuaResult<u32> {
    let follower = id_argument(state, 2)?;
    with_party(state, |state, party| {
        let found = owned(state, follower)?;
        let Some((of, own)) = found else {
            return Ok(0);
        };
        push_number(state, value(party.bias(of, &own)));
        Ok(1)
    })
}

/// A list of displays for each follower and one number for each enemy, as the stock page reads
/// them. The rows name no enemy display.
fn display_ids(state: &mut LuaState, party: &Party) -> LuaResult<u32> {
    let followers = party.followers.iter();
    let followers: Value = followers
        .map(|(of, _)| json!([{ "id": of.side.display_id }]))
        .collect();
    let enemies = encounters(party.mission.mission_id);
    let enemies: Value = enemies.iter().map(|_| json!(0)).collect();
    push_json(state, &followers);
    push_json(state, &enemies);
    Ok(2)
}

/// INFERRED: for each encounter the mechanic types that no follower counters.
fn uncountered_mechanics(state: &mut LuaState, party: &Party) -> LuaResult<u32> {
    let encounters = encounters(party.mission.mission_id).into_iter();
    let open: Value = encounters
        .map(|encounter| {
            let mechanics = encounter.mechanics();
            let open = mechanics.filter(|mechanic| !party.is_countered(mechanic));
            open.map(|mechanic| json!(mechanic.mechanic_type))
                .collect::<Value>()
        })
        .collect();
    push_json(state, &open);
    Ok(1)
}
