#[derive(Clone, Copy, Debug)]
pub struct ThreatEntry {
    pub is_tanking: bool,
    pub status: u8,
    pub scaled_percent: f64,
    pub raw_percent: f64,
    pub threat_value: f64,
    pub percentage_of_lead: f64,
}

/// Simulator palette. The initial colors preserve the previous scenario, not native evidence.
#[derive(Clone, Debug)]
pub struct ThreatStatusPalette(pub [[f64; 3]; 4]);

impl Default for ThreatStatusPalette {
    fn default() -> Self {
        Self([
            [0.69, 0.69, 0.69],
            [1.0, 1.0, 0.47],
            [1.0, 0.6, 0.0],
            [1.0, 0.0, 0.0],
        ])
    }
}
