//! Legacy instance globals backed by the current simulated world.
//!
//! The difficulty mapping is shared with `C_EncounterJournal`. Mapping 233→16
//! and 250→17 is VERIFIED for Forever (R88gb) and INFERRED for Retail.

use rilua::vm::state::LuaState;
use rilua::{Lua, LuaApiMut, LuaResult};

pub(crate) fn register_all(lua: &mut Lua) -> LuaResult<()> {
    LuaApiMut::register_function(
        lua,
        "GetBaseDifficultyID",
        crate::c_api::c_encounter_journal_difficulty::get_base_difficulty_id,
    )?;
    LuaApiMut::register_function(lua, "ResetInstances", reset_instances)
}

// Forever InstanceDocumentation.lua:195 and GameDialogDefs.lua:654–660.
fn reset_instances(state: &mut LuaState) -> LuaResult<u32> {
    let mut sim = crate::lua_api::methods::borrow_state_mut(state)?;
    if sim.global_observations.show_reset_instances && !sim.world.in_instance {
        sim.world.instance_reset_requests += 1;
    }
    Ok(0)
}
