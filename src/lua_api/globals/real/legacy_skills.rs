pub use sim_base::lua_api::globals::real::legacy_skills::Skill;
#[cfg(any(feature = "client-wrath", vanilla_client_api))]
pub(crate) use sim_system::lua_api::globals::real::legacy_skills::profession_at;
#[cfg(any(
    any(feature = "client-era", feature = "client-anniversary"),
    feature = "client-mists",
    feature = "client-wrath"
))]
pub(crate) use sim_system::lua_api::globals::real::legacy_skills::register_all;
