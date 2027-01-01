#[cfg(not(any(feature = "client-era", feature = "client-anniversary")))]
pub(crate) use sim_base::lua_api::globals::spellbook_data::player_slot;
