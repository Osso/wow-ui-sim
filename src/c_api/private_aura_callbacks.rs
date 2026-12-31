//! Environment-local private-aura callback registration and authored dispatch.
//! No authoritative private-aura/message stream is inferred by these handles.

use crate::client_profile::{ACTIVE, ClientProfile};

const UPDATE_CALLBACKS: &str = include_str!("private_aura_callbacks.lua");

pub(crate) fn apply_bootstrap(lua: &mut rilua::Lua) -> crate::Result<()> {
    // VERIFIED (wowless lists; Mists also clean-room answer 148): every client but Wrath.
    let known = ACTIVE != ClientProfile::Wrath;
    // VERIFIED (wowless lists): Retail, PTR and Forever do not have the public trigger.
    let has_trigger = known && !ACTIVE.shares_retail_12_api();
    lua.exec(&format!(
        "local known, hasShowDispelTypeTrigger = {known}, {has_trigger}\n{UPDATE_CALLBACKS}"
    ))?;
    Ok(())
}
