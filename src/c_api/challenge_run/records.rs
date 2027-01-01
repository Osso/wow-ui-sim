//! The best times of the guild and the realm and the medal rewards of the Mists challenge maps.
//! The server gives both. The map lookup is VERIFIED (clean-room answer 284). See
//! `docs/specs/challenge-mode-run.md`, "Mists records and rewards".
use super::inputs::{array, field};
use crate::c_api::c_mythic_plus::dispatch_leaders_update;
use crate::c_api::helpers::set_table_array;
use crate::lua_api::SimState;
use crate::lua_api::game_data::class_info_by_index;
use crate::lua_api::globals::missing_surface::traits::player_spec_id;
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, create_string, create_table, table_get, table_set,
};
use crate::lua_bridge::{FromStack, TableBuilder, stack_val, table_set_rust_fn_static};
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;
use rilua::{LuaResult, Val};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Holder {
    Guild,
    Realm,
}

#[derive(Debug, Clone)]
struct Member {
    name: String,
    class_index: i32,
    spec_id: u32,
}

#[derive(Debug, Clone)]
struct BestTime {
    duration_ms: i32,
    members: Vec<Member>,
}

#[derive(Debug, Clone, Copy)]
struct Reward {
    id: i32,
    quantity: i32,
    is_currency: bool,
}

#[derive(Debug, Default)]
pub(crate) struct ChallengeRecords {
    best_times: BTreeMap<(Holder, i32), BestTime>,
    /// By challenge ID and medal.
    rewards: BTreeMap<(i32, i32), Vec<Reward>>,
}

pub(super) fn register(state: &mut LuaState, ns: GcRef<Table>) -> LuaResult<()> {
    table_set_rust_fn_static(state, ns, "GetChallengeBestTime", best_time)?;
    table_set_rust_fn_static(state, ns, "GetChallengeGuildBestTimeInfo", guild_best)?;
    table_set_rust_fn_static(state, ns, "GetChallengeRealmBestTimeInfo", realm_best)?;
    table_set_rust_fn_static(state, ns, "GetNumChallengeMapRewards", reward_count)?;
    table_set_rust_fn_static(state, ns, "GetChallengeMapRewardInfo", reward_info)
}

pub(super) fn register_admin(b: TableBuilder) -> LuaResult<TableBuilder> {
    b.set_function("SetChallengeBestTime", supply_best_time)?
        .set_function("SetChallengeMapRewards", supply_rewards)
}

/// The supplied record. INFERRED: without one, the fastest run of the player is the best time of the
/// realm. A record of the guild needs a guild group, so it has no such default.
fn record_of(sim: &SimState, holder: Holder, challenge_id: i32) -> Option<BestTime> {
    let supplied = &sim.challenge_run.records.best_times;
    if let Some(record) = supplied.get(&(holder, challenge_id)) {
        return Some(record.clone());
    }
    let runs = sim.mythic_plus.run_history.iter();
    let own = runs.filter(|run| run.map_challenge_mode_id == challenge_id && run.completed);
    let seconds = own.map(|run| run.duration_sec).min()?;
    (holder == Holder::Realm).then(|| BestTime {
        duration_ms: seconds * 1000,
        members: vec![Member {
            name: sim.player.name.clone(),
            class_index: sim.player.class_index as i32,
            spec_id: player_spec_id(sim).unwrap_or(0),
        }],
    })
}

/// `GetChallengeBestTime(mapID) -> guildBestTime, realmBestTime` in milliseconds.
fn best_time(state: &mut LuaState) -> LuaResult<u32> {
    let map_id = i32::from_stack(state, 1)?;
    let times = {
        let sim = borrow_state(state)?;
        let Some(challenge) = sim.challenge_run.challenge_of_map(map_id) else {
            return Ok(0);
        };
        [Holder::Guild, Holder::Realm].map(|holder| {
            let record = record_of(&sim, holder, challenge);
            record.map(|record| record.duration_ms)
        })
    };
    for time in times {
        state.push(time.map_or(Val::Nil, |time| Val::Num(f64::from(time))));
    }
    Ok(2)
}

fn guild_best(state: &mut LuaState) -> LuaResult<u32> {
    best_time_info(state, Holder::Guild)
}

fn realm_best(state: &mut LuaState) -> LuaResult<u32> {
    best_time_info(state, Holder::Realm)
}

fn best_time_info(state: &mut LuaState, holder: Holder) -> LuaResult<u32> {
    let map_id = i32::from_stack(state, 1)?;
    let found = {
        let sim = borrow_state(state)?;
        let challenge = sim.challenge_run.challenge_of_map(map_id);
        challenge.and_then(|id| Some((id, record_of(&sim, holder, id)?)))
    };
    let Some((challenge, record)) = found else {
        return Ok(0);
    };
    let info = create_table(state);
    state.push(info);
    let number = |value: i32| Val::Num(f64::from(value));
    table_set(state, info, "mapChallengeModeID", number(challenge));
    table_set(state, info, "durationMs", number(record.duration_ms));
    let members = create_table(state);
    table_set(state, info, "members", members);
    for (index, member) in (1..).zip(&record.members) {
        push_member(state, members, index, member);
    }
    Ok(1)
}

