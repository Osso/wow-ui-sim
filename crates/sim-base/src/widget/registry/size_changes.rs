//! Resolved frame sizes and the OnSizeChanged change set fed by layout resolution.

use super::{WidgetRegistry, pixel_scale::LayoutPixelScale};
use crate::layout::CachedFrameLayout;
use crate::widget::{Frame, WidgetType};

/// Size deltas below this are float noise from rect/scale division, not resizes.
const SIZE_EPSILON: f32 = 1e-3;

/// Whether `GetSize` reads the resolved layout rect instead of the explicit size.
pub fn has_queryable_rect(frame: &Frame, id: u64) -> bool {
    id == 1 || !frame.anchors.is_empty() || frame.name.as_deref() == Some("UIParent")
}

impl WidgetRegistry {
    /// The explicit frame-unit size used when no valid rect is available.
    pub fn stored_size(&self, id: u64) -> (f32, f32) {
        let Some(frame) = self.get(id) else {
            return (0.0, 0.0);
        };
        stored_frame_size(frame, &self.layout_pixel_scale)
    }

    pub(crate) fn queue_child_layout(&mut self, id: u64) {
        let children = match self.widgets.get(&id) {
            Some(frame) => frame.children.clone(),
            None => return,
        };
        for child_id in children {
            self.rect_dirty_ids.insert(child_id);
            self.heartbeat_deferred_ids.remove(&child_id);
        }
    }

    pub fn queue_geometry_change(&mut self, id: u64) {
        self.invalidate_rect_chain(id);
        self.mark_rect_dirty(id);
    }

    /// Select dirty roots and the nodes that feed a heartbeat consumer.
    /// A hidden dirty anchor is eligible through its dependent, not on its own
    /// (CLEANROOM-VERIFIED, Retail 0x14050e6a0 / Forever 0x140521210).
    pub(crate) fn select_heartbeat_rect_work(
        &mut self,
    ) -> (rustc_hash::FxHashSet<u64>, rustc_hash::FxHashSet<u64>) {
        let roots: rustc_hash::FxHashSet<u64> = self
            .rect_dirty_ids
            .iter()
            .copied()
            .filter(|id| !self.heartbeat_deferred_ids.contains(id))
            .collect();
        if roots.is_empty() {
            return Default::default();
        }
        let demanded = self.collect_heartbeat_demand(&roots);
        let (selected, deferred) = self.partition_heartbeat_roots(&roots, &demanded);
        if !deferred.is_empty() {
            self.heartbeat_deferred_ids.extend(deferred.iter().copied());
            self.invalidate_behind_deferred(&deferred);
            self.mark_deferred_dependents(&deferred);
        }
        (selected, demanded)
    }

    /// A region that got its first rectangle before its target was deferred
    /// waits with the target.
    fn invalidate_behind_deferred(&mut self, deferred: &rustc_hash::FxHashSet<u64>) {
        for &id in deferred {
            if self
                .get(id)
                .is_some_and(|frame| frame.rect_needs_resolution)
            {
                self.invalidate_dependent_rects(id);
            }
        }
    }

    /// An invalid region cannot become valid before its target. No visible region
    /// needs a deferred target, so this one waits until something shows it.
    pub(crate) fn waits_for_deferred_target(&self, id: u64) -> bool {
        if self.heartbeat_deferred_ids.is_empty() {
            return false;
        }
        let waits = |frame: &Frame| frame.rect_needs_resolution && frame.layout_rect.is_some();
        if !self.get(id).is_some_and(waits) {
            return false;
        }
        let targets = self.anchor_geometry_target_ids(id);
        targets.into_iter().any(|target| {
            self.heartbeat_deferred_ids.contains(&target)
                && self
                    .get(target)
                    .is_some_and(|frame| frame.rect_needs_resolution)
        })
    }

    fn mark_deferred_dependents(&mut self, hidden: &rustc_hash::FxHashSet<u64>) {
        self.visit_deferred_dependents(hidden.iter().copied(), |_| true);
    }

    pub(crate) fn mark_invalid_deferred_dependents(&mut self, root: u64) {
        self.visit_deferred_dependents(std::iter::once(root), |frame| frame.rect_needs_resolution);
    }

    fn visit_deferred_dependents(
        &mut self,
        seeds: impl IntoIterator<Item = u64>,
        should_mark: impl Fn(&Frame) -> bool,
    ) {
        let mut visited = rustc_hash::FxHashSet::default();
        let mut stack: Vec<u64> = seeds.into_iter().collect();
        while let Some(id) = stack.pop() {
            if !visited.insert(id) {
                continue;
            }
            self.push_containment_children(id, &mut stack);
            let Some(dependents) = self.get_anchor_dependents(id) else {
                continue;
            };
            let deps: Vec<u64> = dependents.iter().copied().collect();
            for dep in deps {
                let mark = self
                    .widgets
                    .get(&dep)
                    .is_some_and(|frame| should_mark(frame));
                if mark {
                    self.mark_deferred_dependent(dep);
                }
                stack.push(dep);
            }
        }
    }

