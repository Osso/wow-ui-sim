//! Bonus objective queries backed by the existing ordered scenario steps.

use super::{ensure_namespace, helpers::set_table_array};
use crate::lua_api::methods::{borrow_state, create_table};
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    let namespace = ensure_namespace(state, "C_Scenario")?;
    table_set_rust_fn_static(state, namespace, "GetBonusSteps", get_bonus_steps)?;
    table_set_rust_fn_static(
        state,
        namespace,
        "GetBonusStepRewardQuestID",
        get_bonus_step_reward_quest_id,
    )?;
    register_presentation(state, namespace)
}

fn get_bonus_steps(state: &mut LuaState) -> LuaResult<u32> {
    let step_ids: Vec<i32> = {
        let sim = borrow_state(state)?;
        sim.scenario
            .steps
            .iter()
            .filter(|step| sim.scenario.in_scenario && step.is_bonus_step)
            .map(|step| step.step_id)
            .collect()
    };
    let table = create_table(state);
    for (index, step_id) in step_ids.iter().enumerate() {
        set_table_array(
            state,
            table,
            index as i64 + 1,
            Val::Num(f64::from(*step_id)),
        );
    }
    state.push(table);
    Ok(1)
}

const NO_BONUS_REWARD: Option<i32> = if cfg!(feature = "client-wowforever") {
    Some(0)
} else {
    None
};

fn get_bonus_step_reward_quest_id(state: &mut LuaState) -> LuaResult<u32> {
    let step_id = i32::from_stack(state, 1)?;
    let quest_id = {
        let sim = borrow_state(state)?;
        sim.scenario
            .steps
            .iter()
            .find(|step| sim.scenario.in_scenario && step.is_bonus_step && step.step_id == step_id)
            // INFERRED: Forever's TryShowRewardsTooltip returns early for zero.
            .and_then(|step| step.bonus_reward_quest_id.or(NO_BONUS_REWARD))
    };
    state.push(quest_id.map_or(Val::Nil, |id| Val::Num(f64::from(id))));
    Ok(1)
}

fn register_presentation(
    state: &mut LuaState,
    namespace: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
) -> LuaResult<()> {
    table_set_rust_fn_static(
        state,
        namespace,
        "GetProvingGroundsInfo",
        proving_grounds_info,
    )?;
    table_set_rust_fn_static(
        state,
        namespace,
        "GetSupersededObjectives",
        superseded_objectives,
    )?;
    table_set_rust_fn_static(state, namespace, "TreatScenarioAsDungeon", treat_as_dungeon)
}

// INFERRED from the selected ScenarioTimerMixin:CheckTimers (line 712).
fn proving_grounds_info(state: &mut LuaState) -> LuaResult<u32> {
    let wave = borrow_state(state)?.scenario_presentation.proving_grounds;
    let values = wave.map_or([0.0; 4], |wave| {
        [
            f64::from(wave.medal_index),
            f64::from(wave.current_wave),
            f64::from(wave.max_wave),
            wave.duration_seconds,
        ]
    });
    for value in values {
        state.push(Val::Num(value));
    }
    Ok(4)
}

// INFERRED from BonusObjectiveTracker.lua:25–33.
fn superseded_objectives(state: &mut LuaState) -> LuaResult<u32> {
    let pairs = borrow_state(state)?
        .scenario_presentation
        .superseded_objectives
        .clone();
    let result = create_table(state);
    for (index, (replacement, previous)) in pairs.into_iter().enumerate() {
        let row = create_table(state);
        set_table_array(state, row, 1, Val::Num(f64::from(replacement)));
        set_table_array(state, row, 2, Val::Num(f64::from(previous)));
        set_table_array(state, result, index as i64 + 1, row);
    }
    state.push(result);
    Ok(1)
}

// INFERRED from AlertFrames.lua:559–578.
fn treat_as_dungeon(state: &mut LuaState) -> LuaResult<u32> {
    let flag = borrow_state(state)?.scenario_presentation.treat_as_dungeon;
    state.push(Val::Bool(flag));
    Ok(1)
}
