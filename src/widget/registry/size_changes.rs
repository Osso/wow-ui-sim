//! Resolved frame sizes and the OnSizeChanged change set fed by layout resolution.

use super::{WidgetRegistry, pixel_scale::LayoutPixelScale};
use crate::layout::CachedFrameLayout;
use crate::widget::{Frame, WidgetType};

/// Size deltas below this are float noise from rect/scale division, not resizes.
const SIZE_EPSILON: f32 = 1e-3;

/// Whether `GetSize` reads the resolved layout rect instead of the explicit size.
pub(crate) fn has_queryable_rect(frame: &Frame, id: u64) -> bool {
    id == 1 || !frame.anchors.is_empty() || frame.name.as_deref() == Some("UIParent")
}

impl WidgetRegistry {
    /// The explicit frame-unit size used when no valid rect is available.
    pub(crate) fn stored_size(&self, id: u64) -> (f32, f32) {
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

    pub(crate) fn queue_geometry_change(&mut self, id: u64) {
        self.invalidate_rect_chain(id);
        self.mark_rect_dirty(id);
    }

    /// Take heartbeat-dirty roots whose geometry a visible frame or rendered
    /// consumer needs. Other roots stay dirty until shown, consumed by a visible
    /// dependent, or synchronously resolved.
    pub(crate) fn take_heartbeat_rect_dirty(&mut self) -> rustc_hash::FxHashSet<u64> {
        if self.rect_dirty_ids.is_empty() {
            return Default::default();
        }
        let roots: rustc_hash::FxHashSet<u64> = self
            .rect_dirty_ids
            .iter()
            .copied()
            .filter(|id| !self.heartbeat_deferred_ids.contains(id))
            .collect();
        if roots.is_empty() {
            return Default::default();
        }
        let (visible, hidden) = self.select_heartbeat_dirty_roots(&roots);
        if !hidden.is_empty() {
            self.heartbeat_deferred_ids.extend(hidden.iter().copied());
            self.mark_deferred_dependents(&hidden);
        }
        visible
    }

    fn mark_deferred_dependents(&mut self, hidden: &rustc_hash::FxHashSet<u64>) {
        let mut visited = rustc_hash::FxHashSet::default();
        let mut stack: Vec<u64> = hidden.iter().copied().collect();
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
                self.mark_deferred_dependent(dep);
                stack.push(dep);
            }
        }
    }

    fn push_containment_children(&self, id: u64, stack: &mut Vec<u64>) {
        if let Some(frame) = self.widgets.get(&id) {
            stack.extend(frame.children.iter().copied());
        }
    }

    fn mark_deferred_dependent(&mut self, id: u64) {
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
                #[cfg(test)]
                self.heartbeat_deferred_wakes
                    .set(self.heartbeat_deferred_wakes.get() + 1);
            }
            self.push_reverse_dependencies(id, &mut stack);
        }
    }

    pub(crate) fn wake_deferred_roots_in_subtree(&mut self, root: u64) {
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

    /// Wake a deferred hidden highlight slot only when the live mapping is active.
    pub(crate) fn wake_highlight_slot(&mut self, parent_id: u64, key: &str, child_id: u64) {
        if key != "HighlightTexture" {
            return;
        }
        let live = self.child_slot_maps_to(parent_id, key, child_id)
            && self.get(child_id).is_some_and(|frame| {
                frame.parent_id == Some(parent_id) && frame.parent_key.as_deref() == Some(key)
            })
            && self.is_ancestor_visible(parent_id);
        if !live || self.heartbeat_deferred_ids.is_empty() {
            return;
        }
        self.wake_deferred_roots_reaching(std::iter::once(child_id));
    }

    fn select_heartbeat_dirty_roots(
        &self,
        roots: &rustc_hash::FxHashSet<u64>,
    ) -> (rustc_hash::FxHashSet<u64>, rustc_hash::FxHashSet<u64>) {
        if roots.is_empty() {
            return Default::default();
        }
        let mut visibility = rustc_hash::FxHashMap::default();
        let (predecessors, terminals) =
            self.collect_heartbeat_consumer_graph(roots, &mut visibility);
        let needed = self.consumers_reaching_terminal(&predecessors, terminals);
        self.partition_heartbeat_roots(roots, &needed)
    }

    fn partition_heartbeat_roots(
        &self,
        roots: &rustc_hash::FxHashSet<u64>,
        needed: &rustc_hash::FxHashSet<u64>,
    ) -> (rustc_hash::FxHashSet<u64>, rustc_hash::FxHashSet<u64>) {
        let mut visible = rustc_hash::FxHashSet::default();
        let mut hidden = rustc_hash::FxHashSet::default();
        for &root in roots {
            if needed.contains(&root) {
                visible.insert(root);
            } else {
                hidden.insert(root);
            }
        }
        (visible, hidden)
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
        #[cfg(test)]
        self.heartbeat_relation_visits
            .set(self.heartbeat_relation_visits.get() + 1);
        if self.heartbeat_consumer_needs(id, visibility) {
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

    fn heartbeat_consumer_needs(
        &self,
        id: u64,
        visibility: &mut rustc_hash::FxHashMap<u64, bool>,
    ) -> bool {
        if self.cached_ancestor_visible(id, visibility) {
            return true;
        }
        let Some(frame) = self.get(id) else {
            return false;
        };
        if frame.parent_key.as_deref() != Some("HighlightTexture") {
            return false;
        }
        let Some(parent_id) = frame.parent_id else {
            return false;
        };
        self.child_slot_maps_to(parent_id, "HighlightTexture", id)
            && self.cached_ancestor_visible(parent_id, visibility)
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
            #[cfg(test)]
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

    /// INFERRED simulator policy from the shared Retail-12 API and Wowless
    /// fixture: size/scale invalidation synchronously covers the frame and its
    /// children on Retail, PTR and Forever. Only Retail also walks reverse
    /// anchor dependents; PTR and Forever retain the base children-only walk.
    /// Queueing remains separate: only the initiating frame is a layout root.
    pub(crate) fn invalidate_rect_chain(&mut self, id: u64) {
        let profile = crate::client_profile::ACTIVE;
        if !profile.shares_retail_12_api() {
            return;
        }
        let walk_dependents = profile == crate::client_profile::ClientProfile::Retail;
        let mut pending = vec![id];
        while let Some(id) = pending.pop() {
            let Some(frame) = self.widgets.get_mut(&id) else {
                continue;
            };
            if frame.rect_needs_resolution {
                continue;
            }
            frame.rect_needs_resolution = true;
            frame.rect_valid = false;
            pending.extend_from_slice(&frame.children);
            if walk_dependents && let Some(dependents) = self.get_anchor_dependents(id) {
                pending.extend(dependents.iter().copied());
            }
        }
    }

    /// Write resolved geometry and schedule size notifications with one frame lookup.
    pub(crate) fn store_resolved_layout(
        &mut self,
        id: u64,
        layout: CachedFrameLayout,
    ) -> Option<&[u64]> {
        if !self.pending_layout_ids.is_empty() {
            self.pending_layout_ids.remove(&id);
        }
        let frame = self.widgets.get_mut(&id)?;
        frame.layout_rect = Some(layout.rect);
        frame.rect_valid = layout.rect_valid;
        frame.rect_needs_resolution = false;
        frame.anchor_invalidated = layout.anchor_invalidated;
        if update_reported_size(frame, &self.layout_pixel_scale) {
            self.size_changed_ids.insert(id);
        }
        Some(&frame.children)
    }

    /// Take queued size changes in id order, with the size each reports.
    pub(crate) fn drain_size_changes(&mut self) -> Vec<(u64, (f32, f32))> {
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
    (
        scale.round_value(frame, frame.width, true),
        scale.round_value(frame, frame.height, true),
    )
}

/// The frame-unit size `GetSize` reports from the frame's current layout state.
fn resolved_frame_size(frame: &Frame, scale: &LayoutPixelScale) -> (f32, f32) {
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
