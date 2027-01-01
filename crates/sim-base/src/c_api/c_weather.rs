/// Clear/zero is the simulator's initial state, not an observed native default.
#[cfg(feature = "weather-state")]
#[derive(Clone, Copy, Default)]
pub struct WeatherState {
    pub weather_type: u8,
    pub intensity: f64,
}
