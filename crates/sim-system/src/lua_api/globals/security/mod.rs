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

use rilua::LuaResult;

pub mod cmd_option;
mod environment;
mod hook_forbidden;
mod hooksecurefunc;
pub mod loader_env;
mod pcall_with_env;
pub mod secure_env;
pub mod securecallmethod;
pub mod value_access;
#[cfg(test)]
pub use secure_env::create_secure_environment;
pub use secure_env::mark_secure;
#[cfg(any(
    any(
        feature = "retail-12-1-5",
        feature = "client-wowforever",
        classic_client_api
    ),
    feature = "retail-12-1-5"
))]
pub(crate) use secure_env::register_native_function_with_flags;
pub(crate) use secure_env::secure_env_table;
pub(crate) use secure_env::set_secure_env_key_state;

pub(crate) use value_access::named_view_target;

/// Register the secure-environment base helpers before the shared secure table is built.
pub fn register_environment_helpers(lua: &mut rilua::Lua) -> LuaResult<()> {
    environment::register_environment_helpers(lua)
}

pub fn register_secure_command_option_parse(lua: &mut rilua::Lua) -> LuaResult<()> {
    // UNKNOWN (R88k.7): retained secure allowlist entry; native flags are not established. Evidence: pr46-49-decomp-answers.md, sections R88k.7.
    secure_env::register_unknown_allowlist_function(
        lua,
        "SecureCmdOptionParse",
        cmd_option::secure_cmd_option_parse,
    )
}
