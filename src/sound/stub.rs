/// No-op sound manager used when the `sound` feature is disabled.
pub struct SoundManager;

/// SoundKit IDs the simulator can resolve to an audio file. Mirrors the
/// `sound`-feature table in `real.rs`; headless playback establishes a
/// handle only for these kits.
#[cfg(any(feature = "retail-12-1-0", feature = "client-wowforever"))]
pub(crate) const SUPPORTED_SOUND_KITS: &[u32] = &[
    829, 830, 836, 839, 841, 850, 851, 856, 857, 858, 207757, 207758,
];

impl SoundManager {
    pub fn new() -> Option<Self> {
        None
    }

    pub fn play_sound(&mut self, _soundkit_id: u32) -> Option<u32> {
        None
    }

    pub fn play_sound_file(&mut self, _path: &str) -> Option<u32> {
        None
    }

    pub fn stop_sound(&mut self, _handle: u32) {}

    pub fn set_volume(&mut self, _handle: u32, _volume: f32) {}

    pub fn playing_volume(&self, _handle: u32) -> Option<f32> {
        None
    }

    pub fn is_playing(&self, _handle: u32) -> bool {
        false
    }

    pub fn cleanup(&mut self) {}
}
