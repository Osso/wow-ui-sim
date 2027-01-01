#[cfg(any(
    feature = "retail-12-1-5",
    feature = "client-wowforever",
    feature = "client-wrath",
    classic_client_api
))]
pub(crate) use sim_base::c_api::c_friend_list::bnet_friend_display_index;
