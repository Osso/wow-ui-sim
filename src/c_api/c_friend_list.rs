#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) use sim_social::c_api::c_friend_list::register_admin_legacy_mode;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) use sim_social::c_api::c_friend_list::register_legacy_mode;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) use sim_social::c_api::c_friend_list::set_battle_net_account_features;
pub(crate) use sim_social::c_api::c_friend_list::set_battle_net_friend_invite;
pub(crate) use sim_social::c_api::c_friend_list::set_battle_net_friend_of_friend;
pub(crate) use sim_social::c_api::c_friend_list::set_battle_net_friend_state;
#[cfg(any(feature = "client-wrath", classic_client_api))]
pub(crate) use sim_social::c_api::c_friend_list::set_battle_net_local_account_id;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) use sim_social::c_api::c_friend_list::set_player_battle_net_info;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) use sim_social::c_api::c_friend_list::set_social_blocked_entry;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) use sim_social::c_api::c_friend_list::set_social_ignore_name;
pub(crate) mod selected_ignore {
    pub(crate) use sim_social::c_api::c_friend_list::selected_ignore::register;
}

#[cfg(not(feature = "client-wrath"))]
pub(crate) mod current {
    pub(crate) use sim_social::c_api::c_friend_list::current::register;
}
