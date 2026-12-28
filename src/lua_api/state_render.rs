//! Strata rendering, layout, and visibility methods for SimState.

use rustc_hash::{FxHashMap, FxHashSet};

use super::state::SimState;
use crate::widget::FrameIdCache;
#[path = "state_render_buckets.rs"]
mod state_render_buckets;
#[path = "state_render_groups.rs"]
mod state_render_groups;
#[path = "state_render_order.rs"]
mod state_render_order;
#[path = "state_render_repairs.rs"]
mod state_render_repairs;
use state_render_buckets::{
    dfs_emit, is_region, is_strata_root_boundary, should_trace_strata_invalidations,
    uses_parent_alpha_fallback,
};
use state_render_order::order_group_regions;
use state_render_repairs::{build_strata_bucket_repair_plan, splice_strata_bucket_repair};

struct ToplevelOwnerCache {
    owners: FrameIdCache<Option<(u64, u64)>>,
    path: Vec<u64>,
}

impl ToplevelOwnerCache {
    fn new(registry: &crate::widget::WidgetRegistry) -> Self {
        Self {
            owners: FrameIdCache::new(registry),
            path: Vec::new(),
        }
    }
}

struct RaisedToplevelSegment {
    owner_id: u64,
    show_order: u64,
    ids: Vec<u64>,
}

impl SimState {
    /// Initialize derived render state that must be propagated once after startup.
    pub fn initialize_render_state(&mut self) {
        self.widgets.propagate_all_effective_alpha();
        self.widgets.propagate_all_effective_scale();
    }

    /// Return render buckets with current layout, building order lazily if needed.
    pub fn get_strata_buckets(&mut self) -> Option<&Vec<Vec<u64>>> {
        if self.widgets.has_pending_layout_work() {
            self.ensure_layout_rects();
        }
        if self.strata_buckets.is_none() {
            let tree = self.build_strata_buckets();
            self.strata_buckets = Some(
                tree.iter()
                    .map(|bucket| order_group_regions(bucket, &self.widgets))
                    .collect(),
            );
            self.strata_tree_buckets = Some(tree);
        }
        self.strata_buckets.as_ref()
    }

    fn refresh_ordered_strata_bucket(&mut self, strata_idx: usize) {
        let tree = &self
            .strata_tree_buckets
            .as_ref()
            .expect("cached tree buckets")[strata_idx];
        let ordered = order_group_regions(tree, &self.widgets);
        self.strata_buckets.as_mut().expect("cached render buckets")[strata_idx] = ordered;
    }

    /// Build per-strata ID buckets for shown layout frames, sorted by render order.
    ///
    /// Alpha is filtered later while emitting render lists. Keeping transparent
    /// but shown frames in the order cache avoids rebuilding all strata buckets
    /// when fade animations cross alpha zero.
    fn build_strata_buckets(&mut self) -> Vec<Vec<u64>> {
        let (visible, strata_map) = self.collect_visible_strata();
        // For each strata, identify roots and DFS-emit in grouped order.
        let mut buckets = vec![Vec::new(); crate::widget::FrameStrata::COUNT];
        let mut raised_cache = ToplevelOwnerCache::new(&self.widgets);
        for (si, ids) in strata_map.iter().enumerate() {
            let (mut region_roots, mut roots) = self.partition_strata_roots(ids, si, &visible);
            self.sort_root_regions(&mut region_roots);
            self.sort_by_frame_level(&mut roots);
            let bucket = &mut buckets[si];
            bucket.extend(region_roots);
            for root_id in roots {
                dfs_emit(root_id, si, &self.widgets, &visible, bucket);
            }
            self.move_raised_toplevel_segments_after_regular(bucket, &mut raised_cache);
        }
        self.regroup_toplevel_subtrees(buckets, &mut raised_cache)
    }

    fn collect_visible_strata(&self) -> (FxHashSet<u64>, Vec<Vec<u64>>) {
        let mut visible = FxHashSet::default();
        let mut strata_map = vec![Vec::new(); crate::widget::FrameStrata::COUNT];
        let mut parent_visibility = FrameIdCache::new(&self.widgets);
        let mut visibility_path = Vec::new();
        for (id, frame) in self.widgets.iter_frames_in_insertion_order() {
            if !self.cached_strata_visibility(frame, &mut parent_visibility, &mut visibility_path) {
                continue;
            }
            visible.insert(id);
            strata_map[self.frame_bucket_strata(frame).as_index()].push(id);
        }
        (visible, strata_map)
    }

    fn cached_strata_visibility(
        &self,
        frame: &crate::widget::Frame,
        parents: &mut FrameIdCache<bool>,
        path: &mut Vec<u64>,
    ) -> bool {
        let displayed = frame.is_displayed();
        if !displayed && !hidden_region_can_render(frame) {
            return false;
        }
        let Some(parent) = frame.parent_id else {
            return displayed;
        };
        let visible = self.walk_strata_visibility(parent, parents, path);
        for id in path.drain(..) {
            parents.insert(id, visible);
        }
        visible
    }

    fn walk_strata_visibility(
        &self,
        mut id: u64,
        cache: &FrameIdCache<bool>,
        path: &mut Vec<u64>,
    ) -> bool {
        loop {
            if let Some(visible) = cache.get(id) {
                return visible;
            }
            path.push(id);
            let Some(frame) = self.widgets.get(id) else {
                return false;
            };
            if !frame.is_displayed() {
                return false;
            }
            let Some(parent) = frame.parent_id else {
                return true;
            };
            id = parent;
        }
    }

