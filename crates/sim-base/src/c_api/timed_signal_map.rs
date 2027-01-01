use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy)]
pub struct SignalDeadline {
    pub time: f64,
    pub is_secret: bool,
}

#[derive(Debug, Default)]
pub struct TimedSignalMapState {
    pub signals: BTreeMap<i64, SignalDeadline>,
    pub owner_addon: Option<u16>,
}
