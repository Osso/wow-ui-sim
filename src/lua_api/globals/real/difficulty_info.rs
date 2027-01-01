#[cfg(all(
    any(feature = "retail-12-1-5", feature = "client-wowforever"),
    feature = "retail-12-1-5"
))]
pub(crate) use sim_quests::lua_api::globals::real::difficulty_info::register_all;