    fn move_raised_toplevel_segments_after_regular(
        &self,
        bucket: &mut Vec<u64>,
        raised_cache: &mut ToplevelOwnerCache,
    ) {
        if self.active_toplevel_show_orders.is_empty() {
            return;
        }
        let (regular_ids, mut segments) =
            self.partition_raised_toplevel_segments(bucket, raised_cache);
        segments.sort_by_key(|segment| (segment.show_order, segment.owner_id));

        bucket.extend(regular_ids);
        for mut segment in segments {
            if !self.draws_rows_above_its_background(segment.owner_id) {
                anchor_toplevel_owner(&mut segment.ids, segment.owner_id);
            }
            bucket.extend(segment.ids);
        }
    }

    /// A tooltip draws its row texts in its own slot, so its NineSlice and textures stay before it.
    fn draws_rows_above_its_background(&self, owner_id: u64) -> bool {
        self.widgets
            .get(owner_id)
            .is_some_and(|frame| frame.widget_type == crate::widget::WidgetType::GameTooltip)
    }

    fn partition_raised_toplevel_segments(
        &self,
        bucket: &mut Vec<u64>,
        raised_cache: &mut ToplevelOwnerCache,
    ) -> (Vec<u64>, Vec<RaisedToplevelSegment>) {
        let mut regular_ids = Vec::with_capacity(bucket.len());
        let mut segments = Vec::<RaisedToplevelSegment>::new();
        let mut segment_indices = FxHashMap::<u64, usize>::default();

        for id in bucket.drain(..) {
            match self.nearest_toplevel_owner(id, raised_cache, true) {
                Some((owner_id, show_order)) => append_raised_toplevel_id(
                    &mut segments,
                    &mut segment_indices,
                    owner_id,
                    show_order,
                    id,
                ),
                None => regular_ids.push(id),
            }
        }
        (regular_ids, segments)
    }

    fn nearest_toplevel_owner(
        &self,
        id: u64,
        cache: &mut ToplevelOwnerCache,
        raised_only: bool,
    ) -> Option<(u64, u64)> {
        if raised_only && self.active_toplevel_show_orders.is_empty() {
            return None;
        }
        if let Some(owner) = cache.owners.get(id) {
            return owner;
        }
        let owner = self.walk_toplevel_owner(id, &cache.owners, raised_only, &mut cache.path);
        for id in cache.path.drain(..) {
            cache.owners.insert(id, owner);
        }
        owner
    }

    fn walk_toplevel_owner(
        &self,
        id: u64,
        cache: &FrameIdCache<Option<(u64, u64)>>,
        raised_only: bool,
        path: &mut Vec<u64>,
    ) -> Option<(u64, u64)> {
        let mut current_id = Some(id);
        while let Some(frame_id) = current_id {
            if let Some(owner) = cache.get(frame_id) {
                return owner;
            }
            let frame = self.widgets.get(frame_id)?;
            path.push(frame_id);
            if is_strata_root_boundary(frame) {
                return None;
            }
            let order = self
                .active_toplevel_show_orders
                .get(&frame_id)
                .copied()
                .unwrap_or(0);
            if Self::is_eligible_toplevel_owner(frame, order, raised_only) {
                return Some((frame_id, order));
            }
            current_id = frame.parent_id;
        }
        None
    }

    fn is_eligible_toplevel_owner(
        frame: &crate::widget::Frame,
        order: u64,
        raised_only: bool,
    ) -> bool {
        if !frame.toplevel {
            return false;
        }
        if raised_only {
            return order > 0;
        }
        true
    }

    fn frame_belongs_in_strata_bucket(&self, id: u64, frame: &crate::widget::Frame) -> bool {
        self.widgets.is_ancestor_visible(id) || self.hidden_button_texture_has_visible_parent(frame)
    }

    fn hidden_button_texture_has_visible_parent(&self, frame: &crate::widget::Frame) -> bool {
        if !hidden_region_can_render(frame) {
            return false;
        }
        let Some(parent_id) = frame.parent_id else {
            return false;
        };
        let Some(key) = frame.parent_key.as_deref() else {
            return false;
        };
        self.widgets.child_slot_maps_to(parent_id, key, frame.id)
            && self.widgets.is_ancestor_visible(parent_id)
    }

    /// Find region and frame roots in one scan of the visible strata IDs.
    fn partition_strata_roots(
        &self,
        ids: &[u64],
        strata_idx: usize,
        visible: &FxHashSet<u64>,
    ) -> (Vec<u64>, Vec<u64>) {
        let mut regions = Vec::new();
        let mut frames = Vec::new();
        for &id in ids {
            let Some(frame) = self.widgets.get(id) else {
                continue;
            };
            if !self.is_strata_bucket_root(frame, strata_idx, visible) {
                continue;
            }
            if is_region(frame.widget_type) {
                regions.push(id);
            } else if !is_strata_root_boundary(frame) {
                frames.push(id);
            }
        }
        (regions, frames)
    }

    fn is_strata_bucket_root(
        &self,
        frame: &crate::widget::Frame,
        strata_idx: usize,
        visible: &FxHashSet<u64>,
    ) -> bool {
        let Some(parent_id) = frame.parent_id else {
            return true;
        };
        let Some(parent) = self.widgets.get(parent_id) else {
            return true;
        };
        let same_strata = self.frame_bucket_strata(parent).as_index() == strata_idx;
        !same_strata || !visible.contains(&parent_id) || is_strata_root_boundary(parent)
    }

    /// Sort root frame IDs so explicit Raise() wins within the same raw level.
    fn sort_by_frame_level(&self, ids: &mut [u64]) {
        ids.sort_by(|&a, &b| {
            let fa = self.widgets.get(a);
            let fb = self.widgets.get(b);
            match (fa, fb) {
                (Some(fa), Some(fb)) => {
                    (fa.frame_level, fa.raise_order, a).cmp(&(fb.frame_level, fb.raise_order, b))
                }
                _ => a.cmp(&b),
            }
        });
    }

