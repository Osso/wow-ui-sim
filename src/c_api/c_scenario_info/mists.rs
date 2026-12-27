//! `C_Scenario` of Mists 5.5.4: exact result counts and the results outside a scenario.
//!
//! VERIFIED unless marked (clean room answer 345, part 3; build 5.5.4.70631).
//! Contract: `docs/specs/scenario-presentation.md`.

use crate::c_api::ensure_namespace;
use crate::c_api::helpers::{argument_table, set_table_array};
use crate::lua_api::methods::{borrow_state, create_string, create_table};
use crate::lua_api::state::{ScenarioState, ScenarioStep};
use crate::lua_bridge::{FromStack, stack_val, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, RustFn, Val, runtime_error};

/// The type of the Scenario table that `TreatScenarioAsDungeon` tests.
const DUNGEON_SCENARIO_TYPE: i32 = 3;

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    let namespace = ensure_namespace(state, "C_Scenario")?;
    let functions: [(&'static str, RustFn); 7] = [
        ("GetInfo", get_info),
        ("GetStepInfo", get_step_info),
        ("IsInScenario", is_in_scenario),
        ("TreatScenarioAsDungeon", treat_as_dungeon),
        ("GetBonusSteps", get_bonus_steps),
        ("GetBonusStepRewardQuestID", get_bonus_step_reward_quest_id),
        ("GetSupersededObjectives", get_superseded_objectives),
    ];
    for (name, function) in functions {
        table_set_rust_fn_static(state, namespace, name, function)?;
    }
    Ok(())
}

/// `name, currentStage, numStages, flags, false, false, completed, xp, money, scenarioType,
/// areaName, textureKit, scenarioID`. Results 5 and 6 are constants.
fn get_info(state: &mut LuaState) -> LuaResult<u32> {
    let scenario = borrow_state(state)?.scenario.clone();
    if !scenario.in_scenario {
        push_info(state, Val::Nil, &ScenarioState::default(), Val::Nil);
        return Ok(13);
    }
    let name = create_string(state, &scenario.name);
    let texture_kit = match scenario.texture_kit.as_str() {
        "" => Val::Nil,
        kit => create_string(state, kit),
    };
    push_info(state, name, &scenario, texture_kit);
    Ok(13)
}

fn push_info(state: &mut LuaState, name: Val, scenario: &ScenarioState, texture_kit: Val) {
    let completed = is_complete(scenario);
    let stage = if current_step(scenario).is_some() {
        scenario.current_step
    } else {
        0
    };
    let stages = if completed { 0 } else { scenario.num_steps };
    state.push(name);
    push_numbers(state, [stage, stages, scenario.flags]);
    for value in [false, false, completed] {
        state.push(Val::Bool(value));
    }
    push_numbers(state, [scenario.xp, scenario.money, scenario.scenario_type]);
    // The scenario state has no area name.
    state.push(Val::Nil);
    state.push(texture_kit);
    state.push(number(scenario.scenario_id));
}

/// INFERRED: a scenario is complete when all its stages are. Bonus steps do not count.
fn is_complete(scenario: &ScenarioState) -> bool {
    let mut stages = scenario
        .steps
        .iter()
        .filter(|step| !step.is_bonus_step)
        .peekable();
    stages.peek().is_some() && stages.all(|step| step.completed)
}

/// `title, description, numCriteria, stepFailed, isBonusStep, isForCurrentStepOnly,
/// shouldShowBonusObjective, numSpells, spells, weightedProgress, rewardQuestID, widgetSetID`.
fn get_step_info(state: &mut LuaState) -> LuaResult<u32> {
    let requested = Option::<i32>::from_stack(state, 1)?;
    let step = {
        let scenario = &borrow_state(state)?.scenario;
        match requested {
            Some(id) => step_by_id(scenario, id).cloned(),
            None => current_step(scenario).cloned(),
        }
    };
    match step {
        Some(step) => push_step(state, &step),
        None => push_no_step(state),
    }
    Ok(12)
}

