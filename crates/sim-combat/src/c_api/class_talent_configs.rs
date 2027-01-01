//! Capacity queries over the modeled combat-trait loadout records.
use crate::lua_api::methods::borrow_state;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub mod retail;
#[cfg(modern_retail_api)]
pub(crate) use retail::register;
#[cfg(modern_retail_api)]
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) use retail::saved_config_info;

// Retail/Forever TraitConstantsDocumentation.lua MAX_COMBAT_TRAIT_CONFIGS.
const MAX_COMBAT_TRAIT_CONFIGS: usize = 40;

// INFERRED: the combat-trait configuration limit governs the current saved
// configuration collection. The native account/spec limit scope is unknown.
pub(crate) fn can_create_new_config(state: &mut LuaState) -> LuaResult<u32> {
    let count = borrow_state(state)?.talents.config_states.len();
    state.push(Val::Bool(count < MAX_COMBAT_TRAIT_CONFIGS));
    Ok(1)
}
