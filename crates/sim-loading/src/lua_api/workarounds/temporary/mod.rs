//! Temporary Lua workarounds with explicit retirement paths.

pub mod build_identity_defaults;

#[cfg(feature = "client-wrath")]
pub mod wrath_startup_defaults;

pub mod debug_environment_defaults;
pub mod secure_env_global_snapshot;
pub mod secure_legacy_unit_globals;
