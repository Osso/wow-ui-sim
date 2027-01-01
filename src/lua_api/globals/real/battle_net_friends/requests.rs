#[cfg(any(feature = "client-wrath", classic_client_api))]
#[cfg(any(classic_client_api, feature = "client-wrath"))]
pub(super) use sim_quests::lua_api::globals::real::battle_net_friends::requests::register;
pub(super) use sim_quests::lua_api::globals::real::battle_net_friends::requests::register_by_id;
