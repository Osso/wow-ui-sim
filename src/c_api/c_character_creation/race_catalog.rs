#[cfg(modern_retail_api)]
pub(crate) use sim_housing::c_api::c_character_creation::race_catalog::publish_player_character_data;
#[cfg(all(not(classic_client_api), not(feature = "client-wrath")))]
pub(crate) use sim_housing::c_api::c_character_creation::race_catalog::race_faction_flags;
