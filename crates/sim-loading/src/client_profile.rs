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
pub(crate) use sim_base::client_profile::CLASSIC_EXPANSION_LEVEL;
pub use sim_base::client_profile::ClientProfile;
pub(crate) use sim_base::client_profile::HAS_FONT_STRING_SCALE_ANIMATION_MODE;
pub(crate) use sim_base::client_profile::HAS_ROUND_LAYOUT;
pub(crate) use sim_base::client_profile::XML_HAS_LAYOUT_FLAGS;
pub use sim_base::client_profile::has_secure_publication_table;
pub use sim_base::client_profile::is_active_retail_12_1_5;
