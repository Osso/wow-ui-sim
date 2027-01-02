use super::inputs::{array, decode, field};
use crate::client_profile::ACTIVE;
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, create_string, create_table, table_get, table_set_static,
};
use crate::lua_api::state::ScenarioStep;
use crate::lua_bridge::{FromStack, stack_val, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
pub(crate) use sim_base::c_api::challenge_run::scenario::Criterion;

const NUMBERS: [&str; 8] = [
    "criteriaType",
    "quantity",
    "totalQuantity",
    "flags",
    "assetID",
    "criteriaID",
    "duration",
    "elapsed",
];
const CRITERIA_ID_INDEX: usize = 5;
const FLAGS: [&str; 4] = ["completed", "failed", "isWeightedProgress", "isFormatted"];

fn decode_criterion(state: &mut LuaState, row: Val) -> LuaResult<Criterion> {
    let mut numbers = [0.0; 8];
    for (index, name) in NUMBERS.iter().enumerate() {
        numbers[index] = if *name == "criteriaID" {
            field(state, row, name)?
        } else {
            field::<Option<f64>>(state, row, name)?.unwrap_or(0.0)
        };
        if !numbers[index].is_finite() {
            return Err(rilua::runtime_error("criteria numbers must be finite"));
        }
    }
    let mut flags = [false; 4];
    for (index, name) in FLAGS.iter().enumerate() {
        flags[index] = field::<Option<bool>>(state, row, name)?.unwrap_or(false);
    }
    Ok(Criterion {
        description: field(state, row, "description")?,
        quantity_string: field(state, row, "quantityString")?,
        numbers,
        flags,
    })
}

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    let ns = crate::c_api::ensure_namespace(state, "C_ScenarioInfo")?;
    table_set_rust_fn_static(state, ns, "GetCriteriaInfo", current_criterion)?;
    table_set_rust_fn_static(state, ns, "GetCriteriaInfoByStep", step_criterion)?;
    // Era and Anniversary have no `C_Scenario`.
    if !ACTIVE.is_vanilla_client() {
        let scenario = crate::c_api::ensure_namespace(state, "C_Scenario")?;
        table_set_rust_fn_static(state, scenario, "ShouldShowCriteria", should_show_criteria)?;
    }
    Ok(())
}

/// Native `C_Scenario.ShouldShowCriteria`: one process-wide cached flag, default true. A
/// change of the scenario ID sets it to true again; leaving does not. The simulator stores
/// the same flag per environment; admin input supplies it.
fn should_show_criteria(state: &mut LuaState) -> LuaResult<u32> {
    let shown = !borrow_state(state)?.challenge_run.criteria_hidden;
    state.push(Val::Bool(shown));
    Ok(1)
}

pub(super) fn set_criteria_shown(state: &mut LuaState) -> LuaResult<u32> {
    let shown = bool::from_stack(state, 1)?;
    store_criteria_shown(state, shown)?;
    Ok(0)
}

/// `SCENARIO_CRITERIA_SHOW_STATE_UPDATE` fires only on a change.
fn store_criteria_shown(state: &mut LuaState, shown: bool) -> LuaResult<()> {
    let was_shown = {
        let run = &mut borrow_state_mut(state)?.challenge_run;
        !std::mem::replace(&mut run.criteria_hidden, !shown)
    };
    if was_shown == shown {
        return Ok(());
    }
    fire_criteria_shown(state, shown)
}

fn fire_criteria_shown(state: &mut LuaState, shown: bool) -> LuaResult<()> {
    dispatch_event_now(
        state,
        "SCENARIO_CRITERIA_SHOW_STATE_UPDATE",
        &[Val::Bool(shown)],
    )
}

/// A new scenario ID shows the criteria again. Returns true if they were hidden.
fn show_criteria_of_new_scenario(state: &mut LuaState, old_scenario_id: i32) -> LuaResult<bool> {
    let mut sim = borrow_state_mut(state)?;
    if sim.scenario.scenario_id == old_scenario_id {
        return Ok(false);
    }
    Ok(std::mem::take(&mut sim.challenge_run.criteria_hidden))
}

/// The step of the player: `None` outside a scenario.
fn active_step(state: &LuaState) -> LuaResult<Option<i32>> {
    let scenario = &borrow_state(state)?.scenario;
    Ok(scenario.in_scenario.then_some(scenario.current_step))
}

