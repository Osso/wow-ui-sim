//! R47/R50 CVar-backed experience-preset selection, Forever/PTR.
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::cvars::CVarStorage;
use rilua::LuaResult;

pub const CVAR: &str = "hasSelectedExperiencePreset";

pub fn has_selected(cvars: &CVarStorage) -> LuaResult<bool> {
    Ok(cvars
        .cached_integer_nonzero(CVAR)
        .unwrap_or(ACTIVE == ClientProfile::Ptr))
}
