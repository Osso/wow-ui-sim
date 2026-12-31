//! `GuildBankDocumentation.lua` declares the realm capability query on all clients but Wrath.

use crate::client_profile::{ACTIVE, ClientProfile};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

/// VERIFIED R88h171: true on Retail. INFERRED: true on Mists; false on the realms of
/// vanilla content, which have no guild bank.
const ENABLED: bool = matches!(
    ACTIVE,
    ClientProfile::Retail | ClientProfile::Ptr | ClientProfile::Mists
);

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    super::helpers::register_methods(state, "C_GuildBank", &[("IsGuildBankEnabled", is_enabled)])
}

fn is_enabled(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Bool(ENABLED));
    Ok(1)
}
