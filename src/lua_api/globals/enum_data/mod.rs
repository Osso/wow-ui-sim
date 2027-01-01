//! Enum constant data for WoW API.
//!
//! This module contains only DATA - static arrays of enum values.
//! The registration logic is in enum_api.rs.

pub use sim_base::lua_api::globals::enum_data::EnumDef;
pub use sim_base::lua_api::globals::enum_data::SeqEnumDef;
pub use sim_system::lua_api::globals::enum_data::EXPLICIT_ENUMS;
pub use sim_system::lua_api::globals::enum_data::SEQUENTIAL_ENUMS;
pub use sim_system::lua_api::globals::enum_data::VC_INIT_STATE;
mod addon_system;
mod classic;
mod combat_system;
mod edit_mode;
mod forever_shared;
mod game_system;
pub use forever_shared::{COMBAT_AUDIO_PULSE_ENUMS, ENUMS as FOREVER_SHARED_ENUMS};
mod widget;

pub use addon_system::*;
pub use classic::classic_enums;
pub use combat_system::*;
pub use edit_mode::*;
pub use game_system::*;
pub use widget::*;
