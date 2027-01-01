//! Host observations for reward and instance catalogs, not native eligibility rules.
use super::{borrow_state, borrow_state_mut, create_string, numbers, read_input, register_methods};
use crate::lua_bridge::FromStack;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

pub fn supply(state: &mut LuaState) -> LuaResult<u32> {
    let catalog = read_input(state)?;
    borrow_state_mut(state)?
        .scenario_observations
        .activity_catalog = catalog;
    Ok(0)
}

pub fn register(state: &mut LuaState) -> LuaResult<()> {
    // Retail and Forever MythicPlusInfoDocumentation.lua:106.
    register_methods(
        state,
        "C_MythicPlus",
        &[("GetRewardLevelForDifficultyLevel", reward_levels)],
    )?;
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    register_methods(
        state,
        "C_MythicPlus",
        &[("GetRewardLevelFromKeystoneLevel", keystone_reward_level)],
    )?;
    // Retail and Forever WeeklyRewardsDocumentation.lua:152.
    register_methods(
        state,
        "C_WeeklyRewards",
        &[("GetNextMythicPlusIncrease", reward_increase)],
    )?;
    // Retail and Forever AuctionHouseDocumentation.lua:45.
    register_methods(
        state,
        "C_AuctionHouse",
        &[("CanCancelAuction", can_cancel_auction)],
    )?;
    register_instance_catalog(state)
}

fn register_instance_catalog(state: &mut LuaState) -> LuaResult<()> {
    // Retail and Forever ScenarioInfoDocumentation.lua:54.
    register_methods(
        state,
        "C_ScenarioInfo",
        &[("GetJailersTowerTypeString", tower_type_name)],
    )?;
    // Retail and Forever LFGInfoDocumentation.lua:169.
    register_methods(
        state,
        "C_LFGInfo",
        &[("GetLevelUpInstances", level_up_instances)],
    )?;
    // Retail and Forever PlayerInfoDocumentation.lua:114.
    register_methods(
        state,
        "C_PlayerInfo",
        &[("GetInstancesUnlockedAtLevel", unlocked_instances)],
    )
}

fn can_cancel_auction(state: &mut LuaState) -> LuaResult<u32> {
    let auction = i32::from_stack(state, 1)?;
    let allowed = {
        let sim = borrow_state(state)?;
        sim.scenario_observations
            .activity_catalog
            .cancelable_auction_ids
            .contains(&auction)
            && sim
                .auction_owned
                .iter()
                .any(|row| row.auction_id == auction)
    };
    state.push(Val::Bool(allowed));
    Ok(1)
}

fn reward_levels(state: &mut LuaState) -> LuaResult<u32> {
    let key = u32::from_stack(state, 1)?;
    let levels = borrow_state(state)?
        .scenario_observations
        .activity_catalog
        .mythic_reward_levels
        .get(&key)
        .cloned()
        .unwrap_or_default();
    state.push(Val::Num(f64::from(levels.weekly)));
    state.push(Val::Num(f64::from(levels.end_of_run)));
    Ok(2)
}

fn reward_increase(state: &mut LuaState) -> LuaResult<u32> {
    let key = u32::from_stack(state, 1)?;
    let row = borrow_state(state)?
        .scenario_observations
        .activity_catalog
        .mythic_reward_increases
        .get(&key)
        .cloned();
    let next_level = row.as_ref().and_then(|row| row.next_level);
    let item_level = row.as_ref().and_then(|row| row.item_level);
    state.push(Val::Bool(row.is_some()));
    state.push(next_level.map_or(Val::Nil, |id| Val::Num(f64::from(id))));
    state.push(item_level.map_or(Val::Nil, |id| Val::Num(f64::from(id))));
    Ok(3)
}

fn tower_type_name(state: &mut LuaState) -> LuaResult<u32> {
    let key = u32::from_stack(state, 1)?;
    let name = borrow_state(state)?
        .scenario_observations
        .activity_catalog
        .jailers_tower_type_names
        .get(&key)
        .cloned();
    let value = name.map_or(Val::Nil, |name| create_string(state, &name));
    state.push(value);
    Ok(1)
}

fn level_up_instances(state: &mut LuaState) -> LuaResult<u32> {
    let level = u32::from_stack(state, 1)?;
    let raid = bool::from_stack(state, 2)?;
    let rows = {
        let sim = borrow_state(state)?;
        let catalog = &sim.scenario_observations.activity_catalog;
        let by_level = if raid {
            &catalog.level_up_raids
        } else {
            &catalog.level_up_dungeons
        };
        by_level.get(&level).cloned().unwrap_or_default()
    };
    numbers(state, rows)
}

fn unlocked_instances(state: &mut LuaState) -> LuaResult<u32> {
    let level = u32::from_stack(state, 1)?;
    let raid = bool::from_stack(state, 2)?;
    let rows = {
        let sim = borrow_state(state)?;
        let catalog = &sim.scenario_observations.activity_catalog;
        let by_level = if raid {
            &catalog.unlocked_raids
        } else {
            &catalog.unlocked_dungeons
        };
        by_level.get(&level).cloned()
    };
    match rows {
        Some(rows) => numbers(state, rows),
        None => Ok(0),
    }
}

// MythicPlusInfoDocumentation.lua:122. Legacy weekly chest consumer formats this as its reward.
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn keystone_reward_level(state: &mut LuaState) -> LuaResult<u32> {
    let key = u32::from_stack(state, 1)?;
    let level = borrow_state(state)?
        .scenario_observations
        .activity_catalog
        .mythic_reward_levels
        .get(&key)
        .map(|row| row.weekly);
    state.push(level.map_or(Val::Nil, |value| Val::Num(f64::from(value))));
    Ok(1)
}
