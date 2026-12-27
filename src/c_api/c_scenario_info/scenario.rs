//! `C_Scenario` of Retail, PTR, Forever and Mists: one contract for all four clients.
//!
//! VERIFIED unless marked (clean room answer 347, part 1; Retail 12.1.5.70688,
//! PTR 12.1.7.70668, Forever 1.60.1.70707, Mists 5.5.4.70631).
//! Contract: `docs/specs/scenario-presentation.md`.

use crate::c_api::challenge_run::step_failed;
use crate::c_api::ensure_namespace;
use crate::c_api::helpers::{argument_table, set_table_array};
use crate::lua_api::methods::{borrow_state, create_string, create_table, table_set_static};
use crate::lua_api::state::{ScenarioState, ScenarioStep, SimState};
use crate::lua_bridge::{stack_val, table_set_rust_fn_static};
use crate::spell_lookup;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, RustFn, Val, runtime_error};

/// The type of the Scenario table that `TreatScenarioAsDungeon` tests.
const DUNGEON_SCENARIO_TYPE: i32 = 3;

/// The area name when the scenario has no area record.
const NO_AREA_NAME: &str = "UNKNOWN";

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
        (
            sim.scenario.clone(),
            sim.scenario_presentation.area_name.clone(),
        )
    };
    if !scenario.in_scenario {
        push_info(state, &ScenarioState::default(), [Val::Nil; 3]);
        return Ok(13);
    }
    let name = create_string(state, &scenario.name);
    let area = create_string(state, area.as_deref().unwrap_or(NO_AREA_NAME));
    let texture_kit = match scenario.texture_kit.as_str() {
        "" => Val::Nil,
        kit => create_string(state, kit),
    };
    push_info(state, &scenario, [name, area, texture_kit]);
    Ok(13)
}

fn push_info(state: &mut LuaState, scenario: &ScenarioState, [name, area, texture_kit]: [Val; 3]) {
    let completed = is_complete(scenario);
    let stages = if completed { 0 } else { scenario.num_steps };
    state.push(name);
    push_numbers(state, [current_stage(scenario), stages, scenario.flags]);
    for value in [false, false, completed] {
        state.push(Val::Bool(value));
    }
    push_numbers(state, [scenario.xp, scenario.money, scenario.scenario_type]);
    state.push(area);
    state.push(texture_kit);
    state.push(number(scenario.scenario_id));
}

/// The step order plus 1, or 0 without a current step. INFERRED: the step IDs give the order.
fn current_stage(scenario: &ScenarioState) -> i32 {
    let mut stages = scenario.stage_ids().into_iter();
    stages
        .position(|step_id| scenario.in_scenario && step_id == scenario.current_step)
        .map_or(0, |order| order as i32 + 1)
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
/// An argument that is not a number is ignored.
fn get_step_info(state: &mut LuaState) -> LuaResult<u32> {
    let requested = stack_val(state, 1);
    let step = {
        let sim = borrow_state(state)?;
        let step = match requested {
            Val::Num(id) => step_by_id(&sim.scenario, id as i32),
            _ => current_step(&sim.scenario),
        };
        step.map(|step| (step.clone(), step_flags(&sim, step), current_spells(&sim)))
    };
    match step {
        Some((step, flags, spells)) => push_step(state, &step, flags, &spells),
        None => push_no_step(state),
    }
    Ok(12)
}

/// Results 4 to 7. The last three are false for a step that is not a bonus step.
/// The state has no server list of hidden bonus steps, thus result 7 is that of the others.
fn step_flags(sim: &SimState, step: &ScenarioStep) -> [bool; 4] {
    let bonus = step.is_bonus_step;
    let related = related_step(sim, step.step_id);
    let for_current = current_step(&sim.scenario).is_some_and(|step| step.step_id == related);
    [
        step_failed(sim, step.step_id),
        bonus,
        bonus && for_current,
        bonus,
    ]
}

/// The spells of the current step, also when the caller asks for a different step.
fn current_spells(sim: &SimState) -> Vec<u32> {
    let spells = &sim.scenario_presentation.step_spells;
    current_step(&sim.scenario)
        .and_then(|step| spells.get(&step.step_id))
        .cloned()
        .unwrap_or_default()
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
    push_spells(state, spells);
    state.push(Val::Nil);
    state.push(number(step.bonus_reward_quest_id.unwrap_or(0)));
    state.push(Val::Nil);
}

/// An array of `{ spellID, name, icon }`; it stays on the stack.
fn push_spells(state: &mut LuaState, spells: &[u32]) {
    let table = create_table(state);
    state.push(table);
    for (index, &spell_id) in (1..).zip(spells) {
        let row = create_table(state);
        set_table_array(state, table, index, row);
        table_set_static(state, row, "spellID", Val::Num(f64::from(spell_id)));
        let name = spell_lookup::get_spell_name(spell_id).unwrap_or_default();
        let name = create_string(state, name);
        table_set_static(state, row, "name", name);
        if let Some(icon) = spell_lookup::get_spell_icon(spell_id) {
            table_set_static(state, row, "icon", Val::Num(f64::from(icon)));
        }
    }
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
    related == 0 || current_step(&sim.scenario).is_some_and(|step| step.step_id == related)
}

fn related_step(sim: &SimState, step_id: i32) -> i32 {
    let related = &sim.scenario_presentation.related_steps;
    related.get(&step_id).copied().unwrap_or(0)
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
