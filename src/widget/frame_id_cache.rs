//! Frame-ID memoization for an immutable registry traversal.
use super::WidgetRegistry;
use rustc_hash::FxHashMap;

const MAX_DENSE_SPAN: u64 = WidgetRegistry::INITIAL_CAPACITY as u64;

pub(crate) struct FrameIdCache<T> {
    start: u64,
    dense: Vec<Option<T>>,
    sparse: FxHashMap<u64, T>,
}

impl<T: Copy> FrameIdCache<T> {
    pub(crate) fn new(registry: &WidgetRegistry) -> Self {
        let (start, len) = dense_span(registry).unwrap_or_default();
        Self {
            start,
            dense: vec![None; len],
            sparse: FxHashMap::default(),
        }
    }

    pub(crate) fn get(&self, id: u64) -> Option<T> {
        let offset = id.wrapping_sub(self.start);
        if offset < self.dense.len() as u64 {
            return self.dense[offset as usize];
        }
        self.sparse.get(&id).copied()
    }

    pub(crate) fn insert(&mut self, id: u64, value: T) {
        let offset = id.wrapping_sub(self.start);
        if offset < self.dense.len() as u64 {
            self.dense[offset as usize] = Some(value);
        } else {
            self.sparse.insert(id, value);
        }
    }
}

fn dense_span(registry: &WidgetRegistry) -> Option<(u64, usize)> {
    let (start, end) = registry.widget_id_span()?;
    let len = end.checked_sub(start)?.checked_add(1)?;
    (len <= MAX_DENSE_SPAN).then_some((start, len as usize))
}
