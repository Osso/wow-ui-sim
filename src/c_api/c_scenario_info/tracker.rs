//! Shared tracker projection. PTR 70493 consumes the same active fields at
//! Blizzard_ScenarioObjectiveTracker.lua:183,202. Its inactive tuple is preserved.
use crate::c_api::ensure_namespace;
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::methods::{borrow_state, create_string};
use crate::lua_api::state::ScenarioStep;
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

/// INFERRED: Mists keeps the inactive tuples of PTR 70493 until its own are known.
const HAS_ZERO_INACTIVE_TUPLES: bool = matches!(ACTIVE, ClientProfile::Ptr | ClientProfile::Mists);

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    let scenario = ensure_namespace(state, "C_Scenario")?;
    table_set_rust_fn_static(state, scenario, "GetInfo", get_scenario_info)?;
    table_set_rust_fn_static(state, scenario, "IsInScenario", is_in_scenario)?;
    table_set_rust_fn_static(state, scenario, "GetStepInfo", get_step_info)
}

#[derive(Default)]
struct ScenarioInfoSnapshot {
    in_scenario: bool,
    name: String,
    current_step: i32,
    num_steps: i32,
    flags: i32,
    xp: i32,
    money: i32,
    scenario_type: i32,
    texture_kit: String,
    scenario_id: i32,
}

/// INFERRED from the selected objective tracker; native evidence is pending R88dh.
fn get_scenario_info(state: &mut LuaState) -> LuaResult<u32> {
    let snapshot = read_scenario_info(state)?;
    push_scenario_info(state, snapshot);
    Ok(13)
}

fn read_scenario_info(state: &LuaState) -> LuaResult<ScenarioInfoSnapshot> {
    let scenario = &borrow_state(state)?.scenario;
    if HAS_ZERO_INACTIVE_TUPLES && !scenario.in_scenario {
        return Ok(ScenarioInfoSnapshot {
            texture_kit: "evergreen-scenario".into(),
            ..Default::default()
        });
    }
    Ok(ScenarioInfoSnapshot {
        in_scenario: scenario.in_scenario,
        name: scenario.name.clone(),
        current_step: scenario.current_step,
        num_steps: scenario.num_steps,
        flags: scenario.flags,
        xp: scenario.xp,
        money: scenario.money,
        scenario_type: scenario.scenario_type,
        texture_kit: scenario.texture_kit.clone(),
        scenario_id: scenario.scenario_id,
    })
}

fn push_scenario_info(state: &mut LuaState, snapshot: ScenarioInfoSnapshot) {
    let name = if snapshot.in_scenario {
        create_string(state, &snapshot.name)
    } else {
        Val::Nil
    };
    state.push(name);
    for value in [snapshot.current_step, snapshot.num_steps, snapshot.flags] {
        state.push(Val::Num(f64::from(value)));
    }
    // Results 5 and 6 (`hasBonusStep`, `isBonusStepComplete`) stay nil. With a true value the
    // Mists `WatchFrame.lua:1822` calls `GetBonusStepInfo`, which the client does not have.
    state.push(Val::Nil);
    state.push(Val::Nil);
    state.push(Val::Nil);
    for value in [snapshot.xp, snapshot.money, snapshot.scenario_type] {
        state.push(Val::Num(f64::from(value)));
    }
    state.push(Val::Nil);
    let texture_kit = if snapshot.texture_kit.is_empty() {
        Val::Nil
    } else {
        create_string(state, &snapshot.texture_kit)
    };
    state.push(texture_kit);
    state.push(Val::Num(f64::from(snapshot.scenario_id)));
}

fn is_in_scenario(state: &mut LuaState) -> LuaResult<u32> {
    let in_scenario = borrow_state(state)?.scenario.in_scenario;
    state.push(Val::Bool(in_scenario));
    Ok(1)
}

/// INFERRED step projection for the original scenario tracker; pending R88dh.
fn get_step_info(state: &mut LuaState) -> LuaResult<u32> {
    let requested = Option::<i32>::from_stack(state, 1)?;
    let step = {
        let scenario = &borrow_state(state)?.scenario;
        let id = requested.unwrap_or(scenario.current_step);
        scenario
            .steps
            .iter()
            .find(|step| scenario.in_scenario && step.step_id == id)
            .cloned()
    };
    let Some(step) = step else {
        return push_empty_step_info(state);
    };
    push_scenario_step(state, &step);
    Ok(12)
}

fn push_empty_step_info(state: &mut LuaState) -> LuaResult<u32> {
    let empty = if HAS_ZERO_INACTIVE_TUPLES {
        Val::Num(0.0)
    } else {
        Val::Nil
    };
    state.push(Val::Nil);
    state.push(empty);
    state.push(Val::Num(0.0));
    state.push(Val::Bool(false));
    state.push(Val::Bool(false));
    state.push(Val::Num(0.0));
    state.push(Val::Num(0.0));
    state.push(Val::Num(0.0));
    state.push(empty);
    state.push(Val::Bool(false));
    state.push(Val::Bool(false));
    if HAS_ZERO_INACTIVE_TUPLES {
        return Ok(11);
    }
    state.push(Val::Nil);
    Ok(12)
}

fn push_scenario_step(state: &mut LuaState, step: &ScenarioStep) {
    let title = create_string(state, &step.title);
    state.push(title);
    let description = create_string(state, &step.description);
    state.push(description);
    state.push(Val::Num(f64::from(step.num_criteria)));
    state.push(Val::Bool(step.completed));
    state.push(Val::Bool(step.is_bonus_step));
    state.push(Val::Bool(false)); // isForCurrentStepOnly, as in GetScenarioStepInfo
    state.push(Val::Num(0.0));
    state.push(Val::Num(0.0));
    state.push(Val::Nil);
    state.push(Val::Bool(false));
    // ScenarioTrackerProgressBarMixin:OnGet reads rewardQuestID at result 11.
    state.push(Val::Num(f64::from(step.bonus_reward_quest_id.unwrap_or(0))));
    state.push(Val::Nil);
}
