//! Temporary Lua workarounds with explicit retirement paths.

pub(crate) mod build_identity_defaults;
pub(crate) mod glue_chat_edit_box;

#[cfg(feature = "client-wrath")]
pub(crate) mod wrath_startup_defaults;

pub(crate) mod debug_environment_defaults;
pub(crate) mod secure_env_global_snapshot;
pub(crate) mod secure_legacy_unit_globals;