    fn push_containment_children(&self, id: u64, stack: &mut Vec<u64>) {
        if let Some(frame) = self.widgets.get(&id) {
            stack.extend(frame.children.iter().copied());
        }
    }

    pub(crate) fn mark_deferred_dependent(&mut self, id: u64) {
        if self.widgets.contains_key(&id) {
            self.mark_rect_dirty(id);
            self.heartbeat_deferred_ids.insert(id);
        }
    }

    /// Wake deferred roots whose live dependency closure can reach `seeds`.
    pub(crate) fn wake_deferred_roots_reaching(&mut self, seeds: impl IntoIterator<Item = u64>) {
        if self.heartbeat_deferred_ids.is_empty() {
            return;
        }
        let mut visited = rustc_hash::FxHashSet::default();
        let mut stack: Vec<u64> = seeds.into_iter().collect();
        while let Some(id) = stack.pop() {
            if !visited.insert(id) {
                continue;
            }
            if self.heartbeat_deferred_ids.remove(&id) {
                #[cfg(any(test, debug_assertions, feature = "test-support"))]
                self.heartbeat_deferred_wakes
                    .set(self.heartbeat_deferred_wakes.get() + 1);
            }
            self.push_reverse_dependencies(id, &mut stack);
        }
    }

    pub fn wake_deferred_roots_in_subtree(&mut self, root: u64) {
        if self.heartbeat_deferred_ids.is_empty() {
            return;
        }
        let mut seeds = Vec::new();
        let mut stack = vec![root];
        while let Some(id) = stack.pop() {
            seeds.push(id);
            if let Some(frame) = self.widgets.get(&id) {
                stack.extend(frame.children.iter().copied());
            }
        }
        self.wake_deferred_roots_reaching(seeds);
    }

    fn push_reverse_dependencies(&self, id: u64, stack: &mut Vec<u64>) {
        let Some(frame) = self.widgets.get(&id) else {
            return;
        };
        if let Some(parent_id) = frame.parent_id {
            stack.push(parent_id);
        }
        for anchor in &frame.anchors {
            if let Some(target) = anchor.relative_to_id {
                stack.push(target as u64);
            }
        }
        if frame.widget_type == WidgetType::Line {
            for anchor in [frame.line_start.as_ref(), frame.line_end.as_ref()] {
                if let Some(target) = anchor.and_then(|anchor| anchor.target_id) {
                    stack.push(target);
                }
            }
        }
    }

    fn collect_heartbeat_demand(
        &self,
        roots: &rustc_hash::FxHashSet<u64>,
    ) -> rustc_hash::FxHashSet<u64> {
        let mut visibility = rustc_hash::FxHashMap::default();
        let (predecessors, terminals) =
            self.collect_heartbeat_consumer_graph(roots, &mut visibility);
        self.consumers_reaching_terminal(&predecessors, terminals)
    }

    fn partition_heartbeat_roots(
        &self,
        roots: &rustc_hash::FxHashSet<u64>,
        needed: &rustc_hash::FxHashSet<u64>,
    ) -> (rustc_hash::FxHashSet<u64>, rustc_hash::FxHashSet<u64>) {
        roots
            .iter()
            .copied()
            .partition(|root| needed.contains(root))
    }

    fn collect_heartbeat_consumer_graph(
        &self,
        roots: &rustc_hash::FxHashSet<u64>,
        visibility: &mut rustc_hash::FxHashMap<u64, bool>,
    ) -> (rustc_hash::FxHashMap<u64, Vec<u64>>, Vec<u64>) {
        let mut visited = rustc_hash::FxHashSet::default();
        let mut stack: Vec<u64> = roots.iter().copied().collect();
        let mut predecessors = rustc_hash::FxHashMap::default();
        let mut terminals = Vec::new();
        while let Some(id) = stack.pop() {
            self.visit_heartbeat_node(
                id,
                visibility,
                &mut visited,
                &mut predecessors,
                &mut terminals,
                &mut stack,
            );
        }
        (predecessors, terminals)
    }

    fn visit_heartbeat_node(
        &self,
        id: u64,
        visibility: &mut rustc_hash::FxHashMap<u64, bool>,
        visited: &mut rustc_hash::FxHashSet<u64>,
        predecessors: &mut rustc_hash::FxHashMap<u64, Vec<u64>>,
        terminals: &mut Vec<u64>,
        stack: &mut Vec<u64>,
    ) {
        if !visited.insert(id) {
            return;
        }
        #[cfg(any(test, debug_assertions, feature = "test-support"))]
        self.heartbeat_relation_visits
            .set(self.heartbeat_relation_visits.get() + 1);
        if self.cached_ancestor_visible(id, visibility) {
            terminals.push(id);
        }
        self.push_heartbeat_consumers(id, stack, predecessors, visited);
    }

