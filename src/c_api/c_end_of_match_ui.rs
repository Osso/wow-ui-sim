//! `C_EndOfMatchUI` — EndOfMatchUIDocumentation.lua (Namespace
//! `C_EndOfMatchUI`, Environment "All"), registered on Retail 70688 and
//! Forever 70707.
//!
//! VERIFIED (cleanroom-answer-3, W9): `GetEndOfMatchDetails()` takes no
//! arguments and always returns 1 table — an empty MatchDetail table when
//! no match details are available. The simulator has no end-of-match
//! producer, so the unavailable shape is the only modeled result.

use crate::c_api::ensure_namespace;
use crate::lua_api::methods::create_table;
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    let namespace = ensure_namespace(state, "C_EndOfMatchUI")?;
    table_set_rust_fn_static(state, namespace, "GetEndOfMatchDetails", end_details)?;
    Ok(())
}

fn end_details(state: &mut LuaState) -> LuaResult<u32> {
    let details = create_table(state);
    state.push(details);
    Ok(1)
}

/// Forever talking-head / trophy namespaces are event-only: the native
/// declaration publishes an empty table, never an absent global (W9).
/// Retail keeps its modeled members; this only fills the Forever table.
pub(crate) fn register_event_only_forever_tables(state: &mut LuaState) -> LuaResult<()> {
    if crate::client_profile::ACTIVE != crate::client_profile::ClientProfile::WowForever {
        return Ok(());
    }
    ensure_namespace(state, "C_TalkingHead")?;
    ensure_namespace(state, "C_Trophy")?;
    Ok(())
}
