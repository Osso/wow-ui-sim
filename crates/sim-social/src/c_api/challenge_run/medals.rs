use crate::c_api::helpers::{read_untainted_signed32_argument, set_table_array};
use crate::lua_api::methods::{borrow_state, create_table};
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;
use rilua::{LuaResult, Val};

const MAP_TIMES_USAGE: &str =
    "Usage: local mapTimes = C_ChallengeMode.GetChallengeModeMapTimes(mapID)";
const NUM_MEDALS_USAGE: &str = "Usage: local numMedals = C_ChallengeMode.GetNumMedals(mapID)";

pub(crate) fn register(state: &mut LuaState, ns: GcRef<Table>) -> LuaResult<()> {
    table_set_rust_fn_static(state, ns, "GetChallengeModeMapTimes", map_times)?;
    table_set_rust_fn_static(state, ns, "GetNumMedals", num_medals)?;
    super::records::register(state, ns)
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