    fn push_heartbeat_consumers(
        &self,
        id: u64,
        stack: &mut Vec<u64>,
        predecessors: &mut rustc_hash::FxHashMap<u64, Vec<u64>>,
        visited: &rustc_hash::FxHashSet<u64>,
    ) {
        let mut push = |consumer: u64| {
            predecessors.entry(consumer).or_default().push(id);
            if !visited.contains(&consumer) {
                stack.push(consumer);
            }
        };
        if let Some(frame) = self.get(id) {
            for &child_id in &frame.children {
                push(child_id);
            }
        }
        if let Some(dependents) = self.get_anchor_dependents(id) {
            for &dependent in dependents {
                push(dependent);
            }
        }
        if let Some(lines) = self.line_endpoint_dependents.get(&id) {
            for &line_id in lines {
                push(line_id);
            }
        }
    }

    fn cached_ancestor_visible(
        &self,
        id: u64,
        cache: &mut rustc_hash::FxHashMap<u64, bool>,
    ) -> bool {
        let mut path = Vec::new();
        let mut current = id;
        let visible = loop {
            if let Some(&visible) = cache.get(&current) {
                break visible;
            }
            let Some(frame) = self.get(current) else {
                break false;
            };
            path.push(current);
            #[cfg(any(test, debug_assertions, feature = "test-support"))]
            self.heartbeat_ancestry_visits
                .set(self.heartbeat_ancestry_visits.get() + 1);
            if !frame.is_displayed() {
                break false;
            }
            match frame.parent_id {
                Some(parent_id) => current = parent_id,
                None => break true,
            }
        };
        cache.extend(path.into_iter().map(|node| (node, visible)));
        visible
    }

    fn consumers_reaching_terminal(
        &self,
        predecessors: &rustc_hash::FxHashMap<u64, Vec<u64>>,
        terminals: Vec<u64>,
    ) -> rustc_hash::FxHashSet<u64> {
        let mut needed = rustc_hash::FxHashSet::default();
        let mut stack = terminals;
        while let Some(id) = stack.pop() {
            if !needed.insert(id) {
                continue;
            }
            if let Some(producers) = predecessors.get(&id) {
                stack.extend(producers.iter().copied());
            }
        }
        needed
    }

    /// A changed region makes itself invalid and every rectangle whose anchors lead
    /// to it; the parent plays no part. VERIFIED Retail, Mists, Forever (answer 372);
    /// INFERRED PTR, Era, Anniversary, Wrath. Queueing is separate: only the
    /// changed region is a layout root.
    pub(crate) fn invalidate_rect_chain(&mut self, root: u64) {
        if self.mark_rect_invalid(root) {
            self.invalidate_dependent_rects(root);
        }
    }

    /// The part of `invalidate_rect_chain` behind `root`.
    pub(crate) fn invalidate_dependent_rects(&mut self, root: u64) {
        let mut pending = Vec::new();
        self.push_rect_dependents(root, &mut pending);
        while let Some(id) = pending.pop() {
            if self.mark_rect_invalid(id) {
                self.push_rect_dependents(id, &mut pending);
            }
        }
    }

    /// False when the rectangle waits for a resolve already: the regions behind it
    /// were made invalid with it.
    fn mark_rect_invalid(&mut self, id: u64) -> bool {
        let Some(frame) = self.widgets.get_mut(&id) else {
            return false;
        };
        if frame.rect_needs_resolution {
            return false;
        }
        frame.rect_needs_resolution = true;
        frame.rect_valid = false;
        true
    }

    /// A layout outside of a pass stores the rectangle of `id`, but the region stays
    /// invalid with its target. The resolve of the target queues it again.
    pub(crate) fn hold_behind_invalid_target(&mut self, id: u64) {
        let targets = self.anchor_geometry_target_ids(id);
        let is_invalid = |target: u64| {
            self.get(target)
                .is_some_and(|frame| frame.rect_needs_resolution)
        };
        if targets.into_iter().any(is_invalid) {
            self.mark_rect_invalid(id);
        }
    }

    /// Children can read the rectangle of `id` without an anchor in the reverse
    /// index: a scroll child, a slider thumb, an anchor without a target.
    fn push_rect_dependents(&self, id: u64, pending: &mut Vec<u64>) {
        let children = self.widgets.get(&id).into_iter().flat_map(|f| &f.children);
        pending.extend(
            children
                .copied()
                .filter(|child| self.loses_rect_with_parent(*child, id)),
        );
        pending.extend(self.layout_dependents(id));
    }

