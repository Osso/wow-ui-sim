//! Starts, completes and rewards a mission. The simulated server answers at once.
//!
//! INFERRED: a completed mission succeeds at any chance above zero, so that a run gives the same
//! result each time. The rate limits of the native requests are not modeled.

use super::chance::TROOPS_DIE;
use super::details::required_champions;
use super::party::{Party, with_party};
use crate::c_api::bag_placement::plan_placement;
use crate::c_api::c_garrison_followers::identity::id_text;
use crate::c_api::c_garrison_followers::info::COMBAT_ALLY_MISSION;
use crate::c_api::c_garrison_followers::model::{FollowerRow, OwnedFollower};
use crate::c_api::c_garrison_followers::requests::{change, list_changed};
use crate::c_api::c_garrison_mission_lists::{GarrisonMission, GarrisonMissionReward};
use crate::c_api::garrison_catalogue;
use crate::c_api::garrison_values::duration_text;
use crate::c_api::item_spell::{ChangedSlots, publish_changes};
use crate::lua_api::SimState;
use crate::lua_api::globals::real::merchant_purchases::{Cost, affordable, pay_costs};
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{borrow_state_mut, create_string, create_table};
use crate::lua_bridge::FromStack;
use crate::server_time::server_time_seconds;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, RustFn, Val};
use std::collections::BTreeSet;

pub(super) const CALLS: &[(&str, RustFn)] = &[
    ("StartMission", |state| with_party(state, start)),
    ("MarkMissionComplete", |state| with_party(state, complete)),
    ("MissionBonusRoll", |state| with_party(state, bonus_roll)),
    ("CastSpellOnMission", cast_spell),
];

fn number(value: u32) -> Val {
    Val::Num(f64::from(value))
}

fn now() -> i64 {
    server_time_seconds() as i64
}

/// Changes the mission of the player.
fn change_mission(
    state: &LuaState,
    mission_id: u32,
    change: impl FnOnce(&mut GarrisonMission),
) -> LuaResult<()> {
    let mut sim = borrow_state_mut(state)?;
    if let Some(mission) = sim.garrison_mission_lists.mission_mut(mission_id) {
        change(mission);
    }
    Ok(())
}

impl Party {
    /// INFERRED: a started mission has champions as its row asks, and its named followers.
    fn is_ready(&self) -> bool {
        let champions = self.followers.iter().filter(|(of, _)| !of.is_troop());
        let required = required_champions(self.mission.follower_type_id, self.max_followers());
        self.mission.is_offered()
            && champions.count() >= required as usize
            && self.has_required_followers()
    }

    fn is_combat_ally(&self) -> bool {
        self.row.flags & COMBAT_ALLY_MISSION != 0
    }
}

fn start(state: &mut LuaState, party: &Party) -> LuaResult<u32> {
    let outcome = party.outcome();
    let mission_id = party.mission.mission_id;
    let follower_type = party.mission.follower_type_id;
    if !party.is_ready() || !pay(state, party.row.cost_currency, outcome.cost)? {
        return Ok(0);
    }
    let started_at = now();
    change_mission(state, mission_id, |mission| {
        mission.in_progress = true;
        mission.started_at = Some(started_at);
        mission.success_chance = Some(outcome.chance);
        mission.duration_seconds = outcome.seconds as f64;
        mission.duration = duration_text(outcome.seconds);
    })?;
    if party.is_combat_ally() {
        let mut sim = borrow_state_mut(state)?;
        let allies = &mut sim.garrison_mission_lists.combat_ally_missions;
        allies.insert(follower_type, mission_id);
    }
    let args = [number(follower_type), number(mission_id)];
    dispatch_event_now(state, "GARRISON_MISSION_STARTED", &args)?;
    missions_changed(state, follower_type)
}

