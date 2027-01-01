#[cfg(all(
    any(feature = "retail-12-1-5", feature = "client-wowforever"),
    feature = "retail-12-1-5"
))]
pub(crate) use sim_base::lua_api::globals::spellbook_data::player_knows_spell;
