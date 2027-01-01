#[cfg(any(
    feature = "retail-12-1-5",
    feature = "client-wowforever",
    feature = "client-wrath",
    classic_client_api
))]
pub use sim_base::lua_api::state_types::social::BnetFriend;
#[cfg(any(
    feature = "retail-12-1-5",
    feature = "client-wowforever",
    feature = "client-wrath",
    classic_client_api
))]
pub use sim_base::lua_api::state_types::social::BnetFriendInvite;
#[cfg(test)]
pub use sim_base::lua_api::state_types::social::SEEDED_LOCAL_CHARACTER_GUID;
