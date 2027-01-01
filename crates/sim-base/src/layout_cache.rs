//! Per-pass memoization for frame geometry and bounded dependency traversal.
use rustc_hash::{FxHashMap, FxHashSet};
use std::cell::Cell;
use std::num::NonZeroU8;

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
    // In-progress sentinels also count as cycle-dependent when read.
    depends_on_cycle: bool,
    anchor_depth: Option<NonZeroU8>,
}

pub(crate) enum LayoutRecompute {
    AlreadyStored,
    Resolve,
    Reuse(CachedFrameLayout),
}

/// A bulk pass starts with sparse storage and changes to dense storage when it has
/// visited more than one of this many IDs. The number of roots does not tell the
/// work: one root can have thousands of descendants, and an idle pass has none.
const DENSE_IDS_PER_VISIT: usize = 16;

/// Memoization cache for one frame-layout pass.
#[derive(Default)]
pub struct LayoutCache {
    dense_start: u64,
    /// IDs from `dense_start` that a bulk pass can store densely; zero outside of a bulk pass.
    dense_span: usize,
    dense: Vec<LayoutMemo>,
    /// Includes coordinate roots and missing IDs outside the registry span.
    sparse: FxHashMap<u64, LayoutMemo>,
    cycle_observations: Cell<u64>,
    /// Restrict the heartbeat's reverse walk, not recursive anchor calculations.
    pub(crate) heartbeat_demand: Option<FxHashSet<u64>>,
    /// A layout outside of a layout pass: it does not resolve the targets of its regions.
    pub(crate) outside_pass: bool,
    /// Scratch storage reused by sequential subtree and dependency walks.
    pub(crate) layout_stack: Vec<u64>,
    pub(crate) anchor_stack: Vec<(u64, u8)>,
}

impl LayoutCache {
    pub(crate) fn for_bulk(registry: &WidgetRegistry) -> Self {
        let (dense_start, dense_span) = id_span(registry).unwrap_or_default();
        Self {
            dense_start,
            dense_span,
            ..Self::default()
        }
    }

    pub(crate) fn outside_pass() -> Self {
        Self {
            outside_pass: true,
            ..Self::default()
        }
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
        if self.dense.len() < self.dense_span
            && self.sparse.len() * DENSE_IDS_PER_VISIT > self.dense_span
        {
            self.make_dense();
        }
        match self.dense_index(id) {
            Some(index) => &mut self.dense[index],
            None => self.sparse.entry(id).or_default(),
        }
    }

    fn make_dense(&mut self) {
        self.dense = vec![LayoutMemo::default(); self.dense_span];
        for (id, memo) in std::mem::take(&mut self.sparse) {
            *self.entry_mut(id) = memo;
        }
    }

    pub(super) fn get(&self, id: u64) -> Option<CachedFrameLayout> {
        let entry = self.entry(id)?;
        if entry.depends_on_cycle {
            self.cycle_observations
                .set(self.cycle_observations.get().wrapping_add(1));
        }
        entry.layout
    }

    /// One entry touch for a resolve: `Some` on memo hit (including an
    /// in-progress cycle sentinel), otherwise install the sentinel and
    /// return `None` so the caller resolves and stores.
    pub(super) fn claim_for_resolve(&mut self, id: u64) -> Option<CachedFrameLayout> {
        let entry = self.entry_mut(id);
        if let Some(layout) = entry.layout {
            if entry.depends_on_cycle {
                self.cycle_observations
                    .set(self.cycle_observations.get().wrapping_add(1));
            }
            return Some(layout);
        }
        install_cycle_sentinel(entry);
        None
    }

    pub(super) fn cycle_observations(&self) -> u64 {
        self.cycle_observations.get()
    }

    pub(super) fn store_resolution(
        &mut self,
        id: u64,
        layout: CachedFrameLayout,
        previous_observations: u64,
    ) {
        let depends_on_cycle = self.cycle_observations() != previous_observations;
        if let Some(index) = self.dense_index(id) {
            let entry = &mut self.dense[index];
            entry.depends_on_cycle = depends_on_cycle;
            entry.layout = Some(layout);
            return;
        }
        let entry = self.sparse.entry(id).or_default();
        entry.depends_on_cycle = depends_on_cycle;
        entry.layout = Some(layout);
    }

    pub fn remove(&mut self, id: &u64) {
        if let Some(index) = self.dense_index(*id) {
            self.dense[index].layout = None;
            self.dense[index].depends_on_cycle = false;
        } else if let Some(entry) = self.sparse.get_mut(id) {
            entry.layout = None;
            entry.depends_on_cycle = false;
        }
    }

    /// A valid dependency calculation can be stored without resolving it again.
    /// Cycles retain the original traversal and re-resolution order.
    pub(crate) fn claim_recompute(&mut self, id: u64) -> LayoutRecompute {
        let bulk = self.dense_span > 0;
        let entry = self.entry_mut(id);
        if entry.recomputed {
            return LayoutRecompute::AlreadyStored;
        }
        entry.recomputed = true;
        let can_reuse = bulk && !entry.depends_on_cycle;
        if can_reuse
            && let Some(layout) = entry
                .layout
                .filter(|value| value.rect_valid && !value.anchor_invalidated)
        {
            return LayoutRecompute::Reuse(layout);
        }
        install_cycle_sentinel(entry);
        LayoutRecompute::Resolve
    }

    /// Whether `id`'s stored resolution is settled: cycle-free, rect-valid,
    /// and not anchor-invalidated (the memo-reuse bar). Unsettled
    /// resolutions keep the frame's rect-dirty mark so a later pass can
    /// re-resolve once missing or invalidated anchor targets recover.
    pub(crate) fn resolution_settled(&self, id: u64) -> bool {
        self.entry(id).is_some_and(|entry| {
            !entry.depends_on_cycle
                && entry
                    .layout
                    .is_some_and(|layout| layout.rect_valid && !layout.anchor_invalidated)
        })
    }

    /// Revisit a target only if the shorter path can reach deeper dependents.
    pub(crate) fn claim_anchor_walk(&mut self, id: u64, depth: u8) -> bool {
        // Store depth + 1 so absence takes no extra byte. The walk is depth-limited.
        let depth = NonZeroU8::new(depth + 1).expect("bounded anchor depth");
        let entry = self.entry_mut(id);
        if entry.anchor_depth.is_some_and(|best| best <= depth) {
            return false;
        }
        entry.anchor_depth = Some(depth);
        true
    }
}

fn install_cycle_sentinel(entry: &mut LayoutMemo) {
    entry.depends_on_cycle = true;
    entry.layout = Some(super::missing_frame_layout());
}

fn id_span(registry: &WidgetRegistry) -> Option<(u64, usize)> {
    let (start, end) = registry.widget_id_span()?;
    let span = end.checked_sub(start)?.checked_add(1)?;
    Some((start, usize::try_from(span).ok()?))
}
