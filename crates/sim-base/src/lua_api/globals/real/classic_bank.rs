//! Bank globals of the classic clients' `BankFrame.lua`.

use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::borrow_state_mut;
use rilua::LuaResult;
use rilua::Val;
use rilua::vm::state::LuaState;

/// `Enum.PlayerInteractionType.Banker`.
pub const BANKER_INTERACTION: i32 = 8;

/// `CloseBankFrame()` acts only while the banker interaction is active.
pub fn close_bank_frame(state: &mut LuaState) -> LuaResult<u32> {
    {
        let mut sim = borrow_state_mut(state)?;
        if !std::mem::take(&mut sim.bank_frame_open) {
            return Ok(0);
        }
        sim.end_interaction(BANKER_INTERACTION);
    }
    dispatch_event_now(state, "BANKFRAME_CLOSED", &[])?;
    publish_interaction(state, "PLAYER_INTERACTION_MANAGER_FRAME_HIDE")?;
    Ok(0)
}

pub fn publish_interaction(state: &mut LuaState, event: &str) -> LuaResult<()> {
    if ACTIVE == ClientProfile::Wrath {
        return Ok(());
    }
    let banker = Val::Num(f64::from(BANKER_INTERACTION));
    dispatch_event_now(state, event, &[banker])
}
