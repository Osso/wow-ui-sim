//! INFERRED season catalog: the queue requirements, rank rows and reward levels
//! are supplied by the scenario, not guessed from a current live season.

use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, create_string, create_table, table_set,
};
use crate::lua_bridge::{FromStack, TableBuilder, table_set_rust_fn_static};
use rilua::vm::{gc::arena::GcRef, state::LuaState, table::Table};
use rilua::{LuaResult, Val, runtime_error};
use std::collections::BTreeMap;

#[derive(Debug, Default, serde::Deserialize)]
#[serde(default, deny_unknown_fields, rename_all = "camelCase")]
pub(super) struct RatedSeason {
    display_season: u32,
    solo_shuffle_min_item_level: u32,
    solo_rbg_min_item_level: u32,
    reward_achievement_id: Option<u32>,
    best_tier_id: u32,
    tiers: BTreeMap<u32, Tier>,
    reward_levels: BTreeMap<u32, RewardLevels>,
}

#[derive(Debug, Clone, serde::Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct Tier {
    bracket: u32,
    name: String,
    descend_rating: u32,
    ascend_rating: u32,
    descend_tier: u32,
    ascend_tier: u32,
    pvp_tier_enum: u32,
    tier_icon_id: u32,
}

#[derive(Debug, Clone, Copy, Default, serde::Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct RewardLevels {
    activity_item_level: u32,
    weekly_item_level: u32,
}

pub(super) fn register(state: &mut LuaState, ns: GcRef<Table>) -> LuaResult<()> {
    for (name, func) in [
        ("GetUIDisplaySeason", display_season as rilua::RustFn),
        (
            "GetRatedSoloShuffleMinItemLevel",
            solo_shuffle_min_item_level,
        ),
        ("GetRatedSoloRBGMinItemLevel", solo_rbg_min_item_level),
        ("GetPVPSeasonRewardAchievementID", reward_achievement_id),
        ("GetSeasonBestInfo", season_best),
        ("GetPvpTierID", tier_id),
        ("GetPvpTierInfo", tier_info),
        ("GetRewardItemLevelsByTierEnum", reward_levels),
    ] {
        table_set_rust_fn_static(state, ns, name, func)?;
    }
    Ok(())
}

pub(super) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder.set_function("SetRatedPvpSeason", set_season)
}

fn set_season(state: &mut LuaState) -> LuaResult<u32> {
    let json = String::from_stack(state, 1)?;
    let season: RatedSeason = serde_json::from_str(&json)
        .map_err(|error| runtime_error(format!("SetRatedPvpSeason: {error}")))?;
    validate_tiers(&season)?;
    borrow_state_mut(state)?.pvp_catalog.rated_season = season;
    Ok(0)
}

fn validate_tiers(season: &RatedSeason) -> LuaResult<()> {
    let mut selectors = std::collections::BTreeSet::new();
    for tier in season.tiers.values() {
        if !selectors.insert((tier.bracket, tier.pvp_tier_enum)) {
            return Err(runtime_error(
                "SetRatedPvpSeason: duplicate bracket/tier enum",
            ));
        }
    }
    if season.best_tier_id != 0 && !season.tiers.contains_key(&season.best_tier_id) {
        return Err(runtime_error(
            "SetRatedPvpSeason: best tier is not in the catalog",
        ));
    }
    Ok(())
}

fn read_number(state: &mut LuaState, read: impl FnOnce(&RatedSeason) -> u32) -> LuaResult<u32> {
    let value = read(&borrow_state(state)?.pvp_catalog.rated_season);
    state.push(Val::Num(f64::from(value)));
    Ok(1)
}

fn display_season(state: &mut LuaState) -> LuaResult<u32> {
    read_number(state, |season| season.display_season)
}

fn solo_shuffle_min_item_level(state: &mut LuaState) -> LuaResult<u32> {
    read_number(state, |season| season.solo_shuffle_min_item_level)
}

fn solo_rbg_min_item_level(state: &mut LuaState) -> LuaResult<u32> {
    read_number(state, |season| season.solo_rbg_min_item_level)
}

fn reward_achievement_id(state: &mut LuaState) -> LuaResult<u32> {
    let id = borrow_state(state)?
        .pvp_catalog
        .rated_season
        .reward_achievement_id;
    let Some(id) = id else { return Ok(0) };
    state.push(Val::Num(f64::from(id)));
    Ok(1)
}

fn season_best(state: &mut LuaState) -> LuaResult<u32> {
    let (best, next) = {
        let sim = borrow_state(state)?;
        let season = &sim.pvp_catalog.rated_season;
        let best = season.best_tier_id;
        let next = season
            .tiers
            .get(&best)
            .map(|tier| tier.ascend_tier)
            .filter(|id| season.tiers.contains_key(id) && *id != best);
        (best, next)
    };
    state.push(Val::Num(f64::from(best)));
    push_optional_id(state, next);
    Ok(2)
}

fn tier_id(state: &mut LuaState) -> LuaResult<u32> {
    let rank = u32::from_stack(state, 1)?;
    let bracket = u32::from_stack(state, 2)?;
    let id = borrow_state(state)?
        .pvp_catalog
        .rated_season
        .tiers
        .iter()
        .find(|(_, tier)| tier.pvp_tier_enum == rank && tier.bracket == bracket)
        .map(|(&id, _)| id);
    push_optional_id(state, id);
    Ok(1)
}

fn push_optional_id(state: &mut LuaState, id: Option<u32>) {
    state.push(id.map_or(Val::Nil, |id| Val::Num(f64::from(id))));
}

