//! Server-driven interaction dialogs: item text, petitions, duels, and
//! instance boot/lock countdowns.
//!
//! Each dialog is opened by a validated `A_Admin` host input that stands in for
//! the server packet, and the documented client requests (`CancelDuel`, `ItemTextNextPage`, ...) answer it by changing the modeled
//! dialog and firing the event the original Blizzard consumer listens to.

pub(crate) use sim_base::lua_api::globals::real::interaction_dialogs::Arg;
pub(crate) use sim_base::lua_api::globals::real::interaction_dialogs::fire;
pub(crate) use sim_base::lua_api::globals::real::interaction_dialogs::push_optional_string;
pub mod duel;
pub mod petition;
pub mod session_timers;
