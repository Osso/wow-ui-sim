//! Host observations for reward and instance catalogs, not native eligibility rules.
use super::{borrow_state, borrow_state_mut, create_string, numbers, read_input, register_methods};
use crate::lua_bridge::FromStack;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Default, serde::Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct ActivityCatalog {
    cancelable_auction_ids: BTreeSet<i32>,
    mythic_reward_levels: BTreeMap<u32, RewardLevels>,
    mythic_reward_increases: BTreeMap<u32, RewardIncrease>,
    jailers_tower_type_names: BTreeMap<u32, String>,
    level_up_dungeons: BTreeMap<u32, Vec<u32>>,
    level_up_raids: BTreeMap<u32, Vec<u32>>,
    unlocked_dungeons: BTreeMap<u32, Vec<u32>>,
    unlocked_raids: BTreeMap<u32, Vec<u32>>,
}

impl ActivityCatalog {
    /// The weekly item level of a keystone level, then the item level and the keystone level of the
    /// next step; 0 without a row.
    pub(crate) fn weekly_chest(&self, level: u32) -> [u32; 3] {
        let reward = self.mythic_reward_levels.get(&level).map(|row| row.weekly);
        let next = self.mythic_reward_increases.get(&level);
        let item_level = next.and_then(|row| row.item_level);
        let next_level = next.and_then(|row| row.next_level);
        [reward, item_level, next_level].map(Option::unwrap_or_default)
    }
}

#[derive(Debug, Clone, Default, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct RewardLevels {
    weekly: u32,
    end_of_run: u32,
}

#[derive(Debug, Clone, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct RewardIncrease {
    next_level: Option<u32>,
    item_level: Option<u32>,
}

pub(super) fn supply(state: &mut LuaState) -> LuaResult<u32> {
    let catalog = read_input(state)?;
    borrow_state_mut(state)?
        .scenario_observations
        .activity_catalog = catalog;
    Ok(0)
}

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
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

#[cfg(test)]
mod tests {
    use crate::lua_api::WowLuaEnv;

    #[cfg(not(classic_client_api))]
    #[test]
    fn reward_catalog_projects_distinct_difficulties() {
        WowLuaEnv::new().unwrap().exec(r#"
            A_Admin.SetActivityCatalog('{"mythicRewardLevels":{"2":{"weekly":250,"endOfRun":240},"8":{"weekly":270,"endOfRun":263}},"mythicRewardIncreases":{"2":{"nextLevel":4,"itemLevel":250},"8":{}}}')
            local weekly, run = C_MythicPlus.GetRewardLevelForDifficultyLevel(2)
            assert(weekly == 250 and run == 240)
            weekly, run = C_MythicPlus.GetRewardLevelForDifficultyLevel(8)
            assert(weekly == 270 and run == 263)
            local data, level, item = C_WeeklyRewards.GetNextMythicPlusIncrease(2)
            assert(data and level == 4 and item == 250)
            data, level, item = C_WeeklyRewards.GetNextMythicPlusIncrease(8)
            assert(data and level == nil and item == nil)
            A_Admin.SetActivityCatalog('{}')
            weekly, run = C_MythicPlus.GetRewardLevelForDifficultyLevel(2)
            assert(weekly == 0 and run == 0)
            data, level, item = C_WeeklyRewards.GetNextMythicPlusIncrease(2)
            assert(data == false and level == nil and item == nil)
        "#).unwrap();
    }

    #[test]
    fn instance_catalog_preserves_level_kind_and_order() {
        WowLuaEnv::new().unwrap().exec(r#"
            A_Admin.SetActivityCatalog('{"levelUpDungeons":{"20":[12,16],"25":[28]},"levelUpRaids":{"20":[40]},"unlockedDungeons":{"20":[16],"25":[28]},"unlockedRaids":{"20":[50,60]},"jailersTowerTypeNames":{"1":"First Tower","2":"Second Tower"}}')
            assert(C_ScenarioInfo.GetJailersTowerTypeString(1) == "First Tower")
            assert(C_ScenarioInfo.GetJailersTowerTypeString(2) == "Second Tower")
            assert(table.concat(C_LFGInfo.GetLevelUpInstances(20, false), ',') == '12,16')
            assert(table.concat(C_LFGInfo.GetLevelUpInstances(20, true), ',') == '40')
            assert(table.concat(C_LFGInfo.GetLevelUpInstances(25, false), ',') == '28')
            assert(table.concat(C_PlayerInfo.GetInstancesUnlockedAtLevel(20, false), ',') == '16')
            assert(table.concat(C_PlayerInfo.GetInstancesUnlockedAtLevel(25, false), ',') == '28')
            assert(table.concat(C_PlayerInfo.GetInstancesUnlockedAtLevel(20, true), ',') == '50,60')
            A_Admin.SetActivityCatalog('{}')
            assert(C_ScenarioInfo.GetJailersTowerTypeString(1) == nil)
            assert(#C_LFGInfo.GetLevelUpInstances(20, false) == 0)
            assert(select('#', C_PlayerInfo.GetInstancesUnlockedAtLevel(20, false)) == 0)
        "#).unwrap();
    }
}

#[cfg(test)]
#[test]
fn auction_cancellation_permission_follows_existing_owned_rows() {
    crate::lua_api::WowLuaEnv::new()
        .unwrap()
        .exec(
            r#"
        A_Admin.ClearOwnedAuctions()
        A_Admin.AddOwnedAuction(101,501,70,3,90,150,0,2,200)
        A_Admin.AddOwnedAuction(102,502,80,4,80,180,0,3,300)
        A_Admin.SetActivityCatalog('{"cancelableAuctionIds":[101,999]}')
        assert(C_AuctionHouse.CanCancelAuction(101) and not C_AuctionHouse.CanCancelAuction(102))
        assert(not C_AuctionHouse.CanCancelAuction(999))
        A_Admin.SetActivityCatalog('{"cancelableAuctionIds":[102]}')
        assert(not C_AuctionHouse.CanCancelAuction(101) and C_AuctionHouse.CanCancelAuction(102))
        A_Admin.ClearOwnedAuctions()
        assert(not C_AuctionHouse.CanCancelAuction(102))
    "#,
        )
        .unwrap();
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