    fn sort_root_regions(&self, ids: &mut [u64]) {
        ids.sort_by(|&a, &b| {
            let (frame_a, frame_b) = match (self.widgets.get(a), self.widgets.get(b)) {
                (Some(frame_a), Some(frame_b)) => (frame_a, frame_b),
                _ => return a.cmp(&b),
            };
            let type_flag = |frame: &crate::widget::Frame| -> u8 {
                u8::from(matches!(
                    frame.widget_type,
                    crate::widget::WidgetType::FontString | crate::widget::WidgetType::SimpleHTML
                ))
            };
            (
                frame_a.draw_layer as i32,
                frame_a.draw_sub_layer,
                type_flag(frame_a),
                a,
            )
                .cmp(&(
                    frame_b.draw_layer as i32,
                    frame_b.draw_sub_layer,
                    type_flag(frame_b),
                    b,
                ))
        });
    }

    /// Eagerly recompute layout rect for a frame and all its descendants.
    /// Called when layout-affecting properties change (anchors, size, scale, parent).
    /// Stores the computed rect on each Frame so the renderer can use it directly.
    pub fn invalidate_layout(&mut self, id: u64) {
        #[cfg(test)]
        self.note_layout_computation();
        let sw = self.screen_width;
        let sh = self.screen_height;
        let mut cache = crate::layout::LayoutCache::default();
        Self::recompute_layout_subtree(&mut self.widgets, id, sw, sh, &mut cache);
        // Frame positions may have changed — schedule hit grid re-insertion
        // so apply_hit_grid_changes updates stale rectangles.
        self.pending_hit_grid_changes.push((id, true));
    }

    /// Like `invalidate_layout` but also recomputes sibling frames anchored to
    /// `id`. Uses the reverse anchor index for O(k) lookup where k = number of
    /// dependents. Called by SetWidth/SetHeight/SetSize/SetScale/SetAtlas so
    /// that cross-frame-anchored siblings (e.g. three-slice Center) update.
    pub fn invalidate_layout_with_dependents(&mut self, id: u64) {
        let sw = self.screen_width;
        let sh = self.screen_height;
        let mut cache = crate::layout::LayoutCache::default();
        Self::recompute_layout_subtree(&mut self.widgets, id, sw, sh, &mut cache);
        Self::recompute_anchor_dependents(&mut self.widgets, id, sw, sh, &mut cache, 0);
        self.queue_hit_grid_layout_changes(id);
    }

    pub(crate) fn recompute_layout_subtree(
        widgets: &mut crate::widget::WidgetRegistry,
        id: u64,
        screen_width: f32,
        screen_height: f32,
        cache: &mut crate::layout::LayoutCache,
    ) {
        let mut stack = std::mem::take(&mut cache.layout_stack);
        Self::recompute_layout_node(widgets, id, screen_width, screen_height, cache, &mut stack);
        while let Some(id) = stack.pop() {
            Self::recompute_layout_node(
                widgets,
                id,
                screen_width,
                screen_height,
                cache,
                &mut stack,
            );
        }
        cache.layout_stack = stack;
    }

    fn recompute_layout_node(
        widgets: &mut crate::widget::WidgetRegistry,
        id: u64,
        screen_width: f32,
        screen_height: f32,
        cache: &mut crate::layout::LayoutCache,
        stack: &mut Vec<u64>,
    ) {
        let Some(layout) = Self::claim_node_layout(widgets, id, screen_width, screen_height, cache)
        else {
            return;
        };
        let previous = widgets.get(id).and_then(|frame| {
            let rect = frame.layout_rect?;
            Some((rect, frame.rect_valid))
        });
        let previous_valid_rect = previous.filter(|(_, valid)| *valid).map(|(rect, _)| rect);
        if let Some(children) = widgets.store_resolved_layout(id, layout) {
            stack.extend(children.iter().rev().copied());
        }
        // A target without a valid rect marks no dependents, but they move with it.
        if previous.is_some_and(|(rect, _)| rect != layout.rect) {
            widgets.mark_visual_dirty(id);
        }
        Self::settle_rect_dirty_after_store(widgets, id, layout.rect, previous_valid_rect, cache);
    }

    fn claim_node_layout(
        widgets: &mut crate::widget::WidgetRegistry,
        id: u64,
        screen_width: f32,
        screen_height: f32,
        cache: &mut crate::layout::LayoutCache,
    ) -> Option<crate::layout::CachedFrameLayout> {
        use crate::layout::LayoutRecompute;
        match cache.claim_recompute(id) {
            // Already stored this pass: children were queued when it stored.
            LayoutRecompute::AlreadyStored => None,
            // A dependency lookup computed this rectangle but never visited its children.
            LayoutRecompute::Reuse(layout) => Some(layout),
            LayoutRecompute::Resolve => Some(crate::layout::compute_frame_rect_with_sentinel(
                widgets,
                id,
                screen_width,
                screen_height,
                cache,
            )),
        }
    }

    /// After a settled store, cascade-mark reverse dependents when the
    /// rect changed or became valid (a dependent skips a point to a target
    /// without a valid rect), then retire this frame's own mark. Unsettled stores
    /// keep the mark and cascade nothing. Sound under repeated early
    /// resolves: each actual change re-marks dependents at store time.
    fn settle_rect_dirty_after_store(
        widgets: &mut crate::widget::WidgetRegistry,
        id: u64,
        rect: crate::LayoutRect,
        previous_valid_rect: Option<crate::LayoutRect>,
        cache: &crate::layout::LayoutCache,
    ) {
        if !cache.resolution_settled(id) {
            return;
        }
        if previous_valid_rect != Some(rect) {
            widgets.mark_anchor_dependents_rect_dirty(id);
        }
        widgets.clear_rect_dirty(id);
    }
    fn defer_skipped_heartbeat_node(widgets: &mut crate::widget::WidgetRegistry, id: u64) {
        if widgets
            .get(id)
            .is_some_and(|frame| frame.rect_needs_resolution)
        {
            widgets.mark_deferred_dependent(id);
        }
        widgets.mark_invalid_deferred_dependents(id);
    }

