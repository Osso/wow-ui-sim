//! User-approved offline Forever glue presentation defaults, not native policy.
//!
//! Retire the realm-button default when realm-list/account presentation is modeled.
//! Raw guards preserve modeled producers when they become available.

const OFFLINE_GLUE_DISPLAY_DEFAULTS: &str = r#"
local realms = rawget(_G, "C_RealmList")
if realms == nil then
    realms = {}
    rawset(_G, "C_RealmList", realms)
end
if rawget(realms, "ShouldShowRealmsAsCheatButton") == nil then
    rawset(realms, "ShouldShowRealmsAsCheatButton", function()
        return false
    end)
end

"#;

pub(crate) fn apply_bootstrap(lua: &mut rilua::Lua) -> crate::Result<()> {
    if crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::WowForever {
        lua.exec(OFFLINE_GLUE_DISPLAY_DEFAULTS)?;
    }
    Ok(())
}
