/// INFERRED: unconfigured category values are zero; categories are independent,
/// shared across specs, and not coupled to playback or CVars.
#[cfg(any(feature = "retail-12-0-5", feature = "client-wowforever"))]
#[derive(Debug, Default)]
pub struct CategorySettings {
    pub voices: std::collections::HashMap<i32, f64>,
    pub volumes: std::collections::HashMap<i32, f64>,
}
