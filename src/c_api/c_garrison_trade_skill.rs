//! Garrison NPC trade-skill session closure.

use crate::c_api::ensure_namespace;
use crate::lua_api::methods::borrow_state_mut;
use crate::lua_api::script_helpers::fire_named_event_state;
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::LuaResult;
use rilua::vm::state::LuaState;

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    let namespace = ensure_namespace(state, "C_Garrison")?;
    // Retail 70688 secure publication; Forever ProfessionsFrame.lua:540 calls
    // the same function, despite its absence from generated documentation.
    table_set_rust_fn_static(state, namespace, "CloseGarrisonTradeskillNPC", close_npc)
}

fn close_npc(state: &mut LuaState) -> LuaResult<u32> {
    // INFERRED: generated GarrisonInfoDocumentation.lua:1092 declares the
    // closed event. Send it once when an active supplied interaction closes.
    let was_open = std::mem::take(
        &mut borrow_state_mut(state)?
            .crafting
            .garrison_trade_skill_npc_open,
    );
    if was_open {
        fire_named_event_state(state, "GARRISON_TRADESKILL_NPC_CLOSED", &[]);
    }
    Ok(0)
}
