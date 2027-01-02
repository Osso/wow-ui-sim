//! `CreateSecureDelegate` and `securecopy`, backed by rilua's taint model.
//!
//! Contract: `Blizzard_APIDocumentationGenerated/FrameScriptDocumentation.lua`
//! (Retail/PTR/Forever: `CreateSecureDelegate` :113, `securecopy` :462,
//! `SecureCopyOptions` :589, `SecureDelegateOptions` :599; Mists/Era/
//! Anniversary: `CreateSecureDelegate` :93). Behaviour the documentation does
//! not state is best-guess; see `docs/specs/secure-helpers.md`.

use crate::client_profile::{ACTIVE, ClientProfile};
use rilua::LuaApiMut;
use rilua::LuaResult;
use rilua::Val;
use sim_system::lua_api::globals::real::secure_helpers::create_secure_delegate;
use sim_system::lua_api::globals::real::secure_helpers::register_if_missing;
use sim_system::lua_api::globals::real::secure_helpers::securecopy;

/// Maintain the current secure allowlist on profiles whose generated docs declare these names.
///
/// R88y supplies current Retail flags for both globals. Other profiles retain their existing routes. Evidence: pr46-49-decomp-answers.md, sections R88y.
pub(crate) fn register(lua: &mut rilua::Lua) -> LuaResult<()> {
    register_create_secure_delegate(lua)?;
    register_securecopy(lua)?;
    Ok(())
}

fn register_create_secure_delegate(lua: &mut rilua::Lua) -> LuaResult<()> {
    if ACTIVE == ClientProfile::Wrath {
        return Ok(());
    }
    if crate::client_profile::has_secure_publication_table() {
        crate::c_api::register_global_function_if_missing_from_r88y(
            lua,
            "CreateSecureDelegate",
            create_secure_delegate,
        )?;
    } else if LuaApiMut::get_global_val(lua, "CreateSecureDelegate") == Val::Nil {
        crate::lua_api::globals::security::register_unknown_allowlist_function(
            lua,
            "CreateSecureDelegate",
            create_secure_delegate,
        )?;
    }
    Ok(())
}

fn register_securecopy(lua: &mut rilua::Lua) -> LuaResult<()> {
    if !matches!(
        ACTIVE,
        ClientProfile::Retail | ClientProfile::Ptr | ClientProfile::WowForever
    ) {
        return Ok(());
    }
    if crate::client_profile::has_secure_publication_table() {
        crate::c_api::register_global_function_if_missing_from_r88y(lua, "securecopy", securecopy)?;
    } else {
        register_if_missing(lua, "securecopy", securecopy)?;
    }
    Ok(())
}
