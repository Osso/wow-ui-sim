//! Typed host observations for otherwise unmodeled client services.
//! See docs/admin-api/scenario-observations.md for the input contracts.
//! The empty observation is not a claim about native login state.
use super::helpers::read_input;
use super::helpers::register_methods;
use crate::lua_api::methods::borrow_state;
use crate::lua_api::methods::borrow_state_mut;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub mod inspect_guild;
pub mod upgrades;
