//! Temporary protected-function permission for profiles without the modeled check.

use crate::client_profile::{ACTIVE, ClientProfile};

pub(crate) fn apply_bootstrap(lua: &mut rilua::Lua) -> crate::Result<()> {
    if matches!(ACTIVE, ClientProfile::Retail | ClientProfile::WowForever) {
        return Ok(());
    }
    lua.exec(
        r#"
C_RestrictedActions = C_RestrictedActions or __wow_namespace()
if rawget(C_RestrictedActions, "CheckAllowProtectedFunctions") == nil then
    function C_RestrictedActions.CheckAllowProtectedFunctions()
        return true
    end
end
"#,
    )?;
    Ok(())
}
