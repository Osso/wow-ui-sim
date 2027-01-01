use std::ops::RangeInclusive;

#[derive(Clone, Debug)]
pub struct Region {
    pub x: RangeInclusive<f64>,
    pub y: RangeInclusive<f64>,
    pub file_id: u32,
    pub atlas: Option<String>,
    pub placement: [f64; 6],
}

#[derive(Clone, Debug)]
pub struct Pulse {
    pub file_id: u32,
    pub atlas: Option<String>,
    pub placement: [f64; 6],
}
