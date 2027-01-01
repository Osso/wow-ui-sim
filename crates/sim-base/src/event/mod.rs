//! Event system facade with composition-owned validation policy.
pub use sim_event::Event;
pub use sim_event::EventArg;
pub use sim_event::EventQueue;
pub use sim_event::ScriptRegistry;
mod ptr_documented_events;
pub mod valid_events;
pub use valid_events::is_restricted_event;
pub use valid_events::is_valid_event;