    /// False for a child that is invalid already: the walk would stop at it.
    fn loses_rect_with_parent(&self, child: u64, parent: u64) -> bool {
        let Some(frame) = self.widgets.get(&child) else {
            return false;
        };
        if frame.rect_needs_resolution {
            return false;
        }
        if frame.anchors.is_empty() {
            return self.anchor_geometry_target_ids(child).contains(&parent);
        }
        let mut targets = frame.anchors.iter().map(|anchor| anchor.relative_to_id);
        targets.any(|target| target.is_none_or(|target| target as u64 == parent))
    }

    /// Whether storing `layout` changes where the region is drawn and hit: another
    /// rectangle, or the same one that gains or loses its validity. False for the
    /// first layout of a region.
    fn layout_changes_place(&self, id: u64, layout: CachedFrameLayout) -> bool {
        self.get(id).is_some_and(|frame| match frame.layout_rect {
            Some(rect) => rect != layout.rect || frame.laid_out_valid != layout.rect_valid,
            None => frame.laid_out_valid,
        })
    }

    /// Write resolved geometry and schedule size notifications. The layout pass and
    /// the geometry queries both store here, so a region that changes its place is
    /// always marked to be drawn and hit-tested again.
    pub(crate) fn store_resolved_layout(
        &mut self,
        id: u64,
        layout: CachedFrameLayout,
    ) -> Option<&[u64]> {
        if !self.pending_layout_ids.is_empty() {
            self.pending_layout_ids.remove(&id);
        }
        if self.layout_changes_place(id, layout) {
            self.mark_moved(id);
            if self
                .get(id)
                .is_some_and(|frame| frame.horiz_tile || frame.vert_tile)
            {
                self.mark_tiles(id);
            }
        }
        let frame = self.widgets.get_mut(&id)?;
        frame.layout_rect = Some(layout.rect);
        frame.rect_valid = layout.rect_valid;
        frame.laid_out_valid = layout.rect_valid;
        frame.rect_needs_resolution = false;
        frame.anchor_invalidated = layout.anchor_invalidated;
        if layout.rect_valid {
            frame.clear_string_height();
        }
        if update_reported_size(frame, &self.layout_pixel_scale) {
            self.size_changed_ids.insert(id);
            if frame.widget_type == WidgetType::StatusBar {
                self.marked_statusbars.insert(id);
            }
        }
        Some(&frame.children)
    }

    /// Take queued size changes in id order, with the size each reports.
    pub fn drain_size_changes(&mut self) -> Vec<(u64, (f32, f32))> {
        if self.size_changed_ids.is_empty() {
            return Vec::new();
        }
        let mut ids: Vec<u64> = self.size_changed_ids.drain().collect();
        ids.sort_unstable();
        ids.into_iter()
            .filter_map(|id| self.get(id).map(|frame| (id, frame.reported_size)))
            .collect()
    }
}

fn stored_frame_size(frame: &Frame, scale: &LayoutPixelScale) -> (f32, f32) {
    let width = scale.round_value(frame, frame.width, true);
    let height = scale.round_value(frame, frame.height, true);
    (frame.minimum_extent(width), frame.minimum_extent(height))
}

/// The frame-unit size `GetSize` reports from the frame's current layout state.
pub(super) fn resolved_frame_size(frame: &Frame, scale: &LayoutPixelScale) -> (f32, f32) {
    // FontString:GetWidth reports its text extent even when anchors determine the rect.
    if frame.widget_type == WidgetType::FontString && frame.width > 0.0 {
        return stored_frame_size(frame, scale);
    }
    if has_queryable_rect(frame, frame.id)
        && let Some(rect) = frame.layout_rect
    {
        let eff_scale = frame.effective_scale.max(1e-6);
        return (rect.width / eff_scale, rect.height / eff_scale);
    }
    stored_frame_size(frame, scale)
}

fn update_reported_size(frame: &mut Frame, scale: &LayoutPixelScale) -> bool {
    if !supports_scripts(frame.widget_type) {
        return false;
    }
    let size = resolved_frame_size(frame, scale);
    let (old_width, old_height) = frame.reported_size;
    if (size.0 - old_width).abs() <= SIZE_EPSILON && (size.1 - old_height).abs() <= SIZE_EPSILON {
        return false;
    }
    frame.reported_size = size;
    true
}

/// Regions (textures, font strings, lines) carry no script handlers.
fn supports_scripts(widget_type: WidgetType) -> bool {
    !matches!(
        widget_type,
        WidgetType::FontString | WidgetType::Texture | WidgetType::Line
    )
}
