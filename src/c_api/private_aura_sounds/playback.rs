pub use sim_base::c_api::private_aura_sounds::playback::AuraSoundPlayback;
#[cfg(any(feature = "retail-12-0-5", feature = "client-wowforever"))]
pub(crate) use sim_combat::c_api::private_aura_sounds::playback::tick;
