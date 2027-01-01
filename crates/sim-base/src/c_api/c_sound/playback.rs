// INFERRED: with no device, playback lasts until an explicit StopSound.
#[cfg(any(feature = "retail-12-1-0", feature = "client-wowforever"))]
#[derive(Default)]
pub struct HeadlessPlayback {
    last_handle: u32,
    pub volumes: std::collections::HashMap<u32, f64>,
}

#[cfg(any(feature = "retail-12-1-0", feature = "client-wowforever"))]
impl HeadlessPlayback {
    pub fn play(&mut self, volume: f64) -> Option<u32> {
        self.last_handle = self.last_handle.checked_add(1)?;
        self.volumes.insert(self.last_handle, volume);
        Some(self.last_handle)
    }

    pub fn stop(&mut self, handle: u32) {
        self.volumes.remove(&handle);
    }
}