    /// Recompute frames anchored to `target_id` using the reverse index.
    /// Recurses into dependents-of-dependents so that transitive anchor chains
    /// (e.g. TitleCanvasSpacerFrame → ScrollContainer → overlay buttons) all
    /// get updated in a single pass.
    pub(crate) fn recompute_anchor_dependents(
        widgets: &mut crate::widget::WidgetRegistry,
        target_id: u64,
        sw: f32,
        sh: f32,
        cache: &mut crate::layout::LayoutCache,
        depth: u8,
    ) {
        let mut stack = std::mem::take(&mut cache.anchor_stack);
        push_anchor_dependents(widgets, target_id, depth, cache, &mut stack);
        while let Some((id, depth)) = stack.pop() {
            // A needed target does not make all of its reverse dependents roots.
            if cache
                .heartbeat_demand
                .as_ref()
                .is_some_and(|demanded| !demanded.contains(&id))
            {
                Self::defer_skipped_heartbeat_node(widgets, id);
                continue;
            }
            Self::recompute_layout_subtree(widgets, id, sw, sh, cache);
            push_anchor_dependents(widgets, id, depth, cache, &mut stack);
        }
        cache.anchor_stack = stack;
    }

    /// Ensure every frame has a layout_rect and resolve every dirty root.
    /// Synchronous geometry, hit testing, and rendering keep this full pass.
    pub fn ensure_layout_rects(&mut self) {
        let Some((mut cache, has_pending)) = self.start_layout_pass() else {
            return;
        };
        let dirty = self.widgets.drain_rect_dirty();
        self.finish_layout_pass(&mut cache, has_pending, &dirty);
    }

    /// CLEANROOM-VERIFIED (Retail 0x14050e3c0 / Forever 0x140520f30):
    /// independent heartbeat roots require effective visibility. Hidden anchor
    /// targets can still resolve when a visible frame needs them.
    pub fn ensure_heartbeat_layout_rects(&mut self) {
        let Some((mut cache, has_pending)) = self.start_layout_pass() else {
            return;
        };
        let profile = crate::client_profile::ACTIVE;
        let dirty = if profile.shares_retail_12_api() {
            let (roots, demanded) = self.widgets.select_heartbeat_rect_work();
            if profile.uses_wowless_pass_geometry() {
                cache.heartbeat_demand = Some(demanded);
            }
            roots.into_iter().collect()
        } else {
            self.widgets.drain_rect_dirty()
        };
        self.finish_layout_pass(&mut cache, has_pending, &dirty);
    }

    fn start_layout_pass(&mut self) -> Option<(crate::layout::LayoutCache, bool)> {
        let roots = self.widgets.layout_work_count();
        if roots == 0 {
            return None;
        }
        let mut cache = crate::layout::LayoutCache::for_bulk(&self.widgets, roots);
        let pending = self.widgets.drain_pending_layout();
        let has_pending = !pending.is_empty();
        self.resolve_pending_layout(&pending, &mut cache);
        Some((cache, has_pending))
    }

    fn finish_layout_pass(
        &mut self,
        cache: &mut crate::layout::LayoutCache,
        has_pending: bool,
        dirty: &[u64],
    ) {
        if dirty.is_empty() {
            return;
        }
        if has_pending {
            cache.clear();
        }
        self.resolve_dirty_layout(dirty, cache);
    }

    fn resolve_pending_layout(
        &mut self,
        pending: &FxHashSet<u64>,
        cache: &mut crate::layout::LayoutCache,
    ) {
        let sw = self.screen_width;
        let sh = self.screen_height;
        let pending_root_ids: Vec<u64> = pending
            .iter()
            .copied()
            .filter(|id| {
                self.widgets
                    .get(*id)
                    .and_then(|f| f.parent_id)
                    .is_none_or(|parent_id| !pending.contains(&parent_id))
            })
            .collect();
        for id in pending_root_ids {
            if self
                .widgets
                .get(id)
                .is_some_and(|f| f.layout_rect.is_none())
            {
                Self::recompute_layout_subtree(&mut self.widgets, id, sw, sh, cache);
                // Pending subtrees are usually clean; skip the walk when no
                // frame in this subtree is rect-dirty (rect_dirty_ids empty).
                if self.widgets.has_any_rect_dirty() {
                    self.widgets.clear_rect_dirty_subtree(id);
                }
            }
        }
    }

    fn resolve_dirty_layout(&mut self, dirty: &[u64], cache: &mut crate::layout::LayoutCache) {
        let sw = self.screen_width;
        let sh = self.screen_height;
        for &id in dirty {
            Self::recompute_layout_subtree(&mut self.widgets, id, sw, sh, cache);
            Self::recompute_anchor_dependents(&mut self.widgets, id, sw, sh, cache, 0);
        }
    }

    #[cfg(test)]
    pub(crate) fn note_layout_computation(&self) {
        let count = self.geometry_layout_computations.get();
        self.geometry_layout_computations.set(count + 1);
    }

