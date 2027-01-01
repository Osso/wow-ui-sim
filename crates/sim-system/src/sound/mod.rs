//! Audio playback for WoW UI sounds via rodio.
//!
//! SoundKit IDs resolve to CASC fileDataIDs and are cached under
//! `~/.cache/wow-ui-sim/sounds`. When the `sound` feature is disabled (e.g.
//! during tests), all methods are no-ops and `SoundManager::new()` always
//! returns `None`.

#[cfg(feature = "sound")]
pub mod real;

#[cfg(feature = "sound")]
pub(crate) use real::SUPPORTED_SOUND_KITS;

#[cfg(not(feature = "sound"))]
pub mod stub;