fn tier_info(state: &mut LuaState) -> LuaResult<u32> {
    let id = Option::<u32>::from_stack(state, 1)?;
    let tier = {
        let sim = borrow_state(state)?;
        id.and_then(|id| sim.pvp_catalog.rated_season.tiers.get(&id).cloned())
    };
    if let Some(tier) = tier {
        push_tier(state, &tier);
    } else {
        state.push(Val::Nil);
    }
    Ok(1)
}

fn push_tier(state: &mut LuaState, tier: &Tier) {
    let row = create_table(state);
    state.push(row);
    let name = create_string(state, &tier.name);
    table_set(state, row, "name", name);
    for (key, value) in [
        ("descendRating", tier.descend_rating),
        ("ascendRating", tier.ascend_rating),
        ("descendTier", tier.descend_tier),
        ("ascendTier", tier.ascend_tier),
        ("pvpTierEnum", tier.pvp_tier_enum),
        ("tierIconID", tier.tier_icon_id),
    ] {
        table_set(state, row, key, Val::Num(f64::from(value)));
    }
}

fn reward_levels(state: &mut LuaState) -> LuaResult<u32> {
    let rank = u32::from_stack(state, 1)?;
    let levels = borrow_state(state)?
        .pvp_catalog
        .rated_season
        .reward_levels
        .get(&rank)
        .copied()
        .unwrap_or_default();
    state.push(Val::Num(f64::from(levels.activity_item_level)));
    state.push(Val::Num(f64::from(levels.weekly_item_level)));
    Ok(2)
}

#[cfg(all(test, any(feature = "client-retail", feature = "client-wowforever")))]
const SEASON: &str = r#"{
  "displaySeason": 3, "soloShuffleMinItemLevel": 610, "soloRbgMinItemLevel": 620,
  "rewardAchievementId": 12345, "bestTierId": 51,
  "tiers": {
    "51":{"bracket":1,"name":"Tier A","descendRating":100,"ascendRating":200,"descendTier":0,"ascendTier":52,"pvpTierEnum":3,"tierIconId":131},
    "52":{"bracket":1,"name":"Tier B","descendRating":200,"ascendRating":300,"descendTier":51,"ascendTier":0,"pvpTierEnum":4,"tierIconId":132},
    "61":{"bracket":2,"name":"Other bracket","descendRating":120,"ascendRating":220,"descendTier":0,"ascendTier":0,"pvpTierEnum":3,"tierIconId":133}
  },
  "rewardLevels":{"3":{"activityItemLevel":610,"weeklyItemLevel":619},"4":{"activityItemLevel":620,"weeklyItemLevel":629}}
}"#;

#[cfg(all(test, any(feature = "client-retail", feature = "client-wowforever")))]
#[test]
fn rated_season_rank_and_level_queries_follow_catalog() {
    let env = crate::lua_api::WowLuaEnv::new().unwrap();
    env.exec(&format!("A_Admin.SetRatedPvpSeason([[{SEASON}]])"))
        .unwrap();
    env.exec(r#"
        assert(C_PvP.GetUIDisplaySeason() == 3)
        assert(C_PvP.GetRatedSoloShuffleMinItemLevel() == 610)
        assert(C_PvP.GetRatedSoloRBGMinItemLevel() == 620)
        assert(C_PvP.GetPVPSeasonRewardAchievementID() == 12345)
        local best, next = C_PvP.GetSeasonBestInfo(); assert(best == 51 and next == 52)
        assert(C_PvP.GetPvpTierID(3, 1) == 51 and C_PvP.GetPvpTierID(3, 2) == 61)
        assert(C_PvP.GetPvpTierID(4, 1) == 52 and C_PvP.GetPvpTierID(4, 2) == nil)
        local a,b = C_PvP.GetPvpTierInfo(51), C_PvP.GetPvpTierInfo(52)
        assert(a.name == 'Tier A' and a.descendRating == 100 and a.ascendRating == 200 and a.descendTier == 0 and a.ascendTier == 52 and a.pvpTierEnum == 3 and a.tierIconID == 131)
        assert(b.name == 'Tier B' and b.descendRating == 200 and b.ascendRating == 300 and b.descendTier == 51 and b.ascendTier == 0 and b.pvpTierEnum == 4 and b.tierIconID == 132)
        assert(C_PvP.GetPvpTierInfo(99) == nil)
        local a,b = C_PvP.GetRewardItemLevelsByTierEnum(3); assert(a == 610 and b == 619)
        local a,b = C_PvP.GetRewardItemLevelsByTierEnum(4); assert(a == 620 and b == 629)
    "#).unwrap();
    assert_new_season(&env);
}

#[cfg(all(test, any(feature = "client-retail", feature = "client-wowforever")))]
fn assert_new_season(env: &crate::lua_api::WowLuaEnv) {
    env.exec(r#"
        A_Admin.SetRatedPvpSeason([[{"displaySeason":4,"soloShuffleMinItemLevel":710,"soloRbgMinItemLevel":720,"rewardAchievementId":54321,"bestTierId":52,"tiers":{"52":{"bracket":1,"name":"Tier B","descendRating":200,"ascendRating":300,"descendTier":0,"ascendTier":0,"pvpTierEnum":4,"tierIconId":132}}}]])
        assert(C_PvP.GetUIDisplaySeason() == 4)
        assert(C_PvP.GetRatedSoloShuffleMinItemLevel() == 710)
        assert(C_PvP.GetRatedSoloRBGMinItemLevel() == 720)
        assert(C_PvP.GetPVPSeasonRewardAchievementID() == 54321)
        local best,next = C_PvP.GetSeasonBestInfo(); assert(best == 52 and next == nil)
        assert(C_PvP.GetPvpTierInfo(51) == nil)
    "#).unwrap();
}