/// Returns whether the player could pay.
fn pay(state: &mut LuaState, currency: u32, amount: u32) -> LuaResult<bool> {
    if currency == 0 || amount == 0 {
        return Ok(true);
    }
    let costs = [Cost::Currency(currency, amount)];
    {
        let mut sim = borrow_state_mut(state)?;
        if !affordable(&sim, 0, &costs, 1) {
            return Ok(false);
        }
        pay_costs(&mut sim, &costs, 1);
    }
    dispatch_event_now(state, "CURRENCY_DISPLAY_UPDATE", &[])?;
    Ok(true)
}

fn missions_changed(state: &mut LuaState, follower_type: u32) -> LuaResult<u32> {
    let args = [number(follower_type)];
    dispatch_event_now(state, "GARRISON_MISSION_LIST_UPDATE", &args)?;
    list_changed(state, follower_type)?;
    Ok(0)
}

/// A combat ally comes back at any time, and its mission ends without a reward.
fn complete(state: &mut LuaState, party: &Party) -> LuaResult<u32> {
    let mission_id = party.mission.mission_id;
    let is_ally = party.is_combat_ally() && party.mission.in_progress;
    let can_complete = is_ally || party.mission.is_over(now());
    if is_ally {
        end(state, party)?;
    } else if can_complete {
        change_mission(state, mission_id, |mission| {
            mission.in_progress = false;
            mission.completed = true;
        })?;
    }
    let success = can_complete && party.success_chance() > 0;
    let deaths = create_table(state);
    let args = [
        number(mission_id),
        Val::Bool(can_complete),
        Val::Bool(success),
        Val::Bool(false),
        deaths,
        Val::Nil,
    ];
    dispatch_event_now(state, "GARRISON_MISSION_COMPLETE_RESPONSE", &args)?;
    if is_ally {
        missions_changed(state, party.mission.follower_type_id)?;
    }
    Ok(0)
}

/// The mission goes away and its followers are free.
fn end(state: &LuaState, party: &Party) -> LuaResult<()> {
    for (_, follower) in &party.followers {
        change(state, follower.db_id, |own| own.mission = None)?;
    }
    let mut sim = borrow_state_mut(state)?;
    let lists = &mut sim.garrison_mission_lists;
    let mission_id = party.mission.mission_id;
    lists
        .missions
        .retain(|mission| mission.mission_id != mission_id);
    lists.combat_ally_missions.retain(|_, id| *id != mission_id);
    Ok(())
}

/// INFERRED: a reward that does not fit in the bags waits with the mission.
fn bonus_roll(state: &mut LuaState, party: &Party) -> LuaResult<u32> {
    if !party.mission.completed {
        return Ok(0);
    }
    let mission_id = party.mission.mission_id;
    let success = party.success_chance() > 0;
    let paid = !success || give_rewards(state, party)?;
    if paid {
        end(state, party)?;
        for index in 0..party.followers.len() {
            reward_follower(state, party, index, success)?;
        }
    }
    let args = [number(mission_id), Val::Bool(paid && success)];
    dispatch_event_now(state, "GARRISON_MISSION_BONUS_ROLL_COMPLETE", &args)?;
    if paid {
        missions_changed(state, party.mission.follower_type_id)?;
    }
    Ok(0)
}

#[derive(Default)]
struct Given {
    bags: BTreeSet<i32>,
    money: bool,
    currency: bool,
}

/// Returns whether all rewards are given. Each one leaves the mission, so none comes twice.
fn give_rewards(state: &mut LuaState, party: &Party) -> LuaResult<bool> {
    let multipliers = party.outcome().currency_multipliers;
    let mut given = Given::default();
    let mut waiting = Vec::new();
    {
        let mut sim = borrow_state_mut(state)?;
        for reward in &party.mission.rewards {
            let currency = reward.currency_id.unwrap_or_default();
            let factor = multipliers.get(&currency).copied().unwrap_or(1.0);
            if !give(&mut sim, reward, factor, &mut given) {
                waiting.push(reward.clone());
            }
        }
    }
    let is_done = waiting.is_empty();
    change_mission(state, party.mission.mission_id, |mission| {
        mission.rewards = waiting
    })?;
    if given.money {
        dispatch_event_now(state, "PLAYER_MONEY", &[])?;
    }
    if given.currency {
        dispatch_event_now(state, "CURRENCY_DISPLAY_UPDATE", &[])?;
    }
    if !given.bags.is_empty() {
        let changes = ChangedSlots {
            bags: given.bags,
            ..ChangedSlots::default()
        };
        publish_changes(state, changes)?;
    }
    Ok(is_done)
}

