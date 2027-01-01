//! R88ad.7-10 Glue host state (VERIFIED Retail 12.1.5.70688, INFERRED other clients).
//!
//! Every default here is an empty host input unless the field documents
//! verified native image initialization. See `docs/specs/glue-state-r88ad.md`.

use crate::lua_api::WowLuaEnv;
pub use sim_base::lua_api::globals::real::glue_state::CharacterGroupInput;
pub use sim_base::lua_api::globals::real::glue_state::GlueAudioHandle;
pub use sim_base::lua_api::globals::real::glue_state::GlueAudioRequest;
pub use sim_base::lua_api::globals::real::glue_state::GlueAudioState;
pub use sim_base::lua_api::globals::real::glue_state::GlueHostState;
pub use sim_base::lua_api::globals::real::glue_state::GlueServerState;
pub use sim_base::lua_api::globals::real::glue_state::TimerunningConversionSettings;
pub(crate) use sim_combat::lua_api::globals::real::glue_state::register;
#[cfg(not(feature = "client-wrath"))]
pub(crate) use sim_combat::lua_api::globals::real::glue_state::register_undelete;
#[cfg(modern_retail_api)]
pub(super) mod groups;
#[cfg(not(feature = "client-wrath"))]
pub(crate) mod undelete;

/// Character groups of the list on Retail, PTR and Forever.
#[cfg(modern_retail_api)]
pub(crate) fn register_groups(state: &mut rilua::vm::state::LuaState) -> rilua::LuaResult<()> {
    groups::register(state)
}

/// R88ad.8 native update routine: store a differing value, then notify.
pub fn update_minimum_expansion_level(env: &WowLuaEnv, level: u32) -> crate::Result<()> {
    let previous = std::mem::replace(
        &mut env.state().borrow_mut().glue_state.minimum_expansion_level,
        level,
    );
    if previous != level {
        env.fire_event("MIN_EXPANSION_LEVEL_UPDATED")?;
    }
    Ok(())
}
