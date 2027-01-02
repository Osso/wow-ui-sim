//! rilua equivalents of security_api.rs, secure_env.rs, and loader_env.rs.
//!
//! # Security functions (security_api.rs counterpart)
//!
//! `securecallmethod`, taint helpers (`issecretvalue`, `canaccessvalue`,
//! `canaccessallvalues`, `canaccesstable`), scrub pass-throughs, and
//! `SecureCmdOptionParse`.
//!
//! Functions provided by Elune's C runtime (`issecure`, `issecurevariable`,
//! `securecall`, `securecallfunction`, `forceinsecure`, `hooksecurefunc`,
//! `secureexecuterange`) are NOT registered here.
//!
//! # Secure environment (secure_env.rs counterpart)
//!
//! `create_secure_environment` and `mark_secure` mirror the old mlua
//! secureenv path: create a shallow copy of `_G`, give it its own `Enum`,
//! expose it as `__secureenv`, and retarget secure addon chunks to that env.
//!
//! # Loader environment (loader_env.rs / env_init.rs counterpart)
//!
//! `compile_chunk_rilua` — compiles Lua source bytes via rilua's pure-Rust
//! compiler (`compile_with_rilua`). Entry point for the rilua-side loading path.

use rilua::{LuaApiMut, LuaResult, Val};
pub(crate) use sim_system::lua_api::globals::security::register_environment_helpers;
use sim_system::lua_api::globals::security::register_secure_command_option_parse;
mod environment;
mod loader_env;
mod retail_secret_helpers;
pub(super) mod secret_values;
mod secure_env;
mod securecallmethod;
mod value_access;

pub use loader_env::{compile_chunk_rilua, exec_chunk_rilua};
pub(crate) use secure_env::mark_secure_replay_state;
pub(crate) use secure_env::native_registration_destinations;
pub(crate) use secure_env::publish_secure_env_key_if_vacant;
pub(crate) use secure_env::register_native_function_if_missing_with_flags;
pub(crate) use secure_env::register_native_function_with_flags;
pub(crate) use secure_env::register_pair_list_function;
pub(crate) use secure_env::register_unknown_allowlist_function;
pub(crate) use secure_env::secure_env_table;
pub(crate) use secure_env::secure_replay_env_table;
pub use secure_env::{
    create_secure_environment, create_secure_replay_environment, log_secure_nil_reads, mark_secure,
    mark_secure_state,
};

/// Register security globals through their classified publication routes.
pub fn register_all(lua: &mut rilua::Lua) -> LuaResult<()> {
    register_secure_callmethod(lua)?;
    register_secure_value_access(lua)?;
    register_secure_command_option_parse(lua)
}

fn register_secure_callmethod(lua: &mut rilua::Lua) -> LuaResult<()> {
    if crate::client_profile::has_secure_publication_table() {
        crate::c_api::register_global_function_from_r88y(
            lua,
            "securecallmethod",
            securecallmethod::securecallmethod,
        )
    } else {
        secure_env::register_unknown_allowlist_function(
            lua,
            "securecallmethod",
            securecallmethod::securecallmethod,
        )
    }
}

fn register_secure_value_access(lua: &mut rilua::Lua) -> LuaResult<()> {
    // Both names are native only in `_G` (answer 375 c1). Wrath 3.3.5a predates the first.
    if crate::client_profile::ACTIVE != crate::client_profile::ClientProfile::Wrath {
        LuaApiMut::register_function(lua, "issecurevalue", value_access::issecurevalue)?;
    }
    LuaApiMut::register_function(
        lua,
        "issecurevariable",
        value_access::issecurevariable_override,
    )?;
    sim_system::lua_api::globals::loader_script_bindings::register_private(
        lua.state_mut(),
        "__sim_mark_slot_taint",
        value_access::mark_slot_taint,
    );
    value_access::register_value_access_fallbacks(lua)?;
    // The native lists of Mists, Era and Anniversary have the same four helpers.
    if crate::client_profile::ACTIVE != crate::client_profile::ClientProfile::Wrath {
        retail_secret_helpers::register(lua)?;
    }
    secret_values::register_scrub_fallbacks(lua)
}

/// Register a fallback when nil; Retail uses the verified R88y destination flag. Evidence: pr46-49-decomp-answers.md, sections R88y.y1.
fn register_if_missing(lua: &mut rilua::Lua, name: &str, func: rilua::RustFn) -> LuaResult<()> {
    if crate::client_profile::has_secure_publication_table() {
        return crate::c_api::register_global_function_if_missing_from_r88y(lua, name, func);
    }

    if LuaApiMut::get_global_val(lua, name) == Val::Nil {
        // Other profiles retain the existing allowlist route; their flags remain UNKNOWN.
        secure_env::register_unknown_allowlist_function(lua, name, func)?;
    }
    Ok(())
}
