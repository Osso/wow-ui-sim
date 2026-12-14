//! Audio playback for WoW UI sounds via rodio.
//!
//! SoundKit IDs resolve to CASC fileDataIDs and are cached under
//! `~/.cache/wow-ui-sim/sounds`. When the `sound` feature is disabled (e.g.
//! during tests), all methods are no-ops and `SoundManager::new()` always
//! returns `None`.

#[cfg(feature = "sound")]
mod real;

#[cfg(all(
    feature = "sound",
    any(feature = "retail-12-1-0", feature = "client-wowforever")
))]
pub(crate) use real::SUPPORTED_SOUND_KITS;
#[cfg(feature = "sound")]
pub use real::SoundManager;

#[cfg(not(feature = "sound"))]
mod stub;

#[cfg(all(
    not(feature = "sound"),
    any(feature = "retail-12-1-0", feature = "client-wowforever")
))]
pub(crate) use stub::SUPPORTED_SOUND_KITS;
#[cfg(not(feature = "sound"))]
pub use stub::SoundManager;
