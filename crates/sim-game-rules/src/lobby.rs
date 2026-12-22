//! State supplied by the host for the mainline lobby queue.

// PlunderstormQueueState, LobbyMatchmakerInfoDocumentation.lua:125–128.
const NONE: i32 = 0;
const QUEUED: i32 = 1;
const PROPOSED: i32 = 2;
const SUSPENDED: i32 = 3;

#[derive(Debug, Clone, Default, PartialEq)]
pub struct LobbyQueue {
    active: bool,
    playlist: i32,
    status: i32,
    start_time: f64,
    response: Option<bool>,
}

impl LobbyQueue {
    /// The host supplies the snapshot, including its clock origin.
    pub fn from_snapshot(
        playlist: i32,
        status: i32,
        start_time: f64,
        active: bool,
    ) -> Option<Self> {
        let valid_status = (NONE..=SUSPENDED).contains(&status);
        let valid_start_time = start_time.is_finite() && start_time >= 0.0;
        (valid_status && valid_start_time).then_some(Self {
            active,
            playlist,
            status,
            start_time,
            response: None,
        })
    }

    pub fn is_active(&self) -> bool {
        self.active
    }

    pub fn set_queued(&mut self, queued: bool) {
        self.active = queued;
        self.status = if queued { QUEUED } else { NONE };
    }

    pub fn playlist(&self) -> i32 {
        self.playlist
    }

    pub fn status(&self) -> i32 {
        self.status
    }

    pub fn start_time(&self) -> f64 {
        self.start_time
    }

    pub fn is_proposed(&self) -> bool {
        self.status == PROPOSED
    }

    /// Local clear retains the playlist and start time.
    pub fn abandon(&mut self) {
        self.set_queued(false);
    }

    /// Declining a queue pop also clears its clock origin.
    pub fn decline(&mut self) {
        self.abandon();
        self.start_time = 0.0;
    }

    /// Submission is independent of the current local queue state.
    pub fn record_response(&mut self, accept: bool) {
        self.response = Some(accept);
    }

    pub fn response(&self) -> Option<bool> {
        self.response
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn abandon_retains_the_clock_origin_but_decline_clears_it() {
        let mut queue = LobbyQueue::from_snapshot(3, PROPOSED, 12.5, true).unwrap();
        assert!(queue.is_active());
        assert!(queue.is_proposed());
        assert_eq!(queue.response(), None);
        queue.abandon();
        assert!(!queue.is_active());
        assert_eq!(queue.status(), NONE);
        assert_eq!(queue.playlist(), 3);
        assert_eq!(queue.start_time(), 12.5);

        let mut queue = LobbyQueue::from_snapshot(3, PROPOSED, 12.5, true).unwrap();
        queue.decline();
        assert!(!queue.is_active());
        assert_eq!(queue.status(), NONE);
        assert_eq!(queue.playlist(), 3);
        assert_eq!(queue.start_time(), 0.0);
        queue.record_response(false);
        assert_eq!(queue.response(), Some(false));
    }

    #[test]
    fn snapshot_rejects_invalid_status_or_clock_origin() {
        for (status, start_time) in [
            (4, 2.0),
            (QUEUED, -0.1),
            (QUEUED, f64::NAN),
            (QUEUED, f64::INFINITY),
        ] {
            assert!(LobbyQueue::from_snapshot(3, status, start_time, true).is_none());
        }
        let queue = LobbyQueue::from_snapshot(3, SUSPENDED, 0.0, false).unwrap();
        assert_eq!(queue.status(), SUSPENDED);
        assert!(!queue.is_active());
    }
}
