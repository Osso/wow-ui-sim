//! Capacity queries over the modeled combat-trait loadout records.
use crate::lua_api::methods::borrow_state;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
mod retail;
#[cfg(feature = "client-retail")]
pub(crate) use retail::register;
#[cfg(feature = "client-wowforever")]
pub(crate) use retail::register_forever;
#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
pub(crate) use retail::{SavedLoadouts, publish_created_loadout, saved_config_info};

// Retail/Forever TraitConstantsDocumentation.lua MAX_COMBAT_TRAIT_CONFIGS.
const MAX_COMBAT_TRAIT_CONFIGS: usize = 40;

// INFERRED: the combat-trait configuration limit governs the current saved
// configuration collection. The native account/spec limit scope is unknown.
pub(crate) fn can_create_new_config(state: &mut LuaState) -> LuaResult<u32> {
    let count = borrow_state(state)?.talents.config_states.len();
    state.push(Val::Bool(count < MAX_COMBAT_TRAIT_CONFIGS));
    Ok(1)
}
