//! Typed host observations for otherwise unmodeled client services.
//! See docs/admin-api/scenario-observations.md for the input contracts.
//! The empty observation is not a claim about native login state.
use super::helpers::read_input;
use super::helpers::register_methods;
use crate::lua_api::methods::borrow_state;
use crate::lua_api::methods::borrow_state_mut;
use crate::lua_api::methods::create_string;
#[cfg(modern_retail_api)]
use crate::lua_bridge::FromStack;
#[cfg(modern_retail_api)]
use crate::lua_bridge::TableBuilder;
use sim_base::c_api::scenario_observations::project;
#[cfg(modern_retail_api)]
pub mod bulletin;
pub mod housing_observation;
#[cfg(modern_retail_api)]
pub mod mount_equipment;
pub mod pet_displays;
