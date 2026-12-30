//! Compact frame storage with direct indexing of consecutive creation IDs.
use super::WidgetRegistry;
use crate::widget::Frame;
use rustc_hash::FxHashMap;

#[derive(Debug, Default)]
pub(super) struct FrameStorage {
    frames: Vec<Frame>,
    // Keep the keyed index for nonconsecutive IDs and the existing iteration order.
    indices: FxHashMap<u64, usize>,
    dense_start: u64,
    dense_len: usize,
}

impl FrameStorage {
    pub(super) fn with_capacity(capacity: usize) -> Self {
        Self {
            frames: Vec::with_capacity(capacity),
            indices: FxHashMap::with_capacity_and_hasher(capacity, Default::default()),
            ..Self::default()
        }
    }

    #[inline]
    fn index(&self, id: &u64) -> Option<usize> {
        let offset = id.wrapping_sub(self.dense_start);
        if offset < self.dense_len as u64 {
            return Some(offset as usize);
        }
        self.indices.get(id).copied()
    }

    #[inline]
    pub(super) fn get(&self, id: &u64) -> Option<&Frame> {
        self.frames.get(self.index(id)?)
    }

    #[inline]
    pub(super) fn get_mut(&mut self, id: &u64) -> Option<&mut Frame> {
        let index = self.index(id)?;
        self.frames.get_mut(index)
    }

    pub(super) fn contains_key(&self, id: &u64) -> bool {
        self.index(id).is_some()
    }

    pub(super) fn insert(&mut self, id: u64, frame: Frame) {
        if let Some(index) = self.index(&id) {
            self.frames[index] = frame;
            return;
        }
        let index = self.frames.len();
        if index == 0 {
            self.dense_start = id;
        }
        if index == self.dense_len && id.checked_sub(self.dense_start) == Some(index as u64) {
            self.dense_len += 1;
        }
        self.indices.insert(id, index);
        self.reserve_step();
        self.frames.push(frame);
    }

    /// Above the start capacity the list grows by a sixteenth: doubling took 32 MB for the
    /// few objects that Forever has above it.
    fn reserve_step(&mut self) {
        let len = self.frames.len();
        if len == self.frames.capacity() && len >= WidgetRegistry::INITIAL_CAPACITY {
            self.frames.reserve_exact(len / 16);
        }
    }

    pub(super) fn keys(&self) -> impl Iterator<Item = &u64> {
        self.indices.keys()
    }

    pub(super) fn iter(&self) -> impl Iterator<Item = (&u64, &Frame)> {
        self.indices
            .iter()
            .map(|(id, &index)| (id, &self.frames[index]))
    }

    pub(super) fn frames_in_insertion_order(&self) -> &[Frame] {
        &self.frames
    }

    pub(super) fn values(&self) -> impl Iterator<Item = &Frame> {
        self.iter().map(|(_, frame)| frame)
    }

    pub(super) fn for_each_mut(&mut self, mut visit: impl FnMut(u64, &mut Frame)) {
        for (&id, &index) in &self.indices {
            visit(id, &mut self.frames[index]);
        }
    }

    pub(super) fn storage_estimate_bytes(&self) -> usize {
        self.frames.capacity() * std::mem::size_of::<Frame>()
            + self.frames.len() * std::mem::size_of::<crate::widget::FrameCold>()
            + self.indices.capacity() * std::mem::size_of::<(u64, usize)>()
            + self
                .frames
                .iter()
                .map(Frame::storage_estimate_bytes)
                .sum::<usize>()
    }
}

#[cfg(test)]
mod tests {
    use crate::widget::{Frame, WidgetRegistry, WidgetType};

    fn register_frame(registry: &mut WidgetRegistry, id: u64, width: f32) {
        let mut frame = Frame::new(WidgetType::Frame, None, None);
        frame.id = id;
        frame.width = width;
        registry.register(frame);
    }

    #[test]
    fn a_full_list_grows_by_a_small_step() {
        let full = WidgetRegistry::INITIAL_CAPACITY;
        let mut storage = super::FrameStorage::with_capacity(full);
        for id in 0..=full as u64 {
            storage.insert(id, Frame::new(WidgetType::Frame, None, None));
        }
        assert!(storage.get(&(full as u64)).is_some());
        assert!(storage.frames.capacity() <= full + full / 16);
    }

    #[test]
    fn consecutive_and_sparse_ids_remain_addressable_after_replacement() {
        let mut registry = WidgetRegistry::default();
        let ids = [100, 101, u64::MAX - 1, 102, 5];
        for id in ids {
            register_frame(&mut registry, id, 10.0);
        }
        register_frame(&mut registry, 101, 20.0);
        registry.get_mut(u64::MAX - 1).unwrap().width = 30.0;
        assert_eq!(registry.get(101).unwrap().width, 20.0);
        assert_eq!(registry.get(u64::MAX - 1).unwrap().width, 30.0);
        assert_eq!(registry.get(102).unwrap().width, 10.0);
        assert_eq!(registry.get(5).unwrap().width, 10.0);
        assert!(registry.get(103).is_none());
        let mut stored_ids: Vec<_> = registry.iter_ids().collect();
        stored_ids.sort_unstable();
        assert_eq!(stored_ids, [5, 100, 101, 102, u64::MAX - 1]);
        registry.clear_all_layout_rects();
        assert!(
            stored_ids
                .iter()
                .all(|id| registry.get(*id).unwrap().layout_rect.is_none())
        );
    }
}