    /// A modern geometry getter commits just its target. Leave dependent
    /// rectangles for their own queries or the regular layout pass (W3).
    pub(crate) fn resolve_queried_layout(&mut self, id: u64) {
        #[cfg(test)]
        self.note_layout_computation();
        let mut cache = crate::layout::LayoutCache::default();
        let layout = crate::layout::compute_frame_rect_cached(
            &self.widgets,
            id,
            self.screen_width,
            self.screen_height,
            &mut cache,
        );
        let Some(frame) = self.widgets.get(id) else {
            return;
        };
        let changed =
            frame.layout_rect != Some(layout.rect) || frame.rect_valid != layout.rect_valid;
        if changed {
            self.widgets.invalidate_queried_rect_chain(id);
            self.widgets.mark_anchor_dependents_rect_dirty(id);
            // The next pass finds this rect in place and marks nothing.
            self.widgets.mark_visual_dirty(id);
            self.queue_hit_grid_layout_changes(id);
        }
        self.widgets.store_resolved_layout(id, layout);
        if cache.resolution_settled(id) {
            self.widgets.clear_rect_dirty(id);
        }
        if changed {
            self.widgets.queue_child_layout(id);
        }
    }

    /// Resolve the dirty subtree for legacy getters and render queries.
    ///
    /// Fast path: when `id` is directly in `rect_dirty_ids` (common during
    /// loading — SetPoint marks dirty, then GetRect resolves), skips the
    /// ancestor walk but still resolves anchor dependents so immediate Lua
    /// geometry queries observe sibling frames that track `id`.
    /// Slow path: when `id` inherits dirtiness from an ancestor, resolves
    /// dirty ancestor subtrees first.
    pub fn resolve_rect_if_dirty(&mut self, id: u64) {
        if !self.widgets.is_rect_dirty(id) {
            return;
        }
        #[cfg(test)]
        self.note_layout_computation();
        let dirty_roots = self.widgets.collect_dirty_ancestor_roots(id);
        // Fast path: only `id` itself is dirty, so no ancestor layout can be stale.
        if dirty_roots.len() == 1 && dirty_roots[0] == id {
            self.invalidate_layout_with_dependents(id);
            self.widgets.clear_rect_dirty(id);
            return;
        }
        // Slow path: dirty ancestor(s) need subtree recomputation first.
        self.resolve_dirty_roots(dirty_roots);
        self.invalidate_layout(id);
        self.widgets.clear_rect_dirty(id);
    }

    /// Resolve dirty ancestor roots that cause `id` to appear dirty via the
    /// `is_rect_dirty` ancestor walk. Computes their layout rects and clears
    /// their dirty flags so descendants become clean.
    fn resolve_dirty_roots(&mut self, dirty_roots: Vec<u64>) {
        if dirty_roots.is_empty() {
            return;
        }
        let sw = self.screen_width;
        let sh = self.screen_height;
        let mut cache = crate::layout::LayoutCache::default();
        // Process topmost first (reverse of bottom-up collection order).
        // Recompute the full subtree so siblings of `id` also get updated
        // layout_rects before we clear the dirty flag.
        for &root_id in dirty_roots.iter().rev() {
            Self::recompute_layout_subtree(&mut self.widgets, root_id, sw, sh, &mut cache);
            Self::recompute_anchor_dependents(&mut self.widgets, root_id, sw, sh, &mut cache, 0);
            self.queue_hit_grid_layout_changes(root_id);
            self.widgets.clear_rect_dirty(root_id);
        }
    }

    fn queue_hit_grid_layout_changes(&mut self, root_id: u64) {
        if self.widgets.layout_dependents(root_id).next().is_none() {
            self.pending_hit_grid_changes.push((root_id, true));
            return;
        }
        let ids = collect_hit_grid_layout_roots(&self.widgets, root_id);
        self.pending_hit_grid_changes
            .extend(ids.into_iter().map(|id| (id, true)));
    }

    /// Set whether a shown frame participates in top-level show ordering.
    pub fn set_frame_toplevel(&mut self, id: u64, toplevel: bool) {
        let Some(frame) = self.widgets.get_mut(id) else {
            return;
        };
        let was_toplevel = frame.toplevel;
        frame.toplevel = toplevel;

        // Enabling the flag does not raise an already-shown frame. Native
        // created controls retain zero until Hide/Show or explicit Raise.
        let order_changed = if toplevel {
            false
        } else {
            self.active_toplevel_show_orders.remove(&id).is_some()
        };
        if was_toplevel != toplevel || order_changed {
            self.pending_hit_grid_changes.push((id, true));
            self.invalidate_strata_buckets();
        }
    }

    /// Set whether a frame renders its children's layers as its own.
    pub fn set_frame_flattens_render_layers(&mut self, id: u64, flattens: bool) {
        let Some(frame) = self.widgets.get_mut(id) else {
            return;
        };
        if frame.flattens_render_layers != flattens {
            frame.flattens_render_layers = flattens;
            self.widgets.mark_visual_dirty(id);
            self.invalidate_strata_buckets();
        }
    }

    /// Set a frame's visibility and eagerly propagate effective_alpha.
    /// Surgically updates strata_buckets: inserts on show, removes on hide.
    pub fn set_frame_visible(&mut self, id: u64, visible: bool) {
        let was_displayed = self.is_frame_displayed(id);
        self.widgets.set_visible(id, visible);
        self.apply_display_change(id, was_displayed);
    }

    /// Set whether active roleset filters hide a frame, keeping its shown state.
    pub fn set_frame_roleset_filtered(&mut self, id: u64, filtered: bool) {
        let was_displayed = self.is_frame_displayed(id);
        let Some(frame) = self.widgets.get_mut(id) else {
            return;
        };
        if frame.roleset_filtered == filtered {
            return;
        }
        frame.roleset_filtered = filtered;
        self.widgets.mark_visual_dirty(id);
        self.apply_display_change(id, was_displayed);
        if !was_displayed && self.is_frame_displayed(id) {
            self.widgets.wake_deferred_roots_in_subtree(id);
        }
    }

    fn is_frame_displayed(&self, id: u64) -> bool {
        self.widgets.get(id).is_some_and(|f| f.is_displayed())
    }

