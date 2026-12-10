//! Per-pass memoization for frame geometry and bounded dependency traversal.
use rustc_hash::FxHashMap;

use crate::LayoutRect;
use crate::widget::WidgetRegistry;

/// Cached layout result: computed rect, validity and effective scale.
#[derive(Clone, Copy)]
pub struct CachedFrameLayout {
    pub rect: LayoutRect,
    pub rect_valid: bool,
    pub anchor_invalidated: bool,
    pub eff_scale: f32,
}

#[derive(Clone, Copy, Default)]
struct LayoutMemo {
    layout: Option<CachedFrameLayout>,
    recomputed: bool,
    anchor_depth: Option<u32>,
}

/// A bulk pass can amortize dense storage across roots and their descendants.
/// Small queries use sparse storage and allocate only for the IDs they visit.
const MAX_DENSE_ENTRIES_PER_ROOT: usize = 16;

/// Memoization cache for one frame-layout pass.
#[derive(Default)]
pub struct LayoutCache {
    dense_start: u64,
    dense: Vec<LayoutMemo>,
    /// Includes coordinate roots and missing IDs outside the registry span.
    sparse: FxHashMap<u64, LayoutMemo>,
    /// Scratch storage reused by sequential subtree and dependency walks.
    pub(crate) layout_stack: Vec<u64>,
    pub(crate) anchor_stack: Vec<(u64, u32)>,
}

impl LayoutCache {
    pub(crate) fn for_bulk(registry: &WidgetRegistry, root_count: usize) -> Self {
        let Some((start, len)) = dense_span(registry, root_count) else {
            return Self::default();
        };
        Self {
            dense_start: start,
            dense: vec![LayoutMemo::default(); len],
            ..Self::default()
        }
    }

    pub(crate) fn clear(&mut self) {
        self.dense.fill(LayoutMemo::default());
        self.sparse.clear();
        self.layout_stack.clear();
        self.anchor_stack.clear();
    }

    fn dense_index(&self, id: u64) -> Option<usize> {
        let offset = id.wrapping_sub(self.dense_start);
        (offset < self.dense.len() as u64).then_some(offset as usize)
    }

    fn entry(&self, id: u64) -> Option<&LayoutMemo> {
        match self.dense_index(id) {
            Some(index) => Some(&self.dense[index]),
            None => self.sparse.get(&id),
        }
    }

    fn entry_mut(&mut self, id: u64) -> &mut LayoutMemo {
        match self.dense_index(id) {
            Some(index) => &mut self.dense[index],
            None => self.sparse.entry(id).or_default(),
        }
    }

    pub(super) fn get(&self, id: u64) -> Option<CachedFrameLayout> {
        self.entry(id)?.layout
    }

    pub(super) fn insert(&mut self, id: u64, layout: CachedFrameLayout) {
        self.entry_mut(id).layout = Some(layout);
    }

    pub fn remove(&mut self, id: &u64) {
        if let Some(index) = self.dense_index(*id) {
            self.dense[index].layout = None;
        } else if let Some(entry) = self.sparse.get_mut(id) {
            entry.layout = None;
        }
    }

    /// Claim a stored-rect rewrite and install its cycle sentinel once per pass.
    pub(crate) fn claim_recompute(&mut self, id: u64) -> bool {
        let entry = self.entry_mut(id);
        if entry.recomputed {
            return false;
        }
        entry.recomputed = true;
        entry.layout = Some(super::missing_frame_layout());
        true
    }

    /// Revisit a target only if the shorter path can reach deeper dependents.
    pub(crate) fn claim_anchor_walk(&mut self, id: u64, depth: u32) -> bool {
        let entry = self.entry_mut(id);
        if entry.anchor_depth.is_some_and(|best| best <= depth) {
            return false;
        }
        entry.anchor_depth = Some(depth);
        true
    }
}

fn dense_span(registry: &WidgetRegistry, roots: usize) -> Option<(u64, usize)> {
    let (start, end) = registry.widget_id_span()?;
    let span = end.checked_sub(start)?.checked_add(1)?;
    let len = usize::try_from(span).ok()?;
    let max_len = roots.saturating_mul(MAX_DENSE_ENTRIES_PER_ROOT);
    (len <= max_len).then_some((start, len))
}
