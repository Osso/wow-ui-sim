//! Reverse anchor lookup by native widget ID, preserving each set's iteration order.

use rustc_hash::{FxHashMap, FxHashSet};

/// Creation IDs up to the registry's normal startup capacity use direct indexing.
/// Larger IDs (including special coordinate roots) do not enlarge this vector.
const DENSE_ID_LIMIT: u64 = super::WidgetRegistry::INITIAL_CAPACITY as u64;

type Dependents = FxHashSet<u64>;

/// Reverse-index dependents in layout-walk visit order, stored reversed so
/// a forward iteration yields stack-push order. The set arm materializes
/// its (non-double-ended) hash iteration order once.
pub(crate) enum DependentsWalk<'a> {
    Set(Vec<u64>),
    Ordered(&'a [u64]),
}

impl<'a> DependentsWalk<'a> {
    pub(crate) fn rev_ids(self) -> DependentsRevIter<'a> {
        match self {
            Self::Set(ids) => DependentsRevIter::Owned(ids.into_iter()),
            Self::Ordered(ids) => {
                DependentsRevIter::Slice(ids.iter().rev().copied())
            }
        }
    }
}

pub(crate) enum DependentsRevIter<'a> {
    Owned(std::vec::IntoIter<u64>),
    Slice(std::iter::Copied<std::iter::Rev<std::slice::Iter<'a, u64>>>),
}

impl Iterator for DependentsRevIter<'_> {
    type Item = u64;

    fn next(&mut self) -> Option<u64> {
        match self {
            Self::Owned(iter) => iter.next(),
            Self::Slice(iter) => iter.next(),
        }
    }
}

#[derive(Debug, Default)]
pub(super) struct AnchorDependents {
    dense: Vec<Option<Dependents>>,
    sparse: FxHashMap<u64, Dependents>,
}

impl AnchorDependents {
    pub(super) fn get(&self, id: &u64) -> Option<&Dependents> {
        if *id < DENSE_ID_LIMIT {
            return self.dense.get(*id as usize)?.as_ref();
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
        let slots = self.dense.capacity() * std::mem::size_of::<Option<Dependents>>();
        let sparse = self.sparse.capacity() * std::mem::size_of::<(u64, Dependents)>();
        let sets = self.dense.iter().flatten().chain(self.sparse.values());
        slots
            + sparse
            + sets
                .map(|set| set.capacity() * std::mem::size_of::<u64>())
                .sum::<usize>()
    }

    /// Dependents in the insertion order a layout walk must visit them:
    /// hash-set iteration order for sparse targets, insertion order when an
    /// ordered mirror exists for a dense target.
    pub(super) fn dependents_in_walk_order<'a>(
        &'a self,
        target: u64,
        ordered: Option<&'a [u64]>,
    ) -> Option<DependentsWalk<'a>> {
        if target < DENSE_ID_LIMIT
            && let Some(ids) = ordered
        {
            return Some(DependentsWalk::Ordered(ids));
        }
        self.get(&target).map(|set| {
            let mut ids: Vec<u64> = set.iter().copied().collect();
            ids.reverse();
            DependentsWalk::Set(ids)
        })
    }
}