    fn apply_display_change(&mut self, id: u64, was_displayed: bool) {
        let visible = self.is_frame_displayed(id);
        if was_displayed == visible {
            return;
        }
        let toplevel_order_changed = self.update_toplevel_show_order(id, visible);
        self.update_on_update_cache(id, visible);
        // Propagate effective_alpha: look up parent's effective_alpha.
        let parent_eff = self
            .widgets
            .get(id)
            .and_then(|f| f.parent_id)
            .and_then(|pid| self.widgets.get(pid))
            .map(|p| p.effective_alpha)
            .unwrap_or(1.0);
        if !visible {
            crate::lua_api::frame::methods::button_anchor_hierarchy::stop_animation_groups_for_hidden_subtree(
                self, id,
            );
            self.update_buckets_after_hide(id);
        }
        self.widgets.propagate_effective_alpha(id, parent_eff);
        if visible {
            self.update_buckets_after_show(id, toplevel_order_changed);
        }
        self.pending_hit_grid_changes.push((id, visible));
        self.note_display_change_for_pointer(id);
    }

    /// A frame under a hidden parent changes nothing under the pointer.
    fn note_display_change_for_pointer(&mut self, id: u64) {
        let parent_id = self.widgets.get(id).and_then(|frame| frame.parent_id);
        if parent_id.is_none_or(|parent| self.widgets.is_ancestor_visible(parent)) {
            self.note_mouse_input_change(id);
        }
    }

    /// The frame or a shown descendant appeared or disappeared: if one takes the
    /// mouse, the resting pointer needs a new hit test.
    pub(crate) fn note_mouse_input_change(&mut self, id: u64) {
        if self.mouse_position.is_some() && !self.pointer_focus_stale {
            self.pointer_focus_stale = subtree_takes_mouse(&self.widgets, id);
        }
    }

    fn update_buckets_after_show(&mut self, id: u64, toplevel_order_changed: bool) {
        // A grouped subtree spans local strata. A same-strata splice
        // cannot rebuild its complete owner-anchored segment.
        if toplevel_order_changed
            || self.toplevel_ancestors(id).next().is_some()
            || (!self.try_repair_strata_buckets(id) && !self.try_append_tooltip_root_after_show(id))
        {
            self.invalidate_strata_buckets();
        }
    }

    fn update_buckets_after_hide(&mut self, id: u64) {
        if self.strata_buckets.is_none() {
            return;
        }
        self.remove_subtree_from_buckets(id);
        if self.visible_same_strata_ancestor(id).is_none() {
            return;
        }
        // A wrapper becoming regionless can change its ancestor's DFS
        // emission, even after the hidden IDs have been removed.
        if self.toplevel_ancestors(id).next().is_some() || !self.try_repair_strata_buckets(id) {
            self.invalidate_strata_buckets();
        }
    }

    fn update_toplevel_show_order(&mut self, id: u64, visible: bool) -> bool {
        let is_toplevel = self.widgets.get(id).is_some_and(|frame| frame.toplevel);
        if !is_toplevel {
            return false;
        }
        if visible {
            self.assign_next_toplevel_show_order(id);
            return true;
        }
        self.active_toplevel_show_orders.remove(&id).is_some()
    }

    fn assign_next_toplevel_show_order(&mut self, id: u64) {
        self.next_toplevel_show_order = self
            .next_toplevel_show_order
            .checked_add(1)
            .expect("top-level show order overflow");
        self.active_toplevel_show_orders
            .insert(id, self.next_toplevel_show_order);
    }

    fn try_repair_strata_buckets(&mut self, changed_id: u64) -> bool {
        if self.strata_buckets.is_none() {
            return false;
        }
        let Some(repair_root) = self.visible_same_strata_ancestor(changed_id) else {
            return false;
        };
        let Some(repair_plan) = build_strata_bucket_repair_plan(self, repair_root) else {
            return false;
        };
        let Some(buckets) = self.strata_tree_buckets.as_mut() else {
            return false;
        };
        let strata_idx = repair_plan.strata_idx;
        if !splice_strata_bucket_repair(&mut buckets[strata_idx], repair_plan) {
            return false;
        }
        self.refresh_ordered_strata_bucket(strata_idx);
        true
    }

    fn try_append_tooltip_root_after_show(&mut self, shown_id: u64) -> bool {
        let Some(frame) = self.widgets.get(shown_id) else {
            return false;
        };
        if self.frame_bucket_strata(frame) != crate::widget::FrameStrata::Tooltip {
            return false;
        }
        let Some(repair_plan) = build_strata_bucket_repair_plan(self, shown_id) else {
            return false;
        };
        if self.strata_buckets.is_none() {
            return false;
        }
        let strata_idx = repair_plan.strata_idx;
        let Some(bucket) = self
            .strata_tree_buckets
            .as_mut()
            .and_then(|b| b.get_mut(strata_idx))
        else {
            return false;
        };
        if !bucket.contains(&shown_id) {
            bucket.extend(repair_plan.replacement_segment);
            self.refresh_ordered_strata_bucket(strata_idx);
        }
        true
    }

    fn visible_same_strata_ancestor(&self, id: u64) -> Option<u64> {
        let frame = self.widgets.get(id)?;
        let target_strata = self.frame_bucket_strata(frame).as_index();
        let mut current_id = frame.parent_id;
        let mut repair_root = None;
        // Ancestors may have hoisted the changed frame's regions ahead of
        // its DFS segment. Re-emit from the same-strata root, not just the parent.
        while let Some(parent_id) = current_id {
            let parent = self.widgets.get(parent_id)?;
            if is_strata_root_boundary(parent)
                || self.frame_bucket_strata(parent).as_index() != target_strata
                || !self.frame_belongs_in_strata_bucket(parent_id, parent)
            {
                break;
            }
            repair_root = Some(parent_id);
            current_id = parent.parent_id;
        }
        repair_root
    }