fn push_member(state: &mut LuaState, members: Val, index: i64, member: &Member) {
    let row = create_table(state);
    set_table_array(state, members, index, row);
    let (class_name, class_file, _) = class_info_by_index(member.class_index);
    for (key, text) in [
        ("name", member.name.as_str()),
        ("classFileName", class_file),
        ("className", class_name),
    ] {
        let text = create_string(state, text);
        table_set(state, row, key, text);
    }
    let spec = Val::Num(f64::from(member.spec_id));
    table_set(state, row, "specializationID", spec);
}

fn rewards_of(state: &LuaState) -> LuaResult<Vec<Reward>> {
    let map_id = i32::from_stack(state, 1)?;
    let medal = i32::from_stack(state, 2)?;
    let sim = borrow_state(state)?;
    let run = &sim.challenge_run;
    let challenge = run.challenge_of_map(map_id);
    let rewards = challenge.and_then(|id| run.records.rewards.get(&(id, medal)));
    Ok(rewards.cloned().unwrap_or_default())
}

fn reward_count(state: &mut LuaState) -> LuaResult<u32> {
    let count = rewards_of(state)?.len();
    state.push(Val::Num(count as f64));
    Ok(1)
}

/// `GetChallengeMapRewardInfo(mapID, medal, index) -> id, name, iconID, quantity, isCurrency`. The
/// index starts at 0. INFERRED: no values without a reward.
fn reward_info(state: &mut LuaState) -> LuaResult<u32> {
    let index = usize::try_from(i32::from_stack(state, 3)?).ok();
    let rewards = rewards_of(state)?;
    let Some(reward) = index.and_then(|index| rewards.get(index)).copied() else {
        return Ok(0);
    };
    let (name, icon) = reward_display(&*borrow_state(state)?, reward);
    state.push(Val::Num(f64::from(reward.id)));
    let name = create_string(state, &name);
    state.push(name);
    state.push(Val::Num(f64::from(icon)));
    state.push(Val::Num(f64::from(reward.quantity)));
    state.push(Val::Bool(reward.is_currency));
    Ok(5)
}

fn reward_display(sim: &SimState, reward: Reward) -> (String, u32) {
    if reward.is_currency {
        let info = sim.currency_info.get(&reward.id);
        return info.map_or_else(Default::default, |info| {
            (info.name.clone(), info.icon_file_id)
        });
    }
    let id = reward.id.unsigned_abs();
    let name = sim.item_info(id).map(|info| info.name.to_string());
    (name.unwrap_or_default(), sim.item_icon(id).unwrap_or(0))
}

/// `A_Admin.SetChallengeBestTime("guild"|"realm", challengeID, record | nil)`, the record is
/// `{durationMs, members = {{name, classID, specializationID}, ...}}`.
fn supply_best_time(state: &mut LuaState) -> LuaResult<u32> {
    let holder = match String::from_stack(state, 1)?.as_str() {
        "guild" => Holder::Guild,
        "realm" => Holder::Realm,
        other => {
            return Err(rilua::runtime_error(format!(
                "expected \"guild\" or \"realm\", got {other:?}"
            )));
        }
    };
    let key = (holder, i32::from_stack(state, 2)?);
    let row = stack_val(state, 3);
    let record = match row {
        Val::Nil => None,
        _ => Some(read_best_time(state, row)?),
    };
    {
        let mut sim = borrow_state_mut(state)?;
        let best_times = &mut sim.challenge_run.records.best_times;
        match record {
            Some(record) => best_times.insert(key, record),
            None => best_times.remove(&key),
        };
    }
    dispatch_leaders_update(state)
}

fn read_best_time(state: &mut LuaState, row: Val) -> LuaResult<BestTime> {
    let rows = table_get(state, row, "members");
    let mut members = Vec::new();
    for member in array(state, rows)? {
        members.push(Member {
            name: field(state, member, "name")?,
            class_index: field(state, member, "classID")?,
            spec_id: field(state, member, "specializationID")?,
        });
    }
    Ok(BestTime {
        duration_ms: field(state, row, "durationMs")?,
        members,
    })
}

/// `A_Admin.SetChallengeMapRewards(challengeID, medal, {{id, quantity, isCurrency}, ...})`.
fn supply_rewards(state: &mut LuaState) -> LuaResult<u32> {
    let key = (i32::from_stack(state, 1)?, i32::from_stack(state, 2)?);
    let rows = stack_val(state, 3);
    let mut rewards = Vec::new();
    for row in array(state, rows)? {
        rewards.push(Reward {
            id: field(state, row, "id")?,
            quantity: field(state, row, "quantity")?,
            is_currency: field(state, row, "isCurrency")?,
        });
    }
    let mut sim = borrow_state_mut(state)?;
    sim.challenge_run.records.rewards.insert(key, rewards);
    Ok(0)
}
