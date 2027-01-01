//! The writes that the client refuses by the flags of a CVar, for `C_CVar` and the `SetCVar` global.
//! The flags are those of `C_CVar.GetCVarInfo`, captured per client. Wrath has no such function and
//! no flagged CVar.

use sim_data_profile::cvar_profile::CVARS;

/// `isSecure`: add-on code cannot write the CVar in combat (clean room 554).
const SECURE: u8 = 8;
/// `isLockedFromUser`: no Lua code can write the CVar; the client writes it (clean room 661).
const LOCKED: u8 = 4;
/// `isReadOnly`: no Lua code can write the CVar (clean room 287 and 554).
const READ_ONLY: u8 = 16;

/// The read-only and the locked flag come first, and their refusal sends no report.
pub(crate) fn is_combat_protected_cvar(name: &str) -> bool {
    has_flag(name, SECURE) && !is_unwritable_cvar(name)
}

pub(crate) fn is_unwritable_cvar(name: &str) -> bool {
    has_flag(name, READ_ONLY | LOCKED)
}

fn has_flag(name: &str, flag: u8) -> bool {
    CVARS
        .get(name.to_ascii_lowercase().as_str())
        .is_some_and(|cvar| cvar.flags & flag != 0)
}
