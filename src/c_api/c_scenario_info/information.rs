//! The scenario and step records that `C_Scenario` and `C_ScenarioInfo` share.
//!
//! VERIFIED unless marked (clean room answers 347, part 1, and 349).
//! Contract: `docs/specs/scenario-presentation.md`.

use crate::c_api::challenge_run::step_failed;
use crate::c_api::helpers::set_table_array;
use crate::client_profile::ACTIVE;
use crate::lua_api::globals::real::stdlib_arguments::coerce_number;
use crate::lua_api::methods::{borrow_state, create_string, create_table, table_set_static};
use crate::lua_api::state::{ScenarioState, ScenarioStep, SimState};
use crate::lua_bridge::stack_val;
use crate::spell_lookup;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

/// The area name when the scenario has no area record.
const NO_AREA_NAME: &str = "UNKNOWN";

/// `C_ScenarioInfo.GetScenarioInfo([stepID])`; no values outside a scenario.
pub(crate) fn get_scenario_info(state: &mut LuaState) -> LuaResult<u32> {
    let (scenario, area) = {
        let sim = borrow_state(state)?;
        (sim.scenario.clone(), area_name(&sim).to_owned())
    };
    let stage = scenario.in_scenario.then(|| asked_stage(state, &scenario));
    let Some([current_stage, stages]) = stage.flatten() else {
        return Ok(0);
    };
    let table = create_table(state);
    state.push(table);
    set_text(state, table, "name", &scenario.name);
    set_text(state, table, "area", &area);
    set_text(state, table, "uiTextureKit", &scenario.texture_kit);
    for (key, value) in [
        ("currentStage", current_stage),
        ("numStages", stages),
        ("flags", scenario.flags),
        ("xp", scenario.xp),
        ("money", scenario.money),
        ("type", scenario.scenario_type),
        ("scenarioID", scenario.scenario_id),
    ] {
        table_set_static(state, table, key, number(value));
    }
    let complete = Val::Bool(scenario.is_complete());
    table_set_static(state, table, "isComplete", complete);
    Ok(1)
}

/// The stage and the number of stages. A step ID gives its own stage and the full number, also
/// in a complete scenario; Mists has no such argument. INFERRED: an unknown step has no record.
fn asked_stage(state: &LuaState, scenario: &ScenarioState) -> Option<[i32; 2]> {
    let asked = ACTIVE.shares_retail_12_api().then(|| step_argument(state));
    let Some(step_id) = asked.flatten() else {
        return Some([scenario.current_stage(), scenario.open_stages()]);
    };
    step_by_id(scenario, step_id)?;
    Some([scenario.stage_of(step_id), scenario.num_steps])
}

/// `C_ScenarioInfo.GetScenarioStepInfo([stepID])`; no values without the step.
/// INFERRED: the fields have the values of `C_Scenario.GetStepInfo`.
pub(crate) fn get_scenario_step_info(state: &mut LuaState) -> LuaResult<u32> {
    let asked = step_argument(state);
    let step = {
        let sim = borrow_state(state)?;
        let step = asked_step(&sim.scenario, asked).filter(|_| sim.scenario.in_scenario);
        step.map(|step| (step.clone(), step_flags(&sim, step), current_spells(&sim)))
    };
    let Some((step, flags, spells)) = step else {
        return Ok(0);
    };
    let table = create_table(state);
    state.push(table);
    push_spells(state, &spells, ["name", "icon"]);
    let spells = state.pop();
    table_set_static(state, table, "spells", spells);
    set_step_fields(state, table, &step, flags);
    Ok(1)
}

fn set_step_fields(state: &mut LuaState, table: Val, step: &ScenarioStep, flags: [bool; 4]) {
    set_text(state, table, "title", &step.title);
    set_text(state, table, "description", &step.description);
    for (key, value) in [
        ("stepID", step.step_id),
        ("numCriteria", step.num_criteria),
        ("rewardQuestID", step.bonus_reward_quest_id.unwrap_or(0)),
    ] {
        table_set_static(state, table, key, number(value));
    }
    let keys = [
        "stepFailed",
        "isBonusStep",
        "isForCurrentStepOnly",
        "shouldShowBonusObjective",
    ];
    for (key, value) in keys.into_iter().zip(flags) {
        table_set_static(state, table, key, Val::Bool(value));
    }
}

fn set_text(state: &mut LuaState, table: Val, key: &'static str, text: &str) {
    let text = create_string(state, text);
    table_set_static(state, table, key, text);
}

/// The step ID of argument 1 by the "is number" rule of Lua: a numeric text is a number and a
/// fraction is cut. Other values are no step ID.
pub(super) fn step_argument(state: &LuaState) -> Option<i32> {
    coerce_number(state, stack_val(state, 1)).map(|step_id| step_id as i32)
}

pub(super) fn asked_step(scenario: &ScenarioState, step_id: Option<i32>) -> Option<&ScenarioStep> {
    match step_id {
        Some(step_id) => step_by_id(scenario, step_id),
        None => current_step(scenario),
    }
}

pub(super) fn area_name(sim: &SimState) -> &str {
    let area = sim.scenario_presentation.area_name.as_deref();
    area.unwrap_or(NO_AREA_NAME)
}

/// Failed, bonus step, for the current step only, shows the bonus objective. The last two are
/// false for a step that is not a bonus step. The state has no server list of hidden bonus
/// steps, thus the last value is that of the others.
pub(super) fn step_flags(sim: &SimState, step: &ScenarioStep) -> [bool; 4] {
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
pub(super) fn current_spells(sim: &SimState) -> Vec<u32> {
    let spells = &sim.scenario_presentation.step_spells;
    current_step(&sim.scenario)
        .and_then(|step| spells.get(&step.step_id))
        .cloned()
        .unwrap_or_default()
}

/// An array of `{ spellID, <name>, <icon> }`; it stays on the stack. The name is empty without a
/// name record.
pub(super) fn push_spells(
    state: &mut LuaState,
    spells: &[u32],
    [name_key, icon_key]: [&'static str; 2],
) {
    let table = create_table(state);
    state.push(table);
    for (index, &spell_id) in (1..).zip(spells) {
        let row = create_table(state);
        set_table_array(state, table, index, row);
        table_set_static(state, row, "spellID", Val::Num(f64::from(spell_id)));
        let name = spell_lookup::get_spell_name(spell_id).unwrap_or_default();
        let name = create_string(state, name);
        table_set_static(state, row, name_key, name);
        if let Some(icon) = spell_lookup::get_spell_icon(spell_id) {
            table_set_static(state, row, icon_key, Val::Num(f64::from(icon)));
        }
    }
}

pub(super) fn related_step(sim: &SimState, step_id: i32) -> i32 {
    let related = &sim.scenario_presentation.related_steps;
    related.get(&step_id).copied().unwrap_or(0)
}

pub(super) fn current_step(scenario: &ScenarioState) -> Option<&ScenarioStep> {
    let current = scenario.in_scenario.then_some(scenario.current_step)?;
    step_by_id(scenario, current)
}

pub(super) fn step_by_id(scenario: &ScenarioState, step_id: i32) -> Option<&ScenarioStep> {
    scenario.steps.iter().find(|step| step.step_id == step_id)
}

pub(super) fn number(value: i32) -> Val {
    Val::Num(f64::from(value))
}
