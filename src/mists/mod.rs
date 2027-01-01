//! Registrations of Mists (5.5 Classic) only.

use crate::lua_api::globals::real;

pub mod post_load;

pub fn init(lua: &mut rilua::Lua) -> crate::Result<()> {
    crate::c_api::mists_talents::register(lua)?;
    crate::c_api::mists_glyphs::register(lua)?;
    real::mists_pet_specialization::register(lua)?;
    real::mists_eclipse::register(lua)?;
    real::mists_pvp_queues::register(lua)?;
    real::unit_health_knowledge::register(lua)?;
    real::legacy_quest_log::register_all(lua)?;
    real::legacy_skills::register_all(lua)?;
    Ok(())
}
