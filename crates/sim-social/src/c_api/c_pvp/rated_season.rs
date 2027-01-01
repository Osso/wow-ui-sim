//! INFERRED season catalog: the queue requirements, rank rows and reward levels
//! are supplied by the scenario, not guessed from a current live season.

use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, create_string, create_table, table_set,
};
use crate::lua_bridge::{FromStack, TableBuilder, table_set_rust_fn_static};
use rilua::vm::{gc::arena::GcRef, state::LuaState, table::Table};
use rilua::{LuaResult, Val, runtime_error};
pub(super) use sim_base::c_api::c_pvp::rated_season::RatedSeason;
use sim_base::c_api::c_pvp::rated_season::Tier;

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
