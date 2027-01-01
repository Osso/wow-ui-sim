//! Server-driven interaction dialogs: item text, petitions, duels, and
//! instance boot/lock countdowns.
//!
//! Each dialog is opened by a validated `A_Admin` host input that stands in for
//! the server packet, and the documented client requests (`CancelDuel`, `ItemTextNextPage`, ...) answer it by changing the modeled
//! dialog and firing the event the original Blizzard consumer listens to.

pub use sim_base::lua_api::globals::real::interaction_dialogs::DialogState;
mod duel;
mod item_text;
pub(crate) mod petition;
mod session_timers;

use crate::client_profile::ACTIVE;
use crate::lua_bridge::TableBuilder;
use rilua::LuaResult;

pub use item_text::ItemText;
pub use petition::Petition;
pub use session_timers::{InstanceLock, LockEncounter, SessionTimers};

pub(crate) fn register_all(lua: &mut rilua::Lua) -> LuaResult<()> {
    item_text::register_all(lua)?;
    petition::register_all(lua)?;
    #[cfg(not(feature = "client-wrath"))]
    duel::register_outgoing(lua)?;
    // The classic clients have their `CancelDuel` in `offer_verbs`.
    if ACTIVE.shares_retail_12_api() {
        duel::register_all(lua)?;
    }
    session_timers::register_all(lua)
}

pub(crate) fn register_admin(b: TableBuilder) -> LuaResult<TableBuilder> {
    let b = item_text::register_admin(b)?;
    let b = duel::register_admin(b)?;
    let b = petition::register_admin(b)?;
    session_timers::register_admin(b)
}
