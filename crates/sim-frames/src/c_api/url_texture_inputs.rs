//! Re-exports the data-only state types from state_types.

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub use crate::lua_api::state_types::data::url_texture_inputs::*;
