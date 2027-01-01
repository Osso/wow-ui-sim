//! Sound-kit requests share one model across C_Sound and the legacy global.

pub(super) use sim_system::c_api::c_sound::register;
#[cfg(any(feature = "retail-12-1-0", feature = "client-wowforever"))]
mod options;
#[cfg(feature = "retail-12-1-5")]
pub(crate) mod vocal_errors;
#[cfg(any(feature = "retail-12-1-0", feature = "client-wowforever"))]
pub use options::PlaySoundRequest;
