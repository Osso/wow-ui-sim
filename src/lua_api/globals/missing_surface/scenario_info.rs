//! `C_ScenarioInfo` probe surface backed by `SimState.scenario`.
//!
//! Migrates 4 entries off the namespace stub tables:
//!
//! - `GetScenarioInfo()` and `GetScenarioStepInfo(stepID?)` — in
//!   `c_api::c_scenario_info::information`.
//! - `GetScenarioBonusStepRewardQuestID(stepID)` — returns the
//!   bonus-reward quest id for the given step, or nil.
//! - `IsTieredEntranceScenario()` — returns the `is_tiered_entrance`
//!   bool flag.

use super::ensure_namespace;
use crate::c_api::c_scenario_info::information::{get_scenario_info, get_scenario_step_info};
use crate::lua_api::methods::borrow_state;
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

pub(super) fn register_scenario_info_surface(state: &mut LuaState) -> LuaResult<()> {
    let ns = ensure_namespace(state, "C_ScenarioInfo")?;
    table_set_rust_fn_static(state, ns, "GetScenarioInfo", get_scenario_info)?;
    table_set_rust_fn_static(state, ns, "GetScenarioStepInfo", get_scenario_step_info)?;
    table_set_rust_fn_static(
        state,
        ns,
        "GetScenarioBonusStepRewardQuestID",
        get_scenario_bonus_step_reward_quest_id,
    )?;
    table_set_rust_fn_static(
        state,
        ns,
        "IsTieredEntranceScenario",
        is_tiered_entrance_scenario,
    )?;
    Ok(())
}

fn get_scenario_bonus_step_reward_quest_id(state: &mut LuaState) -> LuaResult<u32> {
    let step_id = i32::from_stack(state, 1)?;
    let sim = borrow_state(state)?;
    let quest_id = sim
        .scenario
        .steps
        .iter()
        .find(|s| s.step_id == step_id)
        .and_then(|s| s.bonus_reward_quest_id);
    drop(sim);
    match quest_id {
        Some(id) => {
            state.push(Val::Num(id as f64));
            Ok(1)
        }
        None => {
            state.push(Val::Nil);
            Ok(1)
        }
    }
}

fn is_tiered_entrance_scenario(state: &mut LuaState) -> LuaResult<u32> {
    let flag = borrow_state(state)?.scenario.is_tiered_entrance;
    state.push(Val::Bool(flag));
    Ok(1)
}
