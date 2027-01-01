//! `GuildBankDocumentation.lua` declares the realm capability query on all clients but Wrath.

use crate::client_profile::{ACTIVE, ClientProfile};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

/// VERIFIED: a fixed true on Retail (R88h171) and Forever (clean-room answer 642). INFERRED: true
/// on Mists; false on Era and Anniversary, whose realms have no guild bank.
const ENABLED: bool = !matches!(ACTIVE, ClientProfile::Era | ClientProfile::Anniversary);

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    super::helpers::register_methods(state, "C_GuildBank", &[("IsGuildBankEnabled", is_enabled)])
}

fn is_enabled(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Bool(ENABLED));
    Ok(1)
}
