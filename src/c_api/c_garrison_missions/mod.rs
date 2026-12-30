//! The missions of the player with their rows, and the party that goes on them.
//! Contract: docs/specs/garrison-state.md.

mod chance;
pub(in crate::c_api) mod details;
pub(in crate::c_api) mod encounters;
mod members;
mod party;
mod party_reads;
mod requests;
pub(in crate::c_api) mod roster;

use super::helpers::register_methods;
use rilua::LuaResult;
use rilua::vm::state::LuaState;

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    for calls in [
        details::CALLS,
        members::CALLS,
        party_reads::CALLS,
        requests::CALLS,
    ] {
        register_methods(state, "C_Garrison", calls)?;
    }
    Ok(())
}
