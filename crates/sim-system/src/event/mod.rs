//! Event system facade with composition-owned validation policy.
pub use sim_event::Event;
pub use sim_event::EventArg;
pub use sim_event::EventQueue;
pub mod valid_events;
pub use valid_events::is_callback_event;
pub use valid_events::is_frame_event;