/// Stands for one full state message of the server. All state is stored before the first event;
/// then each criterion has its event, also without a change of its data (clean room answer 349).
pub(super) fn set_criteria(state: &mut LuaState) -> LuaResult<u32> {
    let row = stack_val(state, 1);
    let rows = array(state, stack_val(state, 2))?;
    let criteria = rows
        .into_iter()
        .map(|row| decode_criterion(state, row))
        .collect::<LuaResult<Vec<_>>>()?;
    let spells = decode_spells(state, row)?;
    let step = ScenarioStep {
        step_id: field(state, row, "stepID")?,
        title: field(state, row, "title")?,
        description: field(state, row, "description")?,
        num_criteria: criteria.len() as i32,
        completed: false,
        is_bonus_step: false,
        bonus_reward_quest_id: None,
    };
    let old_step = active_step(state)?;
    let old_scenario_id = borrow_state(state)?.scenario.scenario_id;
    update_scenario_metadata(state, row)?;
    let criteria_ids = criteria_ids(&criteria);
    let has_spells = spells.is_some();
    if let Some(spells) = spells {
        let presentation = &mut borrow_state_mut(state)?.scenario_presentation;
        presentation.step_spells.insert(step.step_id, spells);
    }
    store_criteria(state, step, criteria)?;
    let criteria_reappear = show_criteria_of_new_scenario(state, old_scenario_id)?;
    let step_changed = active_step(state)? != old_step;
    fire_state_message(state, &criteria_ids, step_changed)?;
    if criteria_reappear {
        fire_criteria_shown(state, true)?;
    }
    if has_spells {
        dispatch_event_now(state, "SCENARIO_SPELL_UPDATE", &[])?;
    }
    Ok(0)
}

/// The optional `spells` array of spell IDs; without it the step keeps its spells.
fn decode_spells(state: &mut LuaState, row: Val) -> LuaResult<Option<Vec<u32>>> {
    let value = table_get(state, row, "spells");
    if value == Val::Nil {
        return Ok(None);
    }
    let ids = array(state, value)?;
    let ids = ids.into_iter().map(|id| decode(state, id));
    ids.collect::<LuaResult<Vec<u32>>>().map(Some)
}

fn criteria_ids(criteria: &[Criterion]) -> Vec<f64> {
    let ids = criteria.iter().map(|row| row.numbers[CRITERIA_ID_INDEX]);
    ids.collect()
}

fn fire_state_message(
    state: &mut LuaState,
    criteria_ids: &[f64],
    step_changed: bool,
) -> LuaResult<()> {
    for &id in criteria_ids {
        dispatch_event_now(state, "SCENARIO_CRITERIA_UPDATE", &[Val::Num(id)])?;
    }
    dispatch_event_now(state, "SCENARIO_UPDATE", &[Val::Bool(step_changed)])
}

fn update_scenario_metadata(state: &mut LuaState, row: Val) -> LuaResult<()> {
    let name = field::<Option<String>>(state, row, "scenarioName")?;
    let scenario_id = field::<Option<i32>>(state, row, "scenarioID")?;
    let scenario_type = field::<Option<i32>>(state, row, "scenarioType")?;
    let flags = field::<Option<i32>>(state, row, "flags")?;
    let xp = field::<Option<i32>>(state, row, "xp")?;
    let money = field::<Option<i32>>(state, row, "money")?;
    let texture_kit = field::<Option<String>>(state, row, "textureKit")?;
    let mut sim = borrow_state_mut(state)?;
    let scenario = &mut sim.scenario;
    if let Some(name) = name {
        scenario.name = name;
    }
    if let Some(id) = scenario_id {
        scenario.scenario_id = id;
    }
    if let Some(kind) = scenario_type {
        scenario.scenario_type = kind;
    }
    if let Some(flags) = flags {
        scenario.flags = flags;
    }
    if let Some(xp) = xp {
        scenario.xp = xp;
    }
    if let Some(money) = money {
        scenario.money = money;
    }
    if let Some(texture_kit) = texture_kit {
        scenario.texture_kit = texture_kit;
    }
    Ok(())
}

fn store_criteria(state: &LuaState, step: ScenarioStep, criteria: Vec<Criterion>) -> LuaResult<()> {
    let mut sim = borrow_state_mut(state)?;
    sim.challenge_run.criteria.insert(step.step_id, criteria);
    sim.scenario.current_step = step.step_id;
    sim.scenario.in_scenario = true;
    sim.scenario.steps.retain(|old| old.step_id != step.step_id);
    sim.scenario.steps.push(step);
    sim.scenario.num_steps = sim.scenario.stage_ids().len() as i32;
    Ok(())
}

fn current_criterion(state: &mut LuaState) -> LuaResult<u32> {
    let index = i32::from_stack(state, 1)?;
    let step = borrow_state(state)?.scenario.current_step;
    push_criterion(state, step, index)
}

fn step_criterion(state: &mut LuaState) -> LuaResult<u32> {
    let step = i32::from_stack(state, 1)?;
    let index = i32::from_stack(state, 2)?;
    push_criterion(state, step, index)
}

fn push_criterion(state: &mut LuaState, step: i32, index: i32) -> LuaResult<u32> {
    let row = {
        let sim = borrow_state(state)?;
        usize::try_from(index.saturating_sub(1))
            .ok()
            .and_then(|index| sim.challenge_run.criteria.get(&step)?.get(index).cloned())
    };
    let Some(row) = row.filter(|_| index > 0) else {
        return Ok(0);
    };
    let table = create_table(state);
    state.push(table);
    let text = create_string(state, &row.description);
    table_set_static(state, table, "description", text);
    let text = create_string(state, &row.quantity_string);
    table_set_static(state, table, "quantityString", text);
    for (name, value) in NUMBERS.into_iter().zip(row.numbers) {
        table_set_static(state, table, name, Val::Num(value));
    }
    for (name, value) in FLAGS.into_iter().zip(row.flags) {
        table_set_static(state, table, name, Val::Bool(value));
    }
    Ok(1)
}
