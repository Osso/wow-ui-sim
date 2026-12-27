//! Medal limits and best times of the Mists challenge maps, clean-room answers 283 and 284.
//! The getters take an instance map ID and have no fallback to the challenge ID.
use super::ChallengeState;
use crate::c_api::helpers::{read_untainted_signed32_argument, set_table_array};
use crate::lua_api::methods::{borrow_state, create_table};
use crate::lua_api::state::MythicPlusRun;
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;
use rilua::{LuaResult, Val};

const MAP_TIMES_USAGE: &str =
    "Usage: local mapTimes = C_ChallengeMode.GetChallengeModeMapTimes(mapID)";
const NUM_MEDALS_USAGE: &str = "Usage: local numMedals = C_ChallengeMode.GetNumMedals(mapID)";

/// Fields 4 and 7 to 11 of a `MapChallengeMode` record.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct MedalLimits {
    pub count: i32,
    /// `CriteriaCount`: slowest limit first.
    pub seconds: [i32; 5],
}

impl MedalLimits {
    fn map_times(&self) -> &[i32] {
        let count = usize::try_from(self.count).unwrap_or(0);
        &self.seconds[..count.min(self.seconds.len())]
    }

    /// INFERRED for a run without a supplied medal: the rule of the keystone upgrade levels. All
    /// five limits count, a limit includes its own second, and the highest one that holds wins.
    fn medal(&self, run_seconds: i32) -> i32 {
        if run_seconds == 0 {
            return 0;
        }
        (1..)
            .zip(self.seconds)
            .filter(|&(_, limit)| limit >= run_seconds)
            .map(|(medal, _)| medal)
            .last()
            .unwrap_or(0)
    }
}

impl ChallengeState {
    fn challenge_of_map(&self, map_id: i32) -> Option<i32> {
        let mut maps = self.maps.iter();
        maps.find(|(_, map)| map.map_id == map_id)
            .map(|(&challenge_id, _)| challenge_id)
    }

    /// The limits of an instance map; no medals without a record.
    fn limits_of_map(&self, map_id: i32) -> MedalLimits {
        self.challenge_of_map(map_id)
            .and_then(|challenge_id| self.medal_limits.get(&challenge_id))
            .copied()
            .unwrap_or_default()
    }

    /// The medal of a run: supplied data of the server, else calculated from the limits.
    pub fn medal_of_run(&self, run: &MythicPlusRun) -> i32 {
        run.medal.unwrap_or_else(|| {
            self.medal_limits
                .get(&run.map_challenge_mode_id)
                .map_or(0, |limits| limits.medal(run.duration_sec))
        })
    }
}

pub(crate) fn register(state: &mut LuaState, ns: GcRef<Table>) -> LuaResult<()> {
    table_set_rust_fn_static(state, ns, "GetChallengeModeMapTimes", map_times)?;
    table_set_rust_fn_static(state, ns, "GetNumMedals", num_medals)?;
    table_set_rust_fn_static(state, ns, "GetChallengeBestTime", best_time)?;
    table_set_rust_fn_static(state, ns, "GetChallengeGuildBestTimeInfo", best_time_info)?;
    table_set_rust_fn_static(state, ns, "GetChallengeRealmBestTimeInfo", best_time_info)
}

fn map_times(state: &mut LuaState) -> LuaResult<u32> {
    let map_id =
        read_untainted_signed32_argument(state, 1, "GetChallengeModeMapTimes", MAP_TIMES_USAGE)?;
    let limits = borrow_state(state)?.challenge_run.limits_of_map(map_id);
    let times = create_table(state);
    for (medal, &seconds) in (1..).zip(limits.map_times()) {
        set_table_array(state, times, medal, Val::Num(f64::from(seconds)));
    }
    state.push(times);
    Ok(1)
}

fn num_medals(state: &mut LuaState) -> LuaResult<u32> {
    let map_id = read_untainted_signed32_argument(state, 1, "GetNumMedals", NUM_MEDALS_USAGE)?;
    let limits = borrow_state(state)?.challenge_run.limits_of_map(map_id);
    state.push(Val::Num(f64::from(limits.count)));
    Ok(1)
}

/// The simulator has no supplied guild or realm times, so a known map has two nil results.
fn best_time(state: &mut LuaState) -> LuaResult<u32> {
    let map_id = i32::from_stack(state, 1)?;
    let challenge = borrow_state(state)?.challenge_run.challenge_of_map(map_id);
    if challenge.is_none() {
        return Ok(0);
    }
    state.push(Val::Nil);
    state.push(Val::Nil);
    Ok(2)
}

/// No values: the simulator has no supplied guild or realm times.
fn best_time_info(state: &mut LuaState) -> LuaResult<u32> {
    i32::from_stack(state, 1)?;
    Ok(0)
}
