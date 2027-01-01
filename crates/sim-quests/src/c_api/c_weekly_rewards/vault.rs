//! INFERRED Great Vault season and interaction model; numeric season data
//! comes from the host rather than invented reward scaling tables.
use crate::client_profile::ACTIVE;
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, create_string, create_table, table_set,
};
use crate::lua_bridge::FromStack;
use crate::lua_bridge::TableBuilder;
use rilua::LuaResult;
use rilua::Val;
use rilua::vm::state::LuaState;
use sim_base::c_api::c_weekly_rewards::vault::Encounter;
use sim_base::c_api::c_weekly_rewards::vault::Retirement;
use sim_base::c_api::c_weekly_rewards::vault::RewardLevel;
use sim_base::c_api::c_weekly_rewards::vault::Tier;
pub use sim_base::c_api::c_weekly_rewards::vault::VaultSeason;

pub fn enabled() -> bool {
    ACTIVE.shares_retail_12_api()
}

pub fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    if enabled() {
        builder.set_function("SetVaultSeason", set_season)
    } else {
        Ok(builder)
    }
}

fn set_season(state: &mut LuaState) -> LuaResult<u32> {
    let json = String::from_stack(state, 1)?;
    let input = serde_json::from_str::<VaultSeason>(&json)
        .map_err(|error| rilua::runtime_error(format!("A_Admin.SetVaultSeason: {error}")))?;
    if input.dungeon_runs.heroic < 0
        || input.dungeon_runs.mythic < 0
        || input.dungeon_runs.mythic_plus < 0
    {
        return Err(rilua::runtime_error(
            "A_Admin.SetVaultSeason: dungeon counts must be nonnegative",
        ));
    }
    borrow_state_mut(state)?.vault_season = input;
    Ok(0)
}

pub fn current_period(state: &mut LuaState) -> LuaResult<u32> {
    let value = {
        let sim = borrow_state(state)?;
        let vault = &sim.vault_season;
        vault.current_period.is_some() && vault.reward_period == vault.current_period
    };
    state.push(Val::Bool(value));
    Ok(1)
}

pub fn has_interaction(state: &mut LuaState) -> LuaResult<u32> {
    let value = borrow_state(state)?.vault_season.interacting;
    state.push(Val::Bool(value));
    Ok(1)
}

pub fn interact(state: &mut LuaState) -> LuaResult<u32> {
    let mut sim = borrow_state_mut(state)?;
    sim.vault_season.interacting = sim.vault_season.vault_access;
    Ok(0)
}

pub fn close(state: &mut LuaState) -> LuaResult<u32> {
    borrow_state_mut(state)?.vault_season.interacting = false;
    Ok(0)
}

pub fn retirement_warning(state: &mut LuaState) -> LuaResult<u32> {
    let value = matches!(
        borrow_state(state)?.vault_season.retirement,
        Retirement::Warning
    );
    state.push(Val::Bool(value));
    Ok(1)
}

pub fn final_retirement_warning(state: &mut LuaState) -> LuaResult<u32> {
    let value = matches!(
        borrow_state(state)?.vault_season.retirement,
        Retirement::FinalWeek
    );
    state.push(Val::Bool(value));
    Ok(1)
}

// INFERRED Retail 70688 local projection publishes three signed integer counts.
// Computation and period boundaries are supplied by the host, not inferred from it.
pub fn dungeon_runs(state: &mut LuaState) -> LuaResult<u32> {
    let counts = {
        let sim = borrow_state(state)?;
        let row = &sim.vault_season.dungeon_runs;
        [row.heroic, row.mythic, row.mythic_plus]
    };
    for count in counts {
        state.push(Val::Num(f64::from(count)));
    }
    Ok(3)
}

pub fn difficulty(state: &mut LuaState) -> LuaResult<u32> {
    let id = u32::from_stack(state, 1)?;
    let found = borrow_state(state)?
        .vault_season
        .tiers
        .iter()
        .find(|tier| tier.id == id)
        .map(|row| row.difficulty_id);
    match found {
        Some(id) => {
            state.push(Val::Num(f64::from(id)));
            Ok(1)
        }
        None => Ok(0),
    }
}

fn find_increase(tiers: &[Tier], id: u32, level: u32) -> Option<Option<(u32, RewardLevel)>> {
    let position = tiers.iter().position(|tier| tier.id == id)?;
    let current = tiers[position]
        .levels
        .iter()
        .position(|row| row.level == level)?;
    let current_level = tiers[position].levels[current].item_level;
    let same = tiers[position].levels[current + 1..]
        .iter()
        .map(|row| (id, *row));
    let later = tiers[position + 1..]
        .iter()
        .flat_map(|tier| tier.levels.iter().map(move |row| (tier.id, *row)));
    Some(
        same.chain(later)
            .find(|(_, row)| row.item_level > current_level),
    )
}

pub fn next_increase(state: &mut LuaState) -> LuaResult<u32> {
    let id = u32::from_stack(state, 1)?;
    let level = u32::from_stack(state, 2)?;
    let next = find_increase(&borrow_state(state)?.vault_season.tiers, id, level);
    state.push(Val::Bool(next.is_some()));
    let result = next.flatten().map_or([Val::Nil; 3], |(id, row)| {
        [
            Val::Num(f64::from(id)),
            Val::Num(f64::from(row.level)),
            Val::Num(f64::from(row.item_level)),
        ]
    });
    for value in result {
        state.push(value)
    }
    Ok(4)
}

pub fn activity_encounters(state: &mut LuaState) -> LuaResult<u32> {
    let kind = u32::from_stack(state, 1)?;
    let index = u32::from_stack(state, 2)?;
    let rows = borrow_state(state)?
        .vault_season
        .encounters
        .iter()
        .find(|row| row.activity_type == kind && row.index == index)
        .map(|row| row.encounters.clone());
    let Some(rows) = rows else { return Ok(0) };
    let result = create_table(state);
    state.push(result);
    for (index, row) in rows.into_iter().enumerate() {
        let value = encounter_table(state, row);
        super::super::helpers::set_table_array(state, result, index as i64 + 1, value);
        state.pop();
    }
    Ok(1)
}

fn encounter_table(state: &mut LuaState, row: Encounter) -> Val {
    let result = create_table(state);
    state.push(result);
    for (key, value) in [
        ("encounterID", row.encounter_id),
        ("bestDifficulty", row.best_difficulty),
        ("uiOrder", row.ui_order),
        ("instanceID", row.instance_id),
    ] {
        table_set(state, result, key, Val::Num(f64::from(value)));
    }
    result
}

pub fn example_links(state: &mut LuaState) -> LuaResult<u32> {
    let id = u32::from_stack(state, 1)?;
    let links = borrow_state(state)?
        .vault_season
        .examples
        .iter()
        .find(|row| row.id == id)
        .map(|row| (row.hyperlink.clone(), row.upgrade_hyperlink.clone()));
    let Some((link, upgrade)) = links else {
        return Ok(0);
    };
    for link in [link, upgrade] {
        let value = create_string(state, &link);
        state.push(value);
    }
    Ok(2)
}

// WeeklyRewardsDocumentation.lua:29 (Retail and Forever).
// INFERRED: the supplied claim ID is distinct from the static activity ID.
pub fn claim_reward(state: &mut LuaState) -> LuaResult<u32> {
    let id = u32::from_stack(state, 1)?;
    let mut sim = borrow_state_mut(state)?;
    if sim.world.great_vault_can_claim && sim.vault_season.claimable_reward_ids.contains(&id) {
        sim.vault_season.last_claim_request = Some(id);
    }
    Ok(0)
}
