//! rilua equivalents of security_api.rs, secure_env.rs, and loader_env.rs.
//!
//! # Security functions (security_api.rs counterpart)
//!
//! `securecallmethod`, taint helpers (`issecretvalue`, `canaccessvalue`,
//! `canaccessallvalues`, `canaccesstable`), scrub pass-throughs, SecureHandler
//! stubs, state/attribute driver stubs, and `SecureCmdOptionParse`.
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

mod cmd_option;
#[cfg(feature = "retail-12-0-5")]
pub(crate) use cmd_option::{resolve_cmd_option, resolve_cmd_option_with_unit};
mod environment;
mod loader_env;
mod retail_secret_helpers;
pub(super) mod secret_values;
mod secure_env;
mod secure_handler;
mod securecallmethod;
mod state_drivers;
mod value_access;

pub use loader_env::{compile_chunk_rilua, exec_chunk_rilua};
pub(crate) use secure_env::{
    SECURE_ENV_BASE_NAMES_KEY, mark_secure_replay_state, native_registration_destinations,
    publish_secure_env_key_if_vacant, register_native_function_if_missing_with_flags,
    register_native_function_with_flags, register_pair_list_function,
    register_unknown_allowlist_function, secure_env_table, secure_replay_env_table,
    set_secure_env_key_state,
};
pub use secure_env::{
    create_secure_environment, create_secure_replay_environment, mark_secure, mark_secure_state,
};

pub(crate) use secret_values::register_retail_secret_values;
pub(crate) use value_access::named_view_target;

/// Register the secure-environment base helpers before the shared secure table is built.
pub(crate) fn register_environment_helpers(lua: &mut rilua::Lua) -> LuaResult<()> {
    environment::register_environment_helpers(lua)
}

/// Register security globals through their classified publication routes.
pub fn register_all(lua: &mut rilua::Lua) -> LuaResult<()> {
    register_secure_callmethod(lua)?;
    register_secure_value_access(lua)?;
    register_secure_handler_stubs(lua)?;
    register_secure_command_option_parse(lua)
}

fn register_secure_callmethod(lua: &mut rilua::Lua) -> LuaResult<()> {
    if crate::client_profile::is_active_retail_12_1_5() {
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
    // Wrath 3.3.5a predates the function.
    if crate::client_profile::ACTIVE != crate::client_profile::ClientProfile::Wrath {
        secure_env::register_unknown_allowlist_function(
            lua,
            "issecurevalue",
            value_access::issecurevalue,
        )?;
    }
    secure_env::register_unknown_allowlist_function(
        lua,
        "issecurevariable",
        value_access::issecurevariable_override,
    )?;
    secure_env::register_simulator_secure_helper(
        lua,
        "__sim_mark_secret_value",
        value_access::mark_secret_values,
    )?;
    secure_env::register_simulator_secure_helper(
        lua,
        "__sim_mark_slot_taint",
        value_access::mark_slot_taint,
    )?;
    value_access::register_value_access_fallbacks(lua)?;
    // Forever FrameScriptDocumentation.lua declares the same four helpers.
    if crate::client_profile::ACTIVE.uses_secret_values() {
        retail_secret_helpers::register(lua)?;
    }
    secret_values::register_scrub_fallbacks(lua)
}

fn register_secure_handler_stubs(lua: &mut rilua::Lua) -> LuaResult<()> {
    secure_handler::register_secure_handler_stubs(lua)?;
    state_drivers::register_state_driver_stubs(lua)
}

fn register_secure_command_option_parse(lua: &mut rilua::Lua) -> LuaResult<()> {
    // UNKNOWN (R88k.7): retained secure allowlist entry; native flags are not established. Evidence: pr46-49-decomp-answers.md, sections R88k.7.
    secure_env::register_unknown_allowlist_function(
        lua,
        "SecureCmdOptionParse",
        cmd_option::secure_cmd_option_parse,
    )
}

/// Register a fallback when nil; Retail uses the verified R88y destination flag. Evidence: pr46-49-decomp-answers.md, sections R88y.y1.
fn register_if_missing(lua: &mut rilua::Lua, name: &str, func: rilua::RustFn) -> LuaResult<()> {
    if crate::client_profile::is_active_retail_12_1_5() {
        return crate::c_api::register_global_function_if_missing_from_r88y(lua, name, func);
    }

    if LuaApiMut::get_global_val(lua, name) == Val::Nil {
        // Other profiles retain the existing allowlist route; their flags remain UNKNOWN.
        secure_env::register_unknown_allowlist_function(lua, name, func)?;
    }
    Ok(())
}
