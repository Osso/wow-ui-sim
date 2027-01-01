//! Reverse anchor lookup by native widget ID, preserving each set's iteration order.

use rustc_hash::{FxHashMap, FxHashSet};

/// Creation IDs up to the registry's normal startup capacity use direct indexing.
/// Larger IDs (including special coordinate roots) do not enlarge this vector.
const DENSE_ID_LIMIT: u64 = super::WidgetRegistry::INITIAL_CAPACITY as u64;

type Dependents = FxHashSet<u64>;

#[derive(Debug, Default)]
pub(super) struct AnchorDependents {
    /// The sets are boxed, so an ID without dependents costs one pointer.
    dense: Vec<Option<Box<Dependents>>>,
    sparse: FxHashMap<u64, Dependents>,
}

impl AnchorDependents {
    #[inline]
    pub(super) fn get(&self, id: &u64) -> Option<&Dependents> {
        if *id < DENSE_ID_LIMIT {
            return self.dense.get(*id as usize)?.as_deref();
        }
        self.sparse.get(id)
    }

    pub(super) fn insert(&mut self, target: u64, dependent: u64) -> bool {
        if target >= DENSE_ID_LIMIT {
            return self.sparse.entry(target).or_default().insert(dependent);
        }
        let index = target as usize;
        if self.dense.len() <= index {
            self.dense.resize_with(index + 1, || None);
        }
        self.dense[index].get_or_insert_default().insert(dependent)
    }

    pub(super) fn remove(&mut self, target: u64, dependent: u64) {
        if target >= DENSE_ID_LIMIT {
            self.remove_sparse(target, dependent);
            return;
        }
        let Some(slot) = self.dense.get_mut(target as usize) else {
            return;
        };
        if let Some(set) = slot {
            set.remove(&dependent);
            if set.is_empty() {
                *slot = None;
            }
        }
    }

    fn remove_sparse(&mut self, target: u64, dependent: u64) {
        let Some(set) = self.sparse.get_mut(&target) else {
            return;
        };
        set.remove(&dependent);
        if set.is_empty() {
            self.sparse.remove(&target);
        }
    }

    pub(super) fn clear(&mut self) {
        self.dense.clear();
        self.sparse.clear();
    }

    pub(super) fn storage_estimate_bytes(&self) -> usize {
        let slots = self.dense.capacity() * std::mem::size_of::<Option<Box<Dependents>>>();
        let boxed = self.dense.iter().flatten().count() * std::mem::size_of::<Dependents>();
        let sparse = self.sparse.capacity() * std::mem::size_of::<(u64, Dependents)>();
        let dense_sets = self.dense.iter().flatten().map(Box::as_ref);
        let sets = dense_sets.chain(self.sparse.values());
        slots
            + boxed
            + sparse
            + sets
                .map(|set| set.capacity() * std::mem::size_of::<u64>())
                .sum::<usize>()
    }
}
