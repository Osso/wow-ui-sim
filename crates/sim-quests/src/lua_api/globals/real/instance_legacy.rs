//! Legacy instance globals backed by the current simulated world.
//!
//! The difficulty mapping is shared with `C_EncounterJournal`. Mapping 233→16
//! and 250→17 is VERIFIED for Forever (R88gb) and INFERRED for Retail.

use rilua::LuaResult;
use rilua::vm::state::LuaState;

// Forever InstanceDocumentation.lua:195 and GameDialogDefs.lua:654–660.
pub fn reset_instances(state: &mut LuaState) -> LuaResult<u32> {
    let mut sim = crate::lua_api::methods::borrow_state_mut(state)?;
    if sim.global_observations.show_reset_instances && !sim.world.in_instance {
        sim.world.instance_reset_requests += 1;
    }
    Ok(0)
}
