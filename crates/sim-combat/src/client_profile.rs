#[cfg(all(
    not(feature = "client-wrath"),
    not(feature = "client-mists"),
    not(feature = "client-era"),
    not(feature = "client-anniversary"),
    not(feature = "client-ptr"),
    feature = "profile-retail",
    not(feature = "client-wowforever"),
))]
pub use sim_base::client_profile::ACTIVE;
#[cfg(all(
    not(feature = "profile-retail"),
    not(feature = "client-wrath"),
    not(feature = "client-mists"),
    not(feature = "client-era"),
    not(feature = "client-anniversary"),
    feature = "client-ptr",
    not(feature = "client-wowforever"),
))]
pub use sim_base::client_profile::ACTIVE;
#[cfg(all(
    not(feature = "profile-retail"),
    not(feature = "client-ptr"),
    not(feature = "client-mists"),
    not(feature = "client-era"),
    not(feature = "client-anniversary"),
    feature = "client-wrath",
    not(feature = "client-wowforever"),
))]
pub use sim_base::client_profile::ACTIVE;
#[cfg(all(
    not(feature = "profile-retail"),
    not(feature = "client-ptr"),
    not(feature = "client-wrath"),
    not(feature = "client-era"),
    not(feature = "client-anniversary"),
    feature = "client-mists",
    not(feature = "client-wowforever"),
))]
pub use sim_base::client_profile::ACTIVE;
#[cfg(all(
    not(feature = "profile-retail"),
    not(feature = "client-ptr"),
    not(feature = "client-wrath"),
    not(feature = "client-mists"),
    not(feature = "client-anniversary"),
    feature = "client-era",
    not(feature = "client-wowforever"),
))]
pub use sim_base::client_profile::ACTIVE;
#[cfg(all(
    not(feature = "profile-retail"),
    not(feature = "client-ptr"),
    not(feature = "client-wrath"),
    not(feature = "client-mists"),
    not(feature = "client-era"),
    feature = "client-anniversary",
    not(feature = "client-wowforever"),
))]
pub use sim_base::client_profile::ACTIVE;
#[cfg(all(
    not(feature = "profile-retail"),
    not(feature = "client-ptr"),
    not(feature = "client-wrath"),
    not(feature = "client-mists"),
    not(feature = "client-era"),
    not(feature = "client-anniversary"),
    feature = "client-wowforever",
))]
pub use sim_base::client_profile::ACTIVE;
pub use sim_base::client_profile::ACTIVE_INTERFACE_VERSION;
pub use sim_base::client_profile::ClientProfile;
#[cfg(any(
    feature = "client-wrath",
    feature = "client-era",
    feature = "client-anniversary"
))]
pub use sim_base::client_profile::DEFAULT_MAX_PLAYER_LEVEL;
pub use sim_base::client_profile::LEARNS_FROM_CLASS_DATA;
pub use sim_base::client_profile::has_secure_publication_table;
pub use sim_base::client_profile::is_active_retail_12_1_5;
