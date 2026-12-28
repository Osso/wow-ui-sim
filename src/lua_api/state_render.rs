//! Strata rendering, layout, and visibility methods for SimState.

use rustc_hash::FxHashSet;

use super::state::SimState;
use crate::widget::{
    FrameIdCache, FrameStrata, WidgetRegistry, is_strata_root_boundary, next_region_order,
};
#[path = "state_render_order.rs"]
mod state_render_order;
#[path = "state_render_trace.rs"]
mod state_render_trace;
use state_render_order::{Order, build_buckets, merge_into_buckets};
use state_render_trace::should_trace_strata_invalidations;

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
            self.strata_buckets = Some(self.sorted_buckets(Order::Draw));
        }
        self.strata_buckets.as_ref()
    }

    /// The registry and its mouse list: the listed ids per strata in the order in
    /// which they take input, bottom first.
    pub fn mouse_order(&mut self) -> (&WidgetRegistry, &[Vec<u64>]) {
        if self.widgets.has_pending_layout_work() {
            self.ensure_layout_rects();
        }
        if self.mouse_buckets.is_none() {
            self.mouse_buckets = Some(self.sorted_buckets(Order::Mouse));
        }
        let buckets = self
            .mouse_buckets
            .as_deref()
            .expect("mouse list built above");
        (&self.widgets, buckets)
    }

    fn sorted_buckets(&self, order: Order) -> Vec<Vec<u64>> {
        let all = self.widgets.iter_frames_in_insertion_order();
        let listed = self.listed_ids(all.map(|(id, _)| id));
        build_buckets(&self.widgets, listed, order)
    }

    /// Shown frames and regions of `ids`. Alpha is filtered later while emitting
    /// render lists, so a fade across alpha zero does not change the buckets.
    fn listed_ids(&self, ids: impl Iterator<Item = u64>) -> Vec<u64> {
        let mut parents = FrameIdCache::new(&self.widgets);
        let mut path = Vec::new();
        ids.filter(|&id| {
            self.widgets.get(id).is_some_and(|frame| {
                !is_strata_root_boundary(frame)
                    && self.cached_strata_visibility(frame, &mut parents, &mut path)
            })
        })
        .collect()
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

    /// Eagerly recompute layout rect for a frame and all its descendants.
    /// Called when layout-affecting properties change (anchors, size, scale, parent).
    /// Stores the computed rect on each Frame so the renderer can use it directly.
    pub fn invalidate_layout(&mut self, id: u64) {
        #[cfg(test)]
        self.note_layout_computation();
        let sw = self.screen_width;
        let sh = self.screen_height;
        let mut cache = crate::layout::LayoutCache::outside_pass();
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
        let mut cache = crate::layout::LayoutCache::outside_pass();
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
        if widgets.waits_for_deferred_target(id) {
            let children = widgets.get(id).into_iter().flat_map(|f| &f.children);
            stack.extend(children.rev().copied());
            return;
        }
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
        if cache.outside_pass {
            widgets.hold_behind_invalid_target(id);
        }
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
            roots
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
        dirty: &FxHashSet<u64>,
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

    fn resolve_dirty_layout(
        &mut self,
        dirty: &FxHashSet<u64>,
        cache: &mut crate::layout::LayoutCache,
    ) {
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

    /// A geometry getter commits just its target. Leave dependent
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
            self.widgets.invalidate_dependent_rects(id);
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

    fn queue_hit_grid_layout_changes(&mut self, root_id: u64) {
        if self.widgets.layout_dependents(root_id).next().is_none() {
            self.pending_hit_grid_changes.push((root_id, true));
            return;
        }
        let ids = collect_hit_grid_layout_roots(&self.widgets, root_id);
        self.pending_hit_grid_changes
            .extend(ids.into_iter().map(|id| (id, true)));
    }

    /// Set whether a frame is toplevel. This does not raise a shown frame, and a
    /// frame that stops being toplevel keeps its raised value (VERIFIED: Retail, Mists, PTR, Forever).
    pub fn set_frame_toplevel(&mut self, id: u64, toplevel: bool) {
        let Some(frame) = self.widgets.get_mut(id) else {
            return;
        };
        if frame.toplevel == toplevel {
            return;
        }
        frame.toplevel = toplevel;
        self.pending_hit_grid_changes.push((id, true));
        self.rebuild_all_strata();
    }

    /// Set an explicit strata: the frame and its descendants without a fixed one.
    pub(crate) fn set_frame_strata(&mut self, id: u64, strata: FrameStrata) {
        let drawn_before = self.widgets.drawn_strata_mask(id);
        if !write_subtree_strata(&mut self.widgets, id, strata) {
            return;
        }
        self.widgets.mark_strata_dirty(drawn_before);
        self.invalidate_strata_buckets();
        // Strata is part of the hit-grid order key: insert the subtree again.
        self.queue_hit_grid_eligibility_change(id);
    }

    /// Set whether a frame renders its children's layers as its own.
    pub fn set_frame_flattens_render_layers(&mut self, id: u64, flattens: bool) {
        let Some(frame) = self.widgets.get_mut(id) else {
            return;
        };
        if frame.flattens_render_layers != flattens {
            frame.flattens_render_layers = flattens;
            self.rebuild_all_strata();
        }
    }

    /// Set whether a frame draws its subtree as one frame buffer.
    pub fn set_frame_is_frame_buffer(&mut self, id: u64, enabled: bool) {
        let Some(frame) = self.widgets.get_mut(id) else {
            return;
        };
        if frame.is_frame_buffer != enabled {
            frame.is_frame_buffer = enabled;
            self.rebuild_all_strata();
        }
    }

    /// Members of another strata change their bucket with their group.
    fn rebuild_all_strata(&mut self) {
        self.widgets.mark_all_visual_dirty();
        self.invalidate_strata_buckets();
    }

    /// Set a frame's visibility and eagerly propagate effective_alpha.
    /// Surgically updates strata_buckets: inserts on show, removes on hide.
    pub fn set_frame_visible(&mut self, id: u64, visible: bool) {
        self.change_frame_visible(id, visible, true);
    }

    /// `set_frame_visible` before the OnShow walk, which raises after the
    /// children (answer 208, section 5): a show raises once.
    pub(crate) fn set_frame_visible_before_walk(&mut self, id: u64, visible: bool) {
        self.change_frame_visible(id, visible, false);
    }

    fn change_frame_visible(&mut self, id: u64, visible: bool, raise: bool) {
        let was_displayed = self.is_frame_displayed(id);
        self.widgets.set_visible(id, visible);
        self.apply_display_change(id, was_displayed, raise);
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
        if !was_displayed && self.is_frame_displayed(id) {
            self.widgets.note_shown(id);
        }
        self.widgets.mark_visual_dirty(id);
        self.apply_display_change(id, was_displayed, true);
        if !was_displayed && self.is_frame_displayed(id) {
            self.widgets.wake_deferred_roots_in_subtree(id);
        }
    }

    fn is_frame_displayed(&self, id: u64) -> bool {
        self.widgets.get(id).is_some_and(|f| f.is_displayed())
    }

    fn apply_display_change(&mut self, id: u64, was_displayed: bool, raise: bool) {
        let visible = self.is_frame_displayed(id);
        if was_displayed == visible {
            return;
        }
        // Show paths without a walk (tooltip, dropdown list) raise here.
        if raise && visible && self.widgets.is_ancestor_visible(id) {
            self.raise_shown_toplevel(id);
        }
        self.update_on_update_cache(id, visible);
        if visible {
            self.enter_mouse_list(id);
        } else {
            crate::lua_api::frame::methods::button_anchor_hierarchy::stop_animation_groups_for_hidden_subtree(
                self, id,
            );
        }
        self.propagate_alpha_from_parent(id);
        self.refresh_subtree_in_buckets(id);
        self.pending_hit_grid_changes.push((id, visible));
        self.note_display_change_for_pointer(id);
    }

    fn propagate_alpha_from_parent(&mut self, id: u64) {
        let parent_eff = self
            .widgets
            .get(id)
            .and_then(|f| f.parent_id)
            .and_then(|pid| self.widgets.get(pid))
            .map(|p| p.effective_alpha)
            .unwrap_or(1.0);
        self.widgets.propagate_effective_alpha(id, parent_eff);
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

    /// A shown subtree goes to the end of the mouse list and keeps its order.
    fn enter_mouse_list(&mut self, root_id: u64) {
        let subtree = self.subtree_ids(root_id);
        let mut entries: Vec<_> = subtree
            .into_iter()
            .filter_map(|id| Some((self.widgets.get(id)?.mouse_entry, id)))
            .collect();
        entries.sort_unstable();
        for (_, id) in entries {
            if let Some(frame) = self.widgets.get_mut(id) {
                frame.mouse_entry = next_region_order();
            }
        }
    }

    /// Put the subtree at its places again. Show, hide, a new mouse entry and a
    /// raise change listed ids and keys under `root_id` only.
    pub(super) fn refresh_subtree_in_buckets(&mut self, root_id: u64) {
        if self.strata_buckets.is_none() && self.mouse_buckets.is_none() {
            return;
        }
        let subtree = self.subtree_ids(root_id);
        let listed = self.listed_ids(subtree.iter().copied());
        let orders = [
            (Order::Draw, &mut self.strata_buckets),
            (Order::Mouse, &mut self.mouse_buckets),
        ];
        for (order, buckets) in orders {
            let Some(buckets) = buckets else { continue };
            for bucket in buckets.iter_mut() {
                bucket.retain(|id| !subtree.contains(id));
            }
            merge_into_buckets(&self.widgets, buckets, listed.clone(), order);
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

    /// Change the masks of a texture. Their number is part of its draw key.
    /// Returns what `change` returns, `None` without the texture.
    pub(crate) fn change_mask_textures<T>(
        &mut self,
        texture_id: u64,
        change: impl FnOnce(&mut Vec<u64>) -> T,
    ) -> Option<T> {
        let masks = &mut self.widgets.get_mut_visual(texture_id)?.mask_textures;
        let old_count = masks.len();
        let result = change(masks);
        if masks.len() != old_count {
            self.invalidate_strata_buckets();
        }
        Some(result)
    }

    /// Invalidate draw and mouse buckets so they rebuild on next access.
    /// Used after changes of a draw key: level, strata, parent, layer, mask count, group.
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
        self.mouse_buckets = None;
    }

    pub(super) fn toplevel_ancestors(
        &self,
        id: u64,
    ) -> impl Iterator<Item = &crate::widget::Frame> {
        std::iter::successors(self.widgets.get(id), |frame| {
            frame.parent_id.and_then(|parent| self.widgets.get(parent))
        })
        .take_while(|frame| !is_strata_root_boundary(frame))
        .filter(|frame| frame.toplevel)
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

/// `SetFrameStrata` writes. The frame keeps the strata; descendants without a
/// fixed one follow. Returns whether a strata changed.
fn write_subtree_strata(widgets: &mut WidgetRegistry, id: u64, strata: FrameStrata) -> bool {
    let mut changed = false;
    let mut queue = Vec::new();
    if let Some(frame) = widgets.get_mut_visual(id) {
        changed = frame.frame_strata != strata;
        frame.frame_strata = strata;
        frame.has_fixed_frame_strata = true;
        queue.clone_from(&frame.children);
    }
    while let Some(child_id) = queue.pop() {
        let Some(child) = widgets.get_mut_visual(child_id) else {
            continue;
        };
        if child.has_fixed_frame_strata {
            continue;
        }
        changed |= child.frame_strata != strata;
        child.frame_strata = strata;
        queue.extend_from_slice(&child.children);
    }
    changed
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

/// A hidden button state texture stays listed; the button chooses what to draw.
fn hidden_region_can_render(frame: &crate::widget::Frame) -> bool {
    frame.alpha > 0.0
        && matches!(
            frame.parent_key.as_deref(),
            Some("NormalTexture" | "PushedTexture" | "HighlightTexture" | "DisabledTexture")
        )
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
