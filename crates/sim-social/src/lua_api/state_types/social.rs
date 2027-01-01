#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub use sim_base::lua_api::state_types::social::BattleNetAccountFeatures;
#[cfg(any(
    feature = "retail-12-1-5",
    feature = "client-wowforever",
    feature = "client-wrath"
))]
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub use sim_base::lua_api::state_types::social::BattleNetConnectionState;
#[cfg(any(
    any(feature = "retail-12-1-5", feature = "client-wowforever"),
    any(modern_retail_api, classic_client_api, feature = "client-wrath"),
    feature = "client-wrath"
))]
pub use sim_base::lua_api::state_types::social::BnetBlockedEntry;
pub use sim_base::lua_api::state_types::social::BnetFriend;
pub use sim_base::lua_api::state_types::social::BnetFriendInvite;
pub use sim_base::lua_api::state_types::social::BnetGameAccount;
pub use sim_base::lua_api::state_types::social::CharacterNameSeparator;
#[cfg(modern_retail_api)]
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub use sim_base::lua_api::state_types::social::PlayerBattleNetInfo;
pub use sim_base::lua_api::state_types::social::SEEDED_LOCAL_CHARACTER_NAME;
pub use sim_base::lua_api::state_types::social::SocialFriend;
