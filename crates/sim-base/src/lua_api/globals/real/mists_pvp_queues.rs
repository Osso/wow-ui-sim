//! Rated and world PvP queues of the Mists PvP window (`Blizzard_PVPUI/Mists/Blizzard_PVPUI.lua`).

use std::time::Duration;

#[derive(Default)]
pub struct WorldPvpQueues {
    /// Battlefield of the last `BATTLEFIELD_AUTO_QUEUE` offer.
    pub auto_offer: Option<i32>,
    /// Battlefield of the last `WORLD_PVP_QUEUE` offer.
    pub offer: Option<i32>,
    pub joined: Option<JoinedQueue>,
}

impl WorldPvpQueues {
    pub fn offered(&self, is_auto: bool) -> Option<i32> {
        if is_auto { self.auto_offer } else { self.offer }
    }
}

pub struct JoinedQueue {
    pub battlefield: i32,
    pub since: Duration,
}
