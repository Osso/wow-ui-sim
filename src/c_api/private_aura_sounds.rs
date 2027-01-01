pub(crate) use sim_combat::c_api::private_aura_sounds::register;
mod inputs;
#[cfg(not(classic_client_api))]
pub(crate) mod playback;
pub use inputs::{AuraSoundRegistration, PrivateAuraSoundRegistrations};
#[cfg(not(classic_client_api))]
pub use playback::AuraSoundPlayback;
