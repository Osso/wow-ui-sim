//! INFERRED Great Vault season and interaction model; numeric season data
//! comes from the host rather than invented reward scaling tables.
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, create_string, create_table, table_set,
};
use crate::lua_bridge::{FromStack, TableBuilder, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, RustFn, Val};
use serde::Deserialize;

#[derive(Debug, Default, Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct VaultSeason {
    current_period: Option<u32>,
    reward_period: Option<u32>,
    vault_access: bool,
    claimable_reward_ids: Vec<u32>,
    #[serde(skip)]
    pub last_claim_request: Option<u32>,
    #[serde(skip)]
    interacting: bool,
    retirement: Retirement,
    dungeon_runs: DungeonRuns,
    tiers: Vec<Tier>,
    encounters: Vec<ActivityEncounters>,
    examples: Vec<ExampleLinks>,
}

impl VaultSeason {
    /// INFERRED scenario catalogue from the selected 70688 activity-tier CSV rows.
    #[cfg(feature = "client-retail")]
    pub(crate) fn seed_dungeon_tiers(&mut self) {
        self.tiers = [(254, 2), (255, 23), (256, 8)]
            .into_iter()
            .map(|(id, difficulty_id)| Tier {
                id,
                difficulty_id,
                levels: Vec::new(),
            })
            .collect();
    }
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
enum Retirement {
    #[default]
    None,
    Warning,
    FinalWeek,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct DungeonRuns {
    heroic: i32,
    mythic: i32,
    mythic_plus: i32,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Tier {
    id: u32,
    difficulty_id: u32,
    levels: Vec<RewardLevel>,
}

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct RewardLevel {
    level: u32,
    item_level: u32,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct ActivityEncounters {
    activity_type: u32,
    index: u32,
    encounters: Vec<Encounter>,
}

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Encounter {
    encounter_id: u32,
    best_difficulty: u32,
    ui_order: u32,
    instance_id: u32,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct ExampleLinks {
    id: u32,
    hyperlink: String,
    upgrade_hyperlink: String,
}

fn enabled() -> bool {
    matches!(ACTIVE, ClientProfile::Retail | ClientProfile::WowForever)
}

// Both declarations: WeeklyRewardsDocumentation.lua:11,39,58,84,100,117,
// 133,169,214,232,236,245. The host's tier order defines progression.
pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    if !enabled() {
        return Ok(());
    }
    let ns = super::super::ensure_namespace(state, "C_WeeklyRewards")?;
    let methods: &[(&str, RustFn)] = &[
        ("AreRewardsForCurrentRewardPeriod", current_period),
        ("HasInteraction", has_interaction),
        ("ClaimReward", claim_reward),
        ("OnUIInteract", interact),
        ("CloseInteraction", close),
        ("ShouldShowRetirementMessage", retirement_warning),
        ("ShouldShowFinalRetirementMessage", final_retirement_warning),
        ("GetNumCompletedDungeonRuns", dungeon_runs),
        ("GetDifficultyIDForActivityTier", difficulty),
        ("GetNextActivitiesIncrease", next_increase),
        ("GetActivityEncounterInfo", activity_encounters),
        ("GetExampleRewardItemHyperlinks", example_links),
        (
            "GetItemHyperlink",
            super::super::c_tooltip_info_weekly::item_hyperlink,
        ),
    ];
    for (name, method) in methods {
        table_set_rust_fn_static(state, ns, name, *method)?;
    }
    Ok(())
}

pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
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

fn current_period(state: &mut LuaState) -> LuaResult<u32> {
    let value = {
        let sim = borrow_state(state)?;
        let vault = &sim.vault_season;
        vault.current_period.is_some() && vault.reward_period == vault.current_period
    };
    state.push(Val::Bool(value));
    Ok(1)
}

fn has_interaction(state: &mut LuaState) -> LuaResult<u32> {
    let value = borrow_state(state)?.vault_season.interacting;
    state.push(Val::Bool(value));
    Ok(1)
}

fn interact(state: &mut LuaState) -> LuaResult<u32> {
    let mut sim = borrow_state_mut(state)?;
    sim.vault_season.interacting = sim.vault_season.vault_access;
    Ok(0)
}

fn close(state: &mut LuaState) -> LuaResult<u32> {
    borrow_state_mut(state)?.vault_season.interacting = false;
    Ok(0)
}

fn retirement_warning(state: &mut LuaState) -> LuaResult<u32> {
    let value = matches!(
        borrow_state(state)?.vault_season.retirement,
        Retirement::Warning
    );
    state.push(Val::Bool(value));
    Ok(1)
}

fn final_retirement_warning(state: &mut LuaState) -> LuaResult<u32> {
    let value = matches!(
        borrow_state(state)?.vault_season.retirement,
        Retirement::FinalWeek
    );
    state.push(Val::Bool(value));
    Ok(1)
}

// INFERRED Retail 70688 local projection publishes three signed integer counts.
// Computation and period boundaries are supplied by the host, not inferred from it.
fn dungeon_runs(state: &mut LuaState) -> LuaResult<u32> {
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

fn difficulty(state: &mut LuaState) -> LuaResult<u32> {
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

fn next_increase(state: &mut LuaState) -> LuaResult<u32> {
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

fn activity_encounters(state: &mut LuaState) -> LuaResult<u32> {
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

fn example_links(state: &mut LuaState) -> LuaResult<u32> {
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
fn claim_reward(state: &mut LuaState) -> LuaResult<u32> {
    let id = u32::from_stack(state, 1)?;
    let mut sim = borrow_state_mut(state)?;
    if sim.world.great_vault_can_claim && sim.vault_season.claimable_reward_ids.contains(&id) {
        sim.vault_season.last_claim_request = Some(id);
    }
    Ok(0)
}