fn give(
    sim: &mut SimState,
    reward: &GarrisonMissionReward,
    factor: f64,
    given: &mut Given,
) -> bool {
    let quantity = reward.quantity.unwrap_or(1);
    if let Some(item) = reward.item_id {
        let bags = sim_inventory::CARRIED_BAG_IDS;
        let Some(placement) = plan_placement(sim, bags, item, quantity as i32) else {
            return false;
        };
        let slots = placement.store(sim);
        given.bags.extend(slots.into_iter().map(|(bag, _)| bag));
    }
    let amount = (f64::from(quantity) * factor).round();
    match reward.currency_id {
        Some(0) => {
            sim.player.money += amount as i64;
            given.money = true;
        }
        Some(currency) => {
            if let Some(record) = sim.currency_info.get_mut(&(currency as i32)) {
                record.quantity += amount as i32;
                given.currency = true;
            }
        }
        None => {}
    }
    true
}

/// A champion gets the experience of a success, a troop with vitality loses some of it.
fn reward_follower(
    state: &mut LuaState,
    party: &Party,
    index: usize,
    success: bool,
) -> LuaResult<()> {
    let (of, follower) = &party.followers[index];
    let outcome = party.outcome();
    if of.is_troop() {
        let lost = if outcome.has(TROOPS_DIE) {
            follower.durability
        } else {
            1
        };
        return lose_vitality(state, *of, follower, lost);
    }
    let xp = party.mission.xp as u32 + outcome.xp_bonus;
    if !success || xp == 0 {
        return Ok(());
    }
    change(state, follower.db_id, |own| own.gain_xp(*of, xp))?;
    let id = create_string(state, &id_text(follower.db_id));
    let old = [follower.xp, follower.level, follower.quality].map(number);
    let args = [
        number(of.row.follower_type),
        id,
        number(xp),
        old[0],
        old[1],
        old[2],
    ];
    dispatch_event_now(state, "GARRISON_FOLLOWER_XP_CHANGED", &args)
}

/// A covenant troop has no vitality to lose.
fn lose_vitality(
    state: &mut LuaState,
    of: FollowerRow,
    follower: &OwnedFollower,
    lost: u32,
) -> LuaResult<()> {
    if of.row.vitality == 0 {
        return Ok(());
    }
    let left = follower.durability.saturating_sub(lost);
    change(state, follower.db_id, |own| own.durability = left)?;
    let id = create_string(state, &id_text(follower.db_id));
    let args = [number(of.row.follower_type), id, number(left)];
    dispatch_event_now(state, "GARRISON_FOLLOWER_DURABILITY_CHANGED", &args)?;
    if left == 0 {
        let mut sim = borrow_state_mut(state)?;
        sim.garrison_followers.remove(follower.db_id);
    }
    Ok(())
}

/// VERIFIED (answer 523-B): no values without the row of the mission, else false without a
/// prepared spell for it. No spell that waits here targets a mission.
fn cast_spell(state: &mut LuaState) -> LuaResult<u32> {
    let id = u32::from_stack(state, 1)?;
    let rows = garrison_catalogue::missions();
    if !rows.is_some_and(|rows| rows.missions.contains_key(&id)) {
        return Ok(0);
    }
    state.push(Val::Bool(false));
    Ok(1)
}
