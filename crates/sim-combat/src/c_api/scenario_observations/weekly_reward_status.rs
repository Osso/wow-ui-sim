use super::project;
use super::{borrow_state_mut, read_input, register_methods};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

pub fn supply(state: &mut LuaState) -> LuaResult<u32> {
    let observation = read_input(state)?;
    borrow_state_mut(state)?
        .scenario_observations
        .weekly_reward_status = observation;
    Ok(0)
}

pub fn register(state: &mut LuaState) -> LuaResult<()> {
    register_methods(
        state,
        "C_WeeklyRewards",
        &[
            // WeeklyRewardsDocumentation.lua:205
            ("HasGeneratedRewards", rewards_generated),
            // WeeklyRewardsDocumentation.lua:223
            ("IsWeeklyChestRetired", weekly_chest_retired),
        ],
    )
}

fn rewards_generated(state: &mut LuaState) -> LuaResult<u32> {
    project(state, |o| {
        Val::Bool(o.weekly_reward_status.rewards_generated)
    })
}

fn weekly_chest_retired(state: &mut LuaState) -> LuaResult<u32> {
    project(state, |o| {
        Val::Bool(o.weekly_reward_status.weekly_chest_retired)
    })
}
