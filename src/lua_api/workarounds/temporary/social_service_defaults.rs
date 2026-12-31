//! Temporary: the Group Finder of the Classic clients has no availability input.

use crate::client_profile::{ACTIVE, ClientProfile};

// Missing backing system: LFD service availability. Dungeon and listing data do not
// establish it.
const DUNGEON_FINDER: &str = r#"
C_LFGInfo = C_LFGInfo or {}
if rawget(C_LFGInfo, "IsLFDEnabled") == nil then
    function C_LFGInfo.IsLFDEnabled() return false end
end
"#;

pub(crate) fn apply_bootstrap(lua: &mut rilua::Lua) -> crate::Result<()> {
    if ACTIVE != ClientProfile::Wrath {
        lua.exec(DUNGEON_FINDER)?;
    }
    Ok(())
}
