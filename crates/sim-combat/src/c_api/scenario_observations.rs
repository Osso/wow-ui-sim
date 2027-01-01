//! Typed host observations for otherwise unmodeled client services.
//! See docs/admin-api/scenario-observations.md for the input contracts.
//! The empty observation is not a claim about native login state.
use super::helpers::{read_input, register_methods, set_table_array};
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string, create_table};
use crate::lua_bridge::{FromStack, TableBuilder};
use sim_base::c_api::scenario_observations::project;
#[cfg(ptr_forever_api)]
pub mod gamepad_targeting;
pub mod group_activity;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub mod inspect_guild;
pub mod interaction_catalog;
pub mod weekly_reward_status;
