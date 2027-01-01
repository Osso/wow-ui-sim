#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub use sim_base::c_api::c_ping_texture_kits::PingDefaultOption;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub use sim_base::c_api::c_ping_texture_kits::PingDefaultOptions;
#[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
pub use sim_base::c_api::c_ping_texture_kits::PingTextureKits;
#[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
#[cfg(feature = "retail-12-0-0")]
pub(crate) use sim_system::c_api::c_ping_texture_kits::register;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) use sim_system::c_api::c_ping_texture_kits::register_admin;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) use sim_system::c_api::c_ping_texture_kits::register_default_options;
