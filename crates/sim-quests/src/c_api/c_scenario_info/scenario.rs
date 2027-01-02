//! `C_Scenario` of Retail, PTR, Forever and Mists: one contract for all four clients.
//!
//! VERIFIED unless marked (clean room answers 347, part 1, and 349; Retail 12.1.5.70688,
//! PTR 12.1.7.70668, Forever 1.60.1.70707, Mists 5.5.4.70631).
//! Contract: `docs/specs/scenario-presentation.md`.

use super::information::{
    area_name, asked_step, current_spells, number, push_spells, related_step, step_flags,
};
use crate::c_api::ensure_namespace;
use crate::c_api::helpers::{argument_table, set_table_array};
use crate::lua_api::globals::real::stdlib_arguments::coerce_number;
use crate::lua_api::methods::{borrow_state, create_string, create_table};
use crate::lua_api::state::{ScenarioState, ScenarioStep, SimState};
use crate::lua_bridge::{stack_val, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, RustFn, Val};
use sim_base::lua_api::globals::real::usage_errors::plain_usage_error;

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
    let (scenario, area) = {
        let sim = borrow_state(state)?;
        (sim.scenario.clone(), area_name(&sim).to_owned())
    };
    if !scenario.in_scenario {
        push_info(state, &ScenarioState::default(), [Val::Nil; 3]);
        return Ok(13);
    }
    let name = create_string(state, &scenario.name);
    let area = create_string(state, &area);
    let texture_kit = match scenario.texture_kit.as_str() {
        "" => Val::Nil,
        kit => create_string(state, kit),
    };
    push_info(state, &scenario, [name, area, texture_kit]);
    Ok(13)
}

fn push_info(state: &mut LuaState, scenario: &ScenarioState, [name, area, texture_kit]: [Val; 3]) {
    state.push(name);
    push_numbers(
        state,
        [
            scenario.current_stage(),
            scenario.open_stages(),
            scenario.flags,
        ],
    );
    for value in [false, false, scenario.is_complete()] {
        state.push(Val::Bool(value));
    }
    push_numbers(state, [scenario.xp, scenario.money, scenario.scenario_type]);
    state.push(area);
    state.push(texture_kit);
    state.push(number(scenario.scenario_id));
}

/// `title, description, numCriteria, stepFailed, isBonusStep, isForCurrentStepOnly,
/// shouldShowBonusObjective, numSpells, spells, weightedProgress, rewardQuestID, widgetSetID`.
/// An argument that is not a number is ignored.
fn get_step_info(state: &mut LuaState) -> LuaResult<u32> {
    let asked = step_argument(state);
    let step = {
        let sim = borrow_state(state)?;
        asked_step(&sim.scenario, asked).map(|step| {
            (
                step.clone(),
                step_flags(&sim, step, true),
                current_spells(&sim),
            )
        })
    };
    match step {
        Some((step, flags, spells)) => push_step(state, &step, flags, &spells),
        None => push_no_step(state),
    }
    Ok(12)
}

/// The state has no weighted progress and no widget set.
fn push_step(state: &mut LuaState, step: &ScenarioStep, flags: [bool; 4], spells: &[u32]) {
    let title = create_string(state, &step.title);
    state.push(title);
    let description = create_string(state, &step.description);
    state.push(description);
    state.push(number(step.num_criteria));
    for value in flags {
        state.push(Val::Bool(value));
    }
    state.push(number(spells.len() as i32));
    push_spells(state, spells, ["spellName", "spellIcon"]);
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

/// `stepIDs = GetBonusSteps([table])`: the active bonus steps that apply to the current step.
/// An argument table is cleared and used.
fn get_bonus_steps(state: &mut LuaState) -> LuaResult<u32> {
    let step_ids = {
        let sim = borrow_state(state)?;
        let mut steps = active_bonus_steps(&sim.scenario);
        steps.retain(|step_id| applies_now(&sim, *step_id));
        steps
    };
    let table = argument_table(state, 1)?;
    for (index, step_id) in (1..).zip(step_ids) {
        set_table_array(state, table, index, number(step_id));
    }
    state.push(table);
    Ok(1)
}

/// The step ID of argument 1 by the "is number" rule of Lua: a numeric text is a number and a
/// fraction is cut. Other values are no step ID.
fn step_argument(state: &LuaState) -> Option<i32> {
    coerce_number(state, stack_val(state, 1)).map(|step_id| step_id as i32)
}

/// The reward of the step record: the current scenario has no effect.
fn get_bonus_step_reward_quest_id(state: &mut LuaState) -> LuaResult<u32> {
    let Some(step_id) = step_argument(state) else {
        return Err(plain_usage_error(
            state,
            // The native text has no closing bracket.
            "Usage: GetBonusStepRewardQuestID(stepIndex",
        ));
    };
    let quest_id = borrow_state(state)?
        .scenario
        .step(step_id)
        .and_then(|step| step.bonus_reward_quest_id)
        .unwrap_or(0);
    state.push(number(quest_id));
    Ok(1)
}

/// `{ { stepID, supersededStepID }, ... } = GetSupersededObjectives([table])`. A pair counts
/// only while the replaced step is an active bonus step and the replacing step applies.
fn get_superseded_objectives(state: &mut LuaState) -> LuaResult<u32> {
    let pairs = {
        let sim = borrow_state(state)?;
        let active = active_bonus_steps(&sim.scenario);
        let mut pairs = sim.scenario_presentation.superseded_objectives.clone();
        pairs.retain(|(step, replaced)| active.contains(replaced) && applies_now(&sim, *step));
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

/// A step applies to all steps (related step 0) or only while its related step is current.
fn applies_now(sim: &SimState, step_id: i32) -> bool {
    let related = related_step(sim, step_id);
    related == 0
        || sim
            .scenario
            .active_step()
            .is_some_and(|step| step.step_id == related)
}

fn push_numbers(state: &mut LuaState, values: [i32; 3]) {
    for value in values {
        state.push(number(value));
    }
}
