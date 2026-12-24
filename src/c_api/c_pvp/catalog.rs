//! Explicit PvP catalog/eligibility snapshots; queue requests use the existing queue.
pub use super::skirmish::SkirmishInfo;
use std::collections::BTreeMap;

use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, create_string, create_table, table_set, val_to_string,
};
use crate::lua_api::state::BattlefieldStatus;
use crate::lua_bridge::{FromStack, TableBuilder, stack_val, table_set_rust_fn_static};
use rilua::vm::{gc::arena::GcRef, state::LuaState, table::Table};
use rilua::{LuaResult, Val};
use sim_data_profile::battleground_row::BattlegroundRow;
use sim_data_profile::battlegrounds::BATTLEGROUNDS;

/// `BattlemasterList` row of the random queue. Only Mists and Wrath list it.
const RANDOM_BATTLEGROUND: u32 = 32;

#[derive(Debug, Clone, Default)]
pub struct BattlegroundInfo {
    pub name: String,
    pub icon: Option<u32>,
    pub game_type: String,
    pub short_description: String,
    pub long_description: String,
    pub map_description: String,
    pub max_players: u32,
    pub battleground_id: Option<u32>,
    pub lfg_dungeon_id: Option<u32>,
    pub map_id: Option<u32>,
    pub is_holiday: bool,
    pub is_random: bool,
    pub can_enter: bool,
    /// Lowest and highest level of each bracket that can enter; `None` has no limit.
    pub entry_levels: Option<&'static [(i32, i32)]>,
    pub is_training_ground: bool,
}

impl BattlegroundInfo {
    fn from_table(row: &BattlegroundRow) -> Self {
        Self {
            name: row.name.into(),
            icon: Some(row.icon),
            game_type: row.game_type.into(),
            short_description: row.short_description.into(),
            long_description: row.long_description.into(),
            max_players: row.max_players,
            battleground_id: Some(row.id),
            map_id: Some(row.map_id),
            entry_levels: Some(row.entry_levels),
            is_random: row.id == RANDOM_BATTLEGROUND,
            can_enter: true,
            ..Default::default()
        }
    }

    fn for_level(mut self, level: i32) -> Self {
        self.can_enter &= self.entry_levels.is_none_or(|brackets| {
            brackets
                .iter()
                .any(|&(low, high)| (low..=high).contains(&level))
        });
        self
    }
}

/// INFERRED mapping from a local UI declaration; native field mapping is unknown.
#[derive(Debug, Clone, Default)]
pub struct HonorRewardInfo {
    pub honor_level_name: String,
    pub badge_file_data_id: u32,
    pub achievement_rewarded_id: u32,
}

/// INFERRED empty/disabled defaults; no reward records are fabricated. `shipped` adds the
/// battlegrounds of the client tables.
#[derive(Debug, Default)]
pub struct PvpCatalog {
    /// Host-supplied reward rows keyed by honor level; empty by default.
    pub honor_rewards: BTreeMap<i32, HonorRewardInfo>,
    /// The source of `GetNumBattlegroundTypes` and both forms of `GetBattlegroundInfo`.
    pub battlegrounds: Vec<BattlegroundInfo>,
    pub skirmishes: BTreeMap<i32, SkirmishInfo>,
    pub training_enabled: bool,
    pub training_eligible: bool,
    pub training_failure_reason: String,
    pub rated_eligible: bool,
    pub rated_failure_reason: String,
    pub random_training_win_today: bool,
    pub match_completed: bool,
    pub(super) rated_season: super::rated_season::RatedSeason,
}

impl PvpCatalog {
    pub(crate) fn shipped() -> Self {
        Self {
            battlegrounds: BATTLEGROUNDS
                .iter()
                .map(BattlegroundInfo::from_table)
                .collect(),
            ..Default::default()
        }
    }

    /// The list row (from zero) as a player of this level sees it.
    pub(crate) fn battleground(&self, row: usize, level: i32) -> Option<BattlegroundInfo> {
        Some(self.battlegrounds.get(row)?.clone().for_level(level))
    }
}

pub(super) fn register(state: &mut LuaState, ns: GcRef<Table>) -> LuaResult<()> {
    use crate::client_profile::ACTIVE;
    // The supplied catalog is profile-neutral. PTR 70493 and Forever 70707
    // PvpInfoDocumentation.lua declare byte-identical blocks for the honor,
    // rated, battleground and training-ground queries below.
    if !ACTIVE.shares_retail_12_api() {
        return Ok(());
    }
    #[cfg(feature = "retail-12-1-5")]
    super::rating_observations::register_personal(state, ns)?;
    super::skirmish::register(state, ns)?;
    table_set_rust_fn_static(state, ns, "GetHonorRewardInfo", get_honor_reward_info)?;
    table_set_rust_fn_static(state, ns, "GetNextHonorLevelForReward", next_honor_reward)?;
    table_set_rust_fn_static(state, ns, "CanPlayerUseRatedPVPUI", rated_eligible)?;
    for (name, function) in [
        ("GetBattlegroundInfo", battleground_info as rilua::RustFn),
        ("GetTrainingGrounds", training_grounds),
        ("AreTrainingGroundsEnabled", training_enabled),
        ("CanPlayerUseTrainingGroundsUI", training_eligible),
        ("HasRandomTrainingGroundWinToday", random_win),
        ("HasMatchStarted", match_started),
        ("JoinTrainingGround", join),
    ] {
        table_set_rust_fn_static(state, ns, name, function)?;
    }
    Ok(())
}

pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    let builder = super::war_mode::register_admin(builder)?;
    #[cfg(any(
        feature = "retail-12-1-5",
        feature = "client-wowforever",
        feature = "client-mists"
    ))]
    let builder = super::rating_observations::register_admin(builder)?;
    if crate::client_profile::ACTIVE.shares_retail_12_api() {
        let builder = if crate::client_profile::ACTIVE.shares_retail_12_api() {
            let builder = super::rated_rewards::register_admin(builder)?;
            super::rated_season::register_admin(builder)?
        } else {
            builder
        };
        builder.set_function("SetHonorReward", set_honor_reward)
    } else {
        Ok(builder)
    }
}

fn set_honor_reward(state: &mut LuaState) -> LuaResult<u32> {
    let level = i32::from_stack(state, 1)?;
    if level < 1 {
        return Err(rilua::runtime_error("honor level must be positive"));
    }
    let name = Option::<String>::from_stack(state, 2)?;
    let reward = if let Some(name) = name {
        Some(HonorRewardInfo {
            honor_level_name: name,
            badge_file_data_id: u32::from_stack(state, 3)?,
            achievement_rewarded_id: u32::from_stack(state, 4)?,
        })
    } else {
        None
    };
    let mut sim = borrow_state_mut(state)?;
    if let Some(reward) = reward {
        sim.pvp_catalog.honor_rewards.insert(level, reward);
    } else {
        sim.pvp_catalog.honor_rewards.remove(&level);
    }
    Ok(0)
}

// INFERRED (R88h80). PvpInfoDocumentation.lua:440 in Retail, PTR and Forever.
// Find the next supplied milestone; no later reward means no value.
fn next_honor_reward(state: &mut LuaState) -> LuaResult<u32> {
    use std::ops::Bound::{Excluded, Unbounded};
    let level = crate::c_api::helpers::read_untainted_signed32_argument(
        state,
        1,
        "GetNextHonorLevelForReward",
        "Usage: C_PvP.GetNextHonorLevelForReward(honorLevel)",
    )?;
    let next = borrow_state(state)?
        .pvp_catalog
        .honor_rewards
        .range((Excluded(level), Unbounded))
        .next()
        .map(|(&level, _)| level);
    state.push(next.map_or(Val::Nil, |level| Val::Num(f64::from(level))));
    Ok(1)
}

fn get_honor_reward_info(state: &mut LuaState) -> LuaResult<u32> {
    let honor_level = crate::c_api::helpers::read_untainted_signed32_argument(
        state,
        1,
        "GetHonorRewardInfo",
        "Usage: local rewardInfo = C_PvP.GetHonorRewardInfo(honorLevel)",
    )?;
    let reward = borrow_state(state)?
        .pvp_catalog
        .honor_rewards
        .range(..=honor_level)
        .next_back()
        .map(|(_, reward)| reward.clone());
    let Some(reward) = reward else {
        // UNKNOWN native empty-catalog return; preserve the existing one-nil simulator result.
        state.push(Val::Nil);
        return Ok(1);
    };

    // INFERRED one-record output fields follow the local Retail UI declaration; native mapping and
    // return count remain unknown.
    let result = create_table(state);
    let name = create_string(state, &reward.honor_level_name);
    table_set(state, result, "honorLevelName", name);
    table_set(
        state,
        result,
        "badgeFileDataID",
        Val::Num(f64::from(reward.badge_file_data_id)),
    );
    table_set(
        state,
        result,
        "achievementRewardedID",
        Val::Num(f64::from(reward.achievement_rewarded_id)),
    );
    state.push(result);
    Ok(1)
}

fn read_id(state: &LuaState) -> LuaResult<u32> {
    let value = rilua::table_security::unwrap_secret(state, stack_val(state, 1))?;
    match value {
        Val::Num(n) if n > 0.0 && n <= u32::MAX as f64 && n.fract() == 0.0 => Ok(n as u32),
        _ => Err(rilua::runtime_error(
            "battleground selector must be a positive integer",
        )),
    }
}
fn read_battleground_index(state: &LuaState) -> LuaResult<i32> {
    let value = rilua::table_security::unwrap_secret(state, stack_val(state, 1))?;
    let number = match value {
        Val::Num(number) => Some(number),
        Val::Str(_) => val_to_string(state, value).and_then(|text| text.trim().parse::<f64>().ok()),
        _ => None,
    }
    .ok_or_else(|| {
        rilua::runtime_error(
            "Usage: local battlegroundInfo = C_PvP.GetBattlegroundInfo(battlegroundIndex)",
        )
    })?;

    if !number.is_finite() || !(0.0..=f64::from(u32::MAX)).contains(&number) {
        return Err(rilua::runtime_error(
            "battleground index must be between 0 and 4294967295",
        ));
    }

    Ok((number - 1.0).trunc() as i32)
}