/// The state has no failed step, spells, weighted progress or widget set.
fn push_step(state: &mut LuaState, step: &ScenarioStep) {
    let title = create_string(state, &step.title);
    state.push(title);
    let description = create_string(state, &step.description);
    state.push(description);
    state.push(number(step.num_criteria));
    // INFERRED: each bonus step of the list shows its objective.
    for value in [false, step.is_bonus_step, false, step.is_bonus_step] {
        state.push(Val::Bool(value));
    }
    state.push(number(0));
    let spells = create_table(state);
    state.push(spells);
    state.push(Val::Nil);
    state.push(number(step.bonus_reward_quest_id.unwrap_or(0)));
    state.push(Val::Nil);
}

fn push_no_step(state: &mut LuaState) {
    state.push(Val::Nil);
    state.push(Val::Nil);
    state.push(number(0));
    for _ in 0..4 {
        state.push(Val::Bool(false));
    }
    state.push(number(0));
    for _ in 0..4 {
        state.push(Val::Nil);
    }
}

fn is_in_scenario(state: &mut LuaState) -> LuaResult<u32> {
    let in_scenario = borrow_state(state)?.scenario.in_scenario;
    state.push(Val::Bool(in_scenario));
    Ok(1)
}

fn treat_as_dungeon(state: &mut LuaState) -> LuaResult<u32> {
    let is_dungeon = {
        let scenario = &borrow_state(state)?.scenario;
        scenario.in_scenario && scenario.scenario_type == DUNGEON_SCENARIO_TYPE
    };
    state.push(Val::Bool(is_dungeon));
    Ok(1)
}

/// `stepIDs = GetBonusSteps([table])`. An argument table is cleared and used.
fn get_bonus_steps(state: &mut LuaState) -> LuaResult<u32> {
    let step_ids = active_bonus_steps(&borrow_state(state)?.scenario);
    let table = argument_table(state, 1)?;
    for (index, step_id) in (1..).zip(step_ids) {
        set_table_array(state, table, index, number(step_id));
    }
    state.push(table);
    Ok(1)
}

/// The reward of the step record: the current scenario has no effect.
fn get_bonus_step_reward_quest_id(state: &mut LuaState) -> LuaResult<u32> {
    let Val::Num(step_id) = stack_val(state, 1) else {
        return Err(runtime_error(
            "Usage: C_Scenario.GetBonusStepRewardQuestID(stepID)",
        ));
    };
    let quest_id = step_by_id(&borrow_state(state)?.scenario, step_id as i32)
        .and_then(|step| step.bonus_reward_quest_id)
        .unwrap_or(0);
    state.push(number(quest_id));
    Ok(1)
}

/// `{ { stepID, supersededStepID }, ... } = GetSupersededObjectives([table])`. A pair counts
/// only while the replaced step is an active bonus step.
fn get_superseded_objectives(state: &mut LuaState) -> LuaResult<u32> {
    let pairs = {
        let sim = borrow_state(state)?;
        let active = active_bonus_steps(&sim.scenario);
        let mut pairs = sim.scenario_presentation.superseded_objectives.clone();
        pairs.retain(|(_, replaced)| active.contains(replaced));
        pairs
    };
    let table = argument_table(state, 1)?;
    for (index, (step_id, replaced)) in (1..).zip(pairs) {
        let row = create_table(state);
        set_table_array(state, row, 1, number(step_id));
        set_table_array(state, row, 2, number(replaced));
        set_table_array(state, table, index, row);
    }
    state.push(table);
    Ok(1)
}

fn active_bonus_steps(scenario: &ScenarioState) -> Vec<i32> {
    let steps = scenario.steps.iter();
    steps
        .filter(|step| scenario.in_scenario && step.is_bonus_step)
        .map(|step| step.step_id)
        .collect()
}

fn current_step(scenario: &ScenarioState) -> Option<&ScenarioStep> {
    let current = scenario.in_scenario.then_some(scenario.current_step)?;
    step_by_id(scenario, current)
}

fn step_by_id(scenario: &ScenarioState, step_id: i32) -> Option<&ScenarioStep> {
    scenario.steps.iter().find(|step| step.step_id == step_id)
}

fn push_numbers(state: &mut LuaState, values: [i32; 3]) {
    for value in values {
        state.push(number(value));
    }
}

fn number(value: i32) -> Val {
    Val::Num(f64::from(value))
}
