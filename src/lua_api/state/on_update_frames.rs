//! The frames with an update handler, in the order in which the client calls them.

use std::collections::{HashMap, HashSet};

/// The newest registration runs first. A handler that is removed and set again before the next
/// update keeps its place; after an update without a handler it counts as new.
/// INFERRED from the client run of the wowless test 'OnUpdate invocation order'.
#[derive(Default)]
pub struct OnUpdateFrames {
    registrations: HashMap<u64, Registration>,
    next_sequence: u64,
}

struct Registration {
    sequence: u64,
    is_active: bool,
}

impl OnUpdateFrames {
    pub fn insert(&mut self, frame_id: u64) {
        let sequence = self.next_sequence;
        self.next_sequence += 1;
        self.registrations
            .entry(frame_id)
            .or_insert(Registration {
                sequence,
                is_active: true,
            })
            .is_active = true;
    }

    pub fn remove(&mut self, frame_id: u64) {
        if let Some(registration) = self.registrations.get_mut(&frame_id) {
            registration.is_active = false;
        }
    }

    pub fn contains(&self, frame_id: u64) -> bool {
        self.registrations
            .get(&frame_id)
            .is_some_and(|registration| registration.is_active)
    }

    pub fn iter(&self) -> impl Iterator<Item = u64> + '_ {
        self.registrations
            .iter()
            .filter(|(_, registration)| registration.is_active)
            .map(|(&frame_id, _)| frame_id)
    }

    /// Make the active frames the same as `tracked`; frames that stay keep their places.
    pub fn synchronize(&mut self, tracked: &HashSet<u64>) {
        let gone: Vec<u64> = self.iter().filter(|id| !tracked.contains(id)).collect();
        for frame_id in gone {
            self.remove(frame_id);
        }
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
        self.registrations.retain(|&frame_id, _| is_kept(frame_id));
    }

    pub fn clear(&mut self) {
        self.registrations.clear();
    }

    /// Begin an update: forget the removed frames and give the others, newest first.
    pub fn begin_update(&mut self) -> Vec<u64> {
        self.registrations
            .retain(|_, registration| registration.is_active);
        let mut frame_ids: Vec<u64> = self.registrations.keys().copied().collect();
        frame_ids.sort_unstable_by_key(|id| std::cmp::Reverse(self.registrations[id].sequence));
        frame_ids
    }
}
