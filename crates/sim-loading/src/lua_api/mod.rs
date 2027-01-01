pub mod animation;
pub mod client_events;
pub mod env;
pub mod execution_budget;
pub mod frame;
pub mod game_data;
pub mod global_slots;
pub mod globals;
pub mod hot_literals;
pub mod loader_env;
pub mod methods;
pub mod script_helpers;
pub mod simple_html;
pub mod state;
pub mod state_types;
pub mod taint;
pub mod timer_layout;
pub mod warnings;
pub mod workarounds;

// Re-export public types
pub(crate) use env::WowLuaAppData;
pub use state::AddonEnableSnapshot;
pub use state::AddonInfo;
pub use state::SimState;
