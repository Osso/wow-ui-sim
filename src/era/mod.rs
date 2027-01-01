//! Registrations of Era and Anniversary only. Both clients serve the vanilla content.

use crate::lua_api::globals::real;

pub fn init(lua: &mut rilua::Lua) -> crate::Result<()> {
    real::legacy_skills::register_all(lua)?;
    real::legacy_talents::register_shared(lua)?;
    real::unit_health_knowledge::register(lua)?;
    real::legacy_quest_log::register_all(lua)?;
    Ok(())
}