fn battleground_info(state: &mut LuaState) -> LuaResult<u32> {
    let index = read_battleground_index(state)?;
    let record = if index >= 0 {
        let sim = borrow_state(state)?;
        sim.pvp_catalog
            .battleground(index as usize, sim.player.level)
    } else {
        None
    };
    if let Some(record) = record {
        let result = publish(state, &record);
        if record.icon == Some(0) {
            table_set(state, result, "icon", Val::Nil);
        }
    } else {
        state.push(Val::Nil);
    }
    Ok(1)
}
fn training_grounds(state: &mut LuaState) -> LuaResult<u32> {
    let records: Vec<_> = borrow_state(state)?
        .pvp_catalog
        .battlegrounds
        .iter()
        .filter(|row| row.is_training_ground)
        .cloned()
        .collect();
    let result = create_table(state);
    state.push(result);
    for (index, record) in records.iter().enumerate() {
        let row = publish(state, record);
        super::super::helpers::set_table_array(state, result, index as i64 + 1, row);
        state.pop();
    }
    Ok(1)
}
fn publish(state: &mut LuaState, record: &BattlegroundInfo) -> Val {
    let result = create_table(state);
    state.push(result);
    for (key, text) in [
        ("name", &record.name),
        ("gameType", &record.game_type),
        ("shortDescription", &record.short_description),
        ("longDescription", &record.long_description),
        ("mapDescription", &record.map_description),
    ] {
        let value = create_string(state, text);
        table_set(state, result, key, value);
    }
    for (key, value) in [
        ("icon", record.icon),
        ("battlegroundID", record.battleground_id),
        ("lfgDungeonID", record.lfg_dungeon_id),
        ("mapID", record.map_id),
    ] {
        table_set(
            state,
            result,
            key,
            value.map_or(Val::Nil, |v| Val::Num(f64::from(v))),
        );
    }
    table_set(
        state,
        result,
        "maxPlayers",
        Val::Num(f64::from(record.max_players)),
    );
    for (key, value) in [
        ("isHoliday", record.is_holiday),
        ("isRandom", record.is_random),
        ("canEnter", record.can_enter),
        ("isTrainingGround", record.is_training_ground),
    ] {
        table_set(state, result, key, Val::Bool(value));
    }
    result
}
fn training_enabled(state: &mut LuaState) -> LuaResult<u32> {
    let value = borrow_state(state)?.pvp_catalog.training_enabled;
    state.push(Val::Bool(value));
    Ok(1)
}
fn training_eligible(state: &mut LuaState) -> LuaResult<u32> {
    let (allowed, reason) = {
        let sim = borrow_state(state)?;
        let catalog = &sim.pvp_catalog;
        (
            catalog.training_enabled && catalog.training_eligible,
            catalog.training_failure_reason.clone(),
        )
    };
    state.push(Val::Bool(allowed));
    let value = create_string(state, if allowed { "" } else { &reason });
    state.push(value);
    Ok(2)
}
fn rated_eligible(state: &mut LuaState) -> LuaResult<u32> {
    let (allowed, reason) = {
        let sim = borrow_state(state)?;
        (
            sim.pvp_catalog.rated_eligible,
            sim.pvp_catalog.rated_failure_reason.clone(),
        )
    };
    state.push(Val::Bool(allowed));
    let value = create_string(state, if allowed { "" } else { &reason });
    state.push(value);
    Ok(2)
}
fn random_win(state: &mut LuaState) -> LuaResult<u32> {
    let value = borrow_state(state)?.pvp_catalog.random_training_win_today;
    state.push(Val::Bool(value));
    Ok(1)
}
fn match_started(state: &mut LuaState) -> LuaResult<u32> {
    let value = {
        let sim = borrow_state(state)?;
        sim.battlefield_queue.status == BattlefieldStatus::Active || sim.pvp_catalog.match_completed
    };
    state.push(Val::Bool(value));
    Ok(1)
}
fn join(state: &mut LuaState) -> LuaResult<u32> {
    let id = read_id(state)?;
    let name = {
        let sim = borrow_state(state)?;
        if !sim.pvp_catalog.training_enabled || !sim.pvp_catalog.training_eligible {
            return Err(rilua::runtime_error(
                "training grounds are unavailable for this player",
            ));
        }
        sim.pvp_catalog
            .battlegrounds
            .iter()
            .find(|row| row.lfg_dungeon_id == Some(id) && row.is_training_ground && row.can_enter)
            .map(|row| row.name.clone())
            .ok_or_else(|| rilua::runtime_error("training ground is unknown or not enterable"))?
    };
    // INFERRED one queue slot; use the same event/state transition as JoinBattlefield.
    crate::lua_api::globals::battlefield_verbs::queue_battlefield(state, 1, name)?;
    Ok(0)
}