    /// Remove a frame and all its descendants from strata_buckets.
    fn remove_subtree_from_buckets(&mut self, root_id: u64) {
        if self.strata_buckets.is_none() {
            return;
        }
        let subtree = self.subtree_ids(root_id);
        let Some(buckets) = self.strata_tree_buckets.as_mut() else {
            self.invalidate_strata_buckets();
            return;
        };
        let mut changed_strata = Vec::new();
        for (strata_idx, bucket) in buckets.iter_mut().enumerate() {
            let previous_len = bucket.len();
            bucket.retain(|id| !subtree.contains(id));
            if previous_len != bucket.len() {
                changed_strata.push(strata_idx);
            }
        }
        for strata_idx in changed_strata {
            self.refresh_ordered_strata_bucket(strata_idx);
        }
    }

    fn subtree_ids(&self, root_id: u64) -> FxHashSet<u64> {
        let mut subtree = FxHashSet::default();
        let mut queue = vec![root_id];
        while let Some(fid) = queue.pop() {
            subtree.insert(fid);
            if let Some(f) = self.widgets.get(fid) {
                queue.extend(f.children.iter().copied());
            }
        }
        subtree
    }

    /// Invalidate strata buckets so they rebuild on next access.
    /// Used after show/reparent operations that change DFS traversal order.
    #[track_caller]
    pub(crate) fn invalidate_strata_buckets(&mut self) {
        if should_trace_strata_invalidations(&self.start_time) {
            let caller = std::panic::Location::caller();
            eprintln!(
                "{} [strata-invalid] {}:{}",
                crate::logging::global_elapsed_prefix(),
                caller.file(),
                caller.line()
            );
        }
        self.strata_buckets = None;
        self.strata_tree_buckets = None;
    }

    pub(crate) fn frame_bucket_strata(
        &self,
        frame: &crate::widget::Frame,
    ) -> crate::widget::FrameStrata {
        use crate::widget::WidgetType;

        if matches!(
            frame.widget_type,
            WidgetType::Texture | WidgetType::FontString | WidgetType::Line
        ) {
            return frame
                .parent_id
                .and_then(|parent_id| self.widgets.get(parent_id))
                .map(|parent| parent.frame_strata)
                .unwrap_or(frame.frame_strata);
        }
        frame.frame_strata
    }

    fn toplevel_ancestors(&self, id: u64) -> impl Iterator<Item = &crate::widget::Frame> {
        std::iter::successors(self.widgets.get(id), |frame| {
            frame.parent_id.and_then(|parent| self.widgets.get(parent))
        })
        .take_while(|frame| !is_strata_root_boundary(frame))
        .filter(|frame| frame.toplevel)
    }

    /// Raised level belongs to the active top-level ancestor, not tooltip owner.
    pub(crate) fn raised_frame_level(&self, id: u64) -> u64 {
        self.toplevel_ancestors(id)
            .find_map(|frame| self.active_toplevel_show_orders.get(&frame.id).copied())
            .unwrap_or(0)
    }

    /// Raise within the existing raw level, or advance a shown top-level group.
    /// Neither operation changes the frame's raw strata or frame level.
    pub fn raise_frame(&mut self, id: u64) {
        let (parent_id, strata, level, raised_group) = match self.widgets.get(id) {
            Some(f) => (
                f.parent_id,
                f.frame_strata,
                f.frame_level,
                f.toplevel && f.visible,
            ),
            None => return,
        };
        if raised_group {
            self.assign_next_toplevel_show_order(id);
        }
        let sibling_max_order = self
            .sibling_raise_order_range(id, parent_id, strata, level)
            .1;
        if let Some(f) = self.widgets.get_mut_visual(id) {
            f.raise_order = sibling_max_order.saturating_add(1);
        }
        // raise_order is part of the hit-grid render-order key.
        self.pending_hit_grid_changes.push((id, true));
        // Re-sort the affected subtree in strata buckets.
        if self.strata_buckets.is_some() {
            self.invalidate_strata_buckets();
        }
    }

    /// Lower a frame below same-level siblings in the same strata.
    ///
    /// Mirrors `Raise()` by adjusting only the same-level tie-breaker.
    pub fn lower_frame(&mut self, id: u64) {
        let (parent_id, strata, level, current_order) = match self.widgets.get(id) {
            Some(f) => (f.parent_id, f.frame_strata, f.frame_level, f.raise_order),
            None => return,
        };
        let min_order = self
            .sibling_raise_order_range(id, parent_id, strata, level)
            .0;
        if current_order < min_order {
            return; // Already at bottom
        }
        if let Some(f) = self.widgets.get_mut_visual(id) {
            f.raise_order = min_order.saturating_sub(1);
        }
        // raise_order is part of the hit-grid render-order key.
        self.pending_hit_grid_changes.push((id, true));
        if self.strata_buckets.is_some() {
            self.invalidate_strata_buckets();
        }
    }

    /// Return (min, max) raise order among same-level siblings.
    fn sibling_raise_order_range(
        &self,
        id: u64,
        parent_id: Option<u64>,
        strata: crate::widget::FrameStrata,
        level: i32,
    ) -> (i32, i32) {
        let sibling_ids: Vec<u64> = if let Some(pid) = parent_id {
            self.widgets
                .get(pid)
                .map(|p| p.children.clone())
                .unwrap_or_default()
        } else {
            // Root frames: all frames with no parent
            self.widgets
                .iter_ids()
                .filter(|&fid| {
                    self.widgets
                        .get(fid)
                        .map(|f| f.parent_id.is_none())
                        .unwrap_or(false)
                })
                .collect()
        };
        let levels: Vec<i32> = sibling_ids
            .iter()
            .filter(|&&sid| sid != id)
            .filter_map(|&sid| self.widgets.get(sid))
            .filter(|f| f.frame_strata == strata)
            .filter(|f| f.frame_level == level)
            .map(|f| f.raise_order)
            .collect();
        let min = levels.iter().copied().min().unwrap_or(0);
        let max = levels.iter().copied().max().unwrap_or(0);
        (min, max)
    }

