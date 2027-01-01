//! Typed host observations for otherwise unmodeled client services.
//! See docs/admin-api/scenario-observations.md for the input contracts.
//! The empty observation is not a claim about native login state.
use super::helpers::{read_input, register_methods, set_table_array};
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string, create_table};
use crate::lua_bridge::{FromStack, TableBuilder};
use sim_base::c_api::scenario_observations::numbers;
use sim_base::c_api::scenario_observations::project;
pub mod advancement_readings;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub mod anima_display;
pub mod catalog_readings;
pub mod console_catalog;
pub mod gamepad_bindings;
#[cfg(feature = "client-wowforever")]
pub mod gamepad_raw;
pub mod layout_catalog;
pub mod modeled_reads;
pub mod player_features;
