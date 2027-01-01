#[cfg(any(
    any(feature = "client-era", feature = "client-anniversary"),
    feature = "client-mists",
    feature = "client-wrath"
))]
pub(crate) use sim_quests::lua_api::globals::real::legacy_quest_log::register_all;