    fn update_on_update_cache(&mut self, id: u64, visible: bool) {
        let Some(mut cache) = self.visible_on_update_cache.take() else {
            return;
        };
        if visible {
            self.add_on_update_descendants(id, &mut cache);
        } else {
            self.remove_on_update_descendants(id, &mut cache);
        }
        self.visible_on_update_cache = Some(cache);
    }

    /// Add `id` and its descendants to cache if they have OnUpdate and are ancestor-visible.
    fn add_on_update_descendants(&self, id: u64, cache: &mut Vec<u64>) {
        let should_cache_id =
            self.on_update_frames.contains(&id) && self.widgets.is_ancestor_visible(id);
        let already_cached = cache.iter().any(|&cached_id| cached_id == id);
        cache.extend((should_cache_id && !already_cached).then_some(id));
        let children: Vec<u64> = self
            .widgets
            .get(id)
            .map(|f| f.children.clone())
            .unwrap_or_default();
        for child_id in children {
            if self.widgets.get(child_id).is_some_and(|f| f.visible) {
                self.add_on_update_descendants(child_id, cache);
            }
        }
    }
    /// Remove `id` and all its descendants from cache (hidden ancestor = all hidden).
    fn remove_on_update_descendants(&self, id: u64, cache: &mut Vec<u64>) {
        cache.retain(|&cached_id| cached_id != id);
        let children: Vec<u64> = self
            .widgets
            .get(id)
            .map(|f| f.children.clone())
            .unwrap_or_default();
        for child_id in children {
            self.remove_on_update_descendants(child_id, cache);
        }
    }

    /// Keep only OnUpdate handlers owned by the named addon. Invalidates cache.
    pub fn retain_on_update_for_addon(&mut self, addon_name: &str) {
        let idx = self.addons.iter().position(|a| a.folder_name == addon_name);
        let addon_idx = idx.map(|i| i as u16);
        let before = self.on_update_frames.len();
        self.on_update_frames
            .retain(|&id| self.widgets.get(id).and_then(|f| f.owner_addon) == addon_idx);
        self.visible_on_update_cache = None;
        let after = self.on_update_frames.len();
        eprintln!("[self-test] stripped OnUpdate: {before} → {after} (keeping {addon_name})");
    }
}

fn append_raised_toplevel_id(
    segments: &mut Vec<RaisedToplevelSegment>,
    segment_indices: &mut FxHashMap<u64, usize>,
    owner_id: u64,
    show_order: u64,
    id: u64,
) {
    let segment_index = *segment_indices.entry(owner_id).or_insert_with(|| {
        let index = segments.len();
        segments.push(RaisedToplevelSegment {
            owner_id,
            show_order,
            ids: Vec::new(),
        });
        index
    });
    segments[segment_index].ids.push(id);
}

fn anchor_toplevel_owner(ids: &mut Vec<u64>, owner_id: u64) {
    let Some(owner_position) = ids.iter().position(|&id| id == owner_id) else {
        return;
    };
    if owner_position > 0 {
        let owner = ids.remove(owner_position);
        ids.insert(0, owner);
    }
}

fn subtree_takes_mouse(widgets: &crate::widget::WidgetRegistry, id: u64) -> bool {
    widgets.get(id).is_some_and(|frame| {
        frame.accepts_mouse()
            || frame.children.iter().any(|&child| {
                widgets.get(child).is_some_and(|c| c.is_displayed())
                    && subtree_takes_mouse(widgets, child)
            })
    })
}

fn hidden_region_can_render(frame: &crate::widget::Frame) -> bool {
    frame.alpha > 0.0 && uses_parent_alpha_fallback(frame)
}

fn push_anchor_dependents(
    widgets: &crate::widget::WidgetRegistry,
    target_id: u64,
    depth: u8,
    cache: &mut crate::layout::LayoutCache,
    stack: &mut Vec<(u64, u8)>,
) {
    if depth > 16 {
        return;
    }
    // The reverse index is static during a layout pass: a target with no
    // dependents never pushes, so it needs no walk-depth claim.
    let sets = widgets.layout_dependent_sets(target_id);
    if matches!(sets, [None, None]) || !cache.claim_anchor_walk(target_id, depth) {
        return;
    }
    let next_depth = depth + 1;
    // Push in reverse iteration order so pops visit DFS order (the original
    // recursive order), in one pass with no intermediate reversal.
    let base = stack.len();
    for dependents in sets.into_iter().flatten() {
        stack.extend(dependents.iter().map(|&id| (id, next_depth)));
    }
    stack[base..].reverse();
}

fn collect_hit_grid_layout_roots(
    widgets: &crate::widget::WidgetRegistry,
    root_id: u64,
) -> Vec<u64> {
    // Breadth-first levels retain the original depth limit: depth 16 emits
    // its immediate dependents. Grid repair uses final state, not queue order.
    let mut visited = FxHashSet::default();
    visited.insert(root_id);
    let mut ids = vec![root_id];
    let mut start = 0;
    for _ in 0..=16 {
        let end = ids.len();
        for index in start..end {
            let dependents = widgets.layout_dependents(ids[index]);
            ids.extend(dependents.filter(|id| visited.insert(*id)));
        }
        if ids.len() == end {
            break;
        }
        start = end;
    }
    ids
}

#[cfg(test)]
mod tests {
    include!("state_render_tests.rs");
}
