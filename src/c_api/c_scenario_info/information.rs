//! The scenario and step records that `C_Scenario` and `C_ScenarioInfo` share.
//!
//! VERIFIED unless marked (clean room answers 347, part 1, 349 and 350).
//! Contract: `docs/specs/scenario-presentation.md`.

use crate::c_api::challenge_run::step_failed;
use crate::c_api::helpers::set_table_array;
use crate::c_api::number_argument::{NumberKind, read_usage_number};
use crate::lua_api::globals::real::stdlib_arguments::coerce_number;
use crate::lua_api::methods::{borrow_state, create_string, create_table, table_set_static};
use crate::lua_api::state::{ScenarioState, ScenarioStep, SimState};
use crate::lua_bridge::stack_val;
use crate::spell_lookup;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

/// The area name when the scenario has no area record.
const NO_AREA_NAME: &str = "UNKNOWN";
const STEP_INFO_USAGE: &str =
    "Usage: local scenarioStepInfo = C_ScenarioInfo.GetScenarioStepInfo([scenarioStepID])";

/// `C_ScenarioInfo.GetScenarioInfo()`; no values outside a scenario. It ignores its argument.
pub(crate) fn get_scenario_info(state: &mut LuaState) -> LuaResult<u32> {
    let (scenario, area) = {
        let sim = borrow_state(state)?;
        (sim.scenario.clone(), area_name(&sim).to_owned())
    };
    if !scenario.in_scenario {
        return Ok(0);
    }
    let table = create_table(state);
    state.push(table);
    set_text(state, table, "name", &scenario.name);
    set_text(state, table, "area", &area);
    set_text(state, table, "uiTextureKit", &scenario.texture_kit);
    for (key, value) in [
        ("currentStage", scenario.current_stage()),
        ("numStages", scenario.open_stages()),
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

/// `C_ScenarioInfo.GetScenarioStepInfo([stepID])`; no values without the step.
pub(crate) fn get_scenario_step_info(state: &mut LuaState) -> LuaResult<u32> {
    let asked = match stack_val(state, 1) {
        Val::Nil => None,
        _ => Some(read_usage_number(state, 1, NumberKind::Int32, STEP_INFO_USAGE)?.trunc() as i32),
    };
    let step = {
        let sim = borrow_state(state)?;
        let step = asked_step(&sim.scenario, asked).filter(|_| sim.scenario.in_scenario);
        step.map(|step| {
            (
                step.clone(),
                step_flags(&sim, step, false),
                current_spells(&sim),
            )
        })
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
/// false for a step that is not a bonus step. The last one is the server entry of the step, or
/// `shown_without_entry`, which is different in the two functions.
pub(super) fn step_flags(
    sim: &SimState,
    step: &ScenarioStep,
    shown_without_entry: bool,
) -> [bool; 4] {
    let bonus = step.is_bonus_step;
    let entries = &sim.scenario_presentation.shown_bonus_steps;
    let shown = entries.get(&step.step_id).copied();
    let related = related_step(sim, step.step_id);
    let for_current = current_step(&sim.scenario).is_some_and(|step| step.step_id == related);
    [
        step_failed(sim, step.step_id),
        bonus,
        bonus && for_current,
        bonus && shown.unwrap_or(shown_without_entry),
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
