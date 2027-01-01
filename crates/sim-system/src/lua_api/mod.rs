//! Lua API bindings implementing WoW's addon API.

pub mod addon_modules;
pub mod addon_scan;
mod builtin_frames;
pub mod client_events;
pub mod diagnostics;
pub mod env;
pub mod env_convert;
pub mod env_events;
pub mod env_init;
pub mod env_lifecycle;
pub mod env_runtime;
pub mod event_callback_lists;
#[cfg(not(feature = "client-wrath"))]
pub(crate) use env_runtime::set_display_size_from_lua;
pub mod execution_budget;
pub mod frame;
pub mod game_data;
pub mod global_slots;
pub mod globals;
pub mod handler_timing;
pub mod hot_literals;
pub mod key_dispatch;
pub mod layout;
pub mod loader_env;
pub mod manual_clock;
pub mod manual_timers;
pub mod message_frame;
pub mod methods;
pub mod mouseover;
pub mod performance_inputs;
pub mod script_helpers;
#[cfg(feature = "forbidden-aspects")]
pub mod script_object_transfer;
pub mod sim_substates;
pub mod spellcast_events;
pub mod start_pools;
pub mod state;
pub mod state_types;
pub mod string_format;
pub mod string_format_legacy;
pub mod taint;
pub mod timer_dispatch;
pub mod timer_layout;
pub mod timer_processing;
pub mod warnings;
pub mod wrath_arguments;

// Re-export public types
pub(crate) use env::WowLuaAppData;
pub use state::AddonInfo;
pub use state::SimState;

// Crate-internal re-exports
pub(crate) use env::next_timer_id;
