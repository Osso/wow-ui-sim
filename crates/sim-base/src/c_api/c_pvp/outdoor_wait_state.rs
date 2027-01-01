//! Supplied world-state values for outdoor PvP timers.
use std::time::{SystemTime, UNIX_EPOCH};

pub use crate::lua_api::state_types::data::pvp_fields::OutdoorPvpWorldState;

/// UI map of the zone.
pub const WINTERGRASP: i32 = 123;

impl OutdoorPvpWorldState {
    pub fn set_wait(&mut self, map_id: i32, seconds: Option<u32>) -> Result<(), String> {
        let (gate, deadline) =
            wait_keys(map_id).ok_or_else(|| format!("map {map_id} has no outdoor battle"))?;
        self.values.insert(gate, i64::from(seconds.is_some()));
        if let Some(seconds) = seconds {
            let now = unix_seconds()?;
            self.values.insert(deadline, now + i64::from(seconds));
        }
        Ok(())
    }
}

pub fn wait_keys(map_id: i32) -> Option<(i32, i32)> {
    match map_id {
        WINTERGRASP => Some((3801, 4354)),
        244 => Some((5387, 5332)),
        _ => None,
    }
}

pub fn unix_seconds() -> Result<i64, String> {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_secs() as i64)
        .map_err(|error| format!("system clock precedes Unix epoch: {error}"))
}
