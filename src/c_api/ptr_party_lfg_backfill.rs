//! PTR-only supplied `partyLfgBackfillAllowed` observation.
//!
//! The shared `global_observations` module is gated to Retail/Forever, so
//! PTR gets this narrow input: `A_Admin.SetGlobalObservations` accepts the
//! `partyLfgBackfillAllowed` boolean (absent/cleared = false) and
//! `CanPartyLFGBackfill()` returns it. INFERRED: the value is a host
//! observation, not a native eligibility calculation. PTR consumer:
//! `Blizzard_GroupFinder/Shared/LFGFrame.lua:1948`.

use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_bridge::{FromStack, TableBuilder};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

#[derive(Debug, Default, serde::Deserialize)]
#[serde(default)]
struct PtrBackfillObservation {
    #[serde(rename = "partyLfgBackfillAllowed")]
    party_lfg_backfill_allowed: bool,
}

/// Register the PTR global query on `state`.
pub(crate) fn register_ptr_query(state: &mut LuaState) -> LuaResult<()> {
    crate::lua_bridge::table_set_rust_fn_static(
        state,
        state.global,
        "CanPartyLFGBackfill",
        can_party_lfg_backfill,
    )
}

/// Register the narrow admin setter on the `A_Admin` builder call chain.
pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder.set_function("SetGlobalObservations", supply)
}

fn supply(state: &mut LuaState) -> LuaResult<u32> {
    let json = String::from_stack(state, 1)?;
    let observation: PtrBackfillObservation = serde_json::from_str(&json)
        .map_err(|error| rilua::runtime_error(format!("invalid global observation: {error}")))?;
    borrow_state_mut(state)?.ptr_party_lfg_backfill_allowed =
        observation.party_lfg_backfill_allowed;
    Ok(0)
}

fn can_party_lfg_backfill(state: &mut LuaState) -> LuaResult<u32> {
    let allowed = borrow_state(state)?.ptr_party_lfg_backfill_allowed;
    state.push(Val::Bool(allowed));
    Ok(1)
}
