//! Environment-local private-aura callback registration and authored dispatch.
//! No authoritative private-aura/message stream is inferred by these handles.

use crate::client_profile::{ACTIVE, ClientProfile};

const UPDATE_CALLBACKS: &str = include_str!("private_aura_callbacks.lua");

pub(crate) fn apply_bootstrap(lua: &mut rilua::Lua) -> crate::Result<()> {
    // VERIFIED (clean-room answer 148): Mists registers both names. Era and Anniversary: only the
    // boss message callback has evidence, their Blizzard_PrivateAurasUI calls it.
    let boss_message = ACTIVE != ClientProfile::Wrath;
    let remove = !matches!(
        ACTIVE,
        ClientProfile::Wrath | ClientProfile::Era | ClientProfile::Anniversary
    );
    lua.exec(&format!(
        "local boss_message, remove = {boss_message}, {remove}\n{UPDATE_CALLBACKS}"
    ))?;
    Ok(())
}
