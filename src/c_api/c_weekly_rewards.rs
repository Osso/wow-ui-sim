//! Weekly Rewards and Great Vault client models.
use rilua::LuaResult;
use rilua::vm::state::LuaState;

pub(crate) mod activities;

#[cfg(feature = "retail-12-0-0")]
mod progress;
#[cfg(feature = "retail-12-0-0")]
pub use progress::ActivityTierProgress;
pub mod vault;

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    #[cfg(feature = "retail-12-0-0")]
    progress::register(state)?;
    vault::register(state)
}
