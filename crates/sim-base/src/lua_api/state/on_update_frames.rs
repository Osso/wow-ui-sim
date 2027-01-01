//! The one list of updated frames, in the order in which the client calls them (clean-room
//! answer 513).

use std::collections::HashMap;

use rustc_hash::FxHashSet;

/// VERIFIED for Mists; INFERRED for Era, Anniversary and Wrath. The other clients call the
/// oldest entry first (VERIFIED).
const NEWEST_FIRST: bool = !crate::client_profile::ACTIVE.shares_retail_12_api();

/// Changes wait for `settle`, so a walk never sees a change of its own handlers.
#[derive(Debug, Default)]
pub struct OnUpdateFrames {
    /// Frames with an update handler and the time of their registration.
    handlers: HashMap<u64, u64>,
    /// Frames that were shown, moved or got a new mode, and the time of the first such change
    /// since the last `settle`. It also counts for their descendants.
    requests: HashMap<u64, u64>,
    /// The entries of the last walk, oldest first.
    entries: Vec<u64>,
    clock: u64,
    settled_at: u64,
}

impl OnUpdateFrames {
    pub fn insert(&mut self, frame_id: u64) {
        let now = self.advance_clock();
        self.handlers.entry(frame_id).or_insert(now);
    }

    pub fn remove(&mut self, frame_id: u64) {
        self.handlers.remove(&frame_id);
    }

    /// `frame_id` and its descendants can qualify now.
    pub fn request(&mut self, frame_id: u64) {
        let now = self.advance_clock();
        self.requests.entry(frame_id).or_insert(now);
    }

    pub fn contains(&self, frame_id: u64) -> bool {
        self.handlers.contains_key(&frame_id)
    }

    pub fn iter(&self) -> impl Iterator<Item = u64> + '_ {
        self.handlers.keys().copied()
    }

    /// The entries of the last walk, oldest first.
    pub fn entries(&self) -> &[u64] {
        &self.entries
    }

    /// Make the frames with a handler the same as `tracked`.
    pub fn synchronize(&mut self, tracked: &std::collections::HashSet<u64>) {
        self.handlers.retain(|id, _| tracked.contains(id));
        let mut missing: Vec<u64> = tracked
            .iter()
            .copied()
            .filter(|&id| !self.contains(id))
            .collect();
        missing.sort_unstable();
        for frame_id in missing {
            self.insert(frame_id);
        }
    }

    pub fn retain(&mut self, mut is_kept: impl FnMut(u64) -> bool) {
        self.handlers.retain(|&frame_id, _| is_kept(frame_id));
    }

    pub fn clear(&mut self) {
        *self = Self::default();
    }

    /// The pass before a walk: entries that do not qualify leave, the others keep their places,
    /// and new ones enter in the order of the changes. Returns the frames in walk order.
    pub fn settle(
        &mut self,
        qualified: &FxHashSet<u64>,
        parent_of: impl Fn(u64) -> Option<u64>,
    ) -> Vec<u64> {
        self.entries.retain(|id| qualified.contains(id));
        if self.entries.len() < qualified.len() {
            let entering = self.entering_frames(qualified, parent_of);
            self.entries.extend(entering);
        }
        self.requests.clear();
        self.settled_at = self.clock;
        let mut walk = self.entries.clone();
        if NEWEST_FIRST {
            walk.reverse();
        }
        walk
    }

    fn entering_frames(
        &self,
        qualified: &FxHashSet<u64>,
        parent_of: impl Fn(u64) -> Option<u64>,
    ) -> Vec<u64> {
        let present: FxHashSet<u64> = self.entries.iter().copied().collect();
        // INFERRED: frames that one Show of a parent brings in enter in the order of creation.
        let mut entering: Vec<(u64, u64)> = qualified
            .difference(&present)
            .map(|&id| (self.time_of_entry(id, &parent_of), id))
            .collect();
        entering.sort_unstable();
        entering.into_iter().map(|(_, id)| id).collect()
    }

    fn time_of_entry(&self, frame_id: u64, parent_of: impl Fn(u64) -> Option<u64>) -> u64 {
        let registered_at = self.handlers.get(&frame_id).copied().unwrap_or(u64::MAX);
        if registered_at >= self.settled_at {
            return registered_at;
        }
        std::iter::successors(Some(frame_id), |&id| parent_of(id))
            .filter_map(|id| self.requests.get(&id).copied())
            .min()
            .unwrap_or(u64::MAX)
    }

    fn advance_clock(&mut self) -> u64 {
        let now = self.clock;
        self.clock += 1;
        now
    }
}
