//! The simulator does not expose host window attention through Lua state.

pub(crate) fn apply_bootstrap(lua: &mut rilua::Lua) -> crate::Result<()> {
    // Retail, PTR and Forever ClientDocumentation.lua:10-16. User-approved
    // default, not native evidence: host window attention is unsupported.
    if matches!(
        crate::client_profile::ACTIVE,
        crate::client_profile::ClientProfile::Retail
            | crate::client_profile::ClientProfile::Ptr
            | crate::client_profile::ClientProfile::WowForever
    ) {
        lua.exec("function FlashClientIcon(briefly) end")?;
    }
    Ok(())
}
