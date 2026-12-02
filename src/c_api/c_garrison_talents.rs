use std::collections::HashMap;
use std::time::Duration;

use crate::lua_api::methods::borrow_state_mut;
use crate::lua_bridge::FromStack;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, runtime_error};
use serde::Deserialize;

#[derive(Clone, Debug, Default)]
pub(crate) struct ProgressSnapshot {
    pub observed_at: i64,
    pub clock_elapsed: Duration,
    pub talents: HashMap<i64, TalentProgress>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct TalentProgress {
    pub rank: i64,
    pub selected: bool,
    pub availability: i64,
    pub active_research: Option<ActiveResearch>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct ActiveResearch {
    pub start_time: i64,
    pub duration: i64,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct ProgressInput {
    observed_at: i64,
    talents: HashMap<i64, TalentProgress>,
}

pub(super) fn supply_progress(state: &mut LuaState) -> LuaResult<u32> {
    let json = String::from_stack(state, 1)?;
    let input: ProgressInput = serde_json::from_str(&json)
        .map_err(|error| runtime_error(format!("invalid garrison talent progress: {error}")))?;
    let mut sim = borrow_state_mut(state)?;
    sim.garrison_talents.progress = ProgressSnapshot {
        observed_at: input.observed_at,
        clock_elapsed: sim.clock_elapsed(),
        talents: input.talents,
    };
    Ok(0)
}
