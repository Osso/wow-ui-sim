//! The simulator does not expose host window attention through Lua state.

pub(crate) fn apply_bootstrap(lua: &mut rilua::Lua) -> crate::Result<()> {
    // ClientDocumentation.lua and the wowless lists of every client except Wrath, whose
    // files do not call it. User-approved default, not native evidence: host window
    // attention is unsupported.
    if crate::client_profile::ACTIVE != crate::client_profile::ClientProfile::Wrath {
        lua.exec("function FlashClientIcon(briefly) end")?;
    }
    Ok(())
}
