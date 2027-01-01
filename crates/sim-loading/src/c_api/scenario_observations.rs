//! Typed host observations for otherwise unmodeled client services.
//! See docs/admin-api/scenario-observations.md for the input contracts.
//! The empty observation is not a claim about native login state.
use super::helpers::{read_input, register_methods, set_table_array};
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string, create_table};
use sim_base::c_api::scenario_observations::numbers;
use sim_base::c_api::scenario_observations::project;
pub mod client_catalog;
pub mod content_availability;
pub mod service_catalog;
