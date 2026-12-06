//! Weekly Rewards and Great Vault client models.
use rilua::LuaResult;
use rilua::vm::state::LuaState;

pub(crate) mod activities;

#[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
mod progress;
#[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
pub use progress::ActivityTierProgress;
pub mod vault;

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    #[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
    progress::register(state)?;
    vault::register(state)
}

#[cfg(feature = "client-wowforever")]
pub(super) use progress::supply_progress;
