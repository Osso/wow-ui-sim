//! Anchor dependency tracking: reverse index and cycle detection.

use std::collections::{HashMap, VecDeque};

use rustc_hash::FxHashSet;

use super::WidgetRegistry;
use crate::widget::AnchorPoint;
use crate::widget::clamp_geometry::{
    COORDINATE_ROOT, COORDINATE_ROOT_PROPAGATION, uses_retail_clamp_producers,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AnchorCyclePath {
    pub relative_to_id: u64,
    pub dependent_id: u64,
    pub dependent_ancestors: Vec<u64>,
}

impl WidgetRegistry {
    fn collect_direct_anchor_targets(&self, frame_id: u64) -> Vec<u64> {
        self.widgets
            .get(&frame_id)
            .map(|frame| {
                frame
                    .anchors
                    .iter()
                    .filter_map(|anchor| anchor.relative_to_id.map(|target| target as u64))
                    .collect()
            })
            .unwrap_or_default()
    }

    /// Make the reverse anchor index agree with the anchors of one frame.
    pub fn reindex_anchor_dependents_for_frame(&mut self, frame_id: u64) {
        if !uses_retail_clamp_producers() {
            self.remove_all_anchor_dependents_for(frame_id);
        }
        let direct_targets = self.collect_direct_anchor_targets(frame_id);
        if crate::client_profile::ACTIVE.shares_retail_12_api() {
            let mut removed = self
                .frame_anchor_targets
                .get(&frame_id)
                .cloned()
                .unwrap_or_default();
            removed.retain(|target| !direct_targets.contains(target));
            for target in removed {
                self.remove_anchor_dependent(target, frame_id);
            }
            for target in direct_targets {
                self.add_anchor_dependent(target, frame_id);
            }
            return;
        }
        for target in direct_targets {
            self.anchor_dependents.insert(target, frame_id);
        }
    }

    /// Check if setting a point from `frame_id` to `relative_to_id` would create a cycle.
    /// A cycle exists if relative_to (or any of its anchor dependencies) already
    /// depends on frame_id.
    pub fn would_create_anchor_cycle(&self, frame_id: u64, relative_to_id: u64) -> bool {
        frame_id == relative_to_id || self.anchor_dependency_reaches_frame(relative_to_id, frame_id)
    }

    pub fn describe_anchor_cycle(
        &self,
        frame_id: u64,
        relative_to_id: u64,
    ) -> Option<AnchorCyclePath> {
        if frame_id == relative_to_id {
            return Some(AnchorCyclePath {
                relative_to_id,
                dependent_id: relative_to_id,
                dependent_ancestors: Vec::new(),
            });
        }

        let path = self.anchor_dependency_path(relative_to_id, frame_id)?;
        let dependent_id = path.iter().rev().nth(1).copied().unwrap_or(relative_to_id);
        let dependent_ancestors = path[..path.len().saturating_sub(2)]
            .iter()
            .rev()
            .copied()
            .collect();

        Some(AnchorCyclePath {
            relative_to_id,
            dependent_id,
            dependent_ancestors,
        })
    }

    fn anchor_dependency_reaches_frame(&self, start_id: u64, target_id: u64) -> bool {
        let mut queue = VecDeque::from([start_id]);
        let mut seen = FxHashSet::from_iter([start_id]);

        while let Some(check_id) = queue.pop_front() {
            if self.enqueue_anchor_dependencies(check_id, target_id, &mut queue, &mut seen) {
                return true;
            }
        }

        false
    }

    fn anchor_dependency_path(&self, start_id: u64, target_id: u64) -> Option<Vec<u64>> {
        let mut queue = VecDeque::from([start_id]);
        let mut seen = FxHashSet::from_iter([start_id]);
        let mut parents = HashMap::from([(start_id, start_id)]);

        while let Some(check_id) = queue.pop_front() {
            for anchor_target_id in self.anchor_target_ids(check_id) {
                if seen.insert(anchor_target_id) {
                    parents.insert(anchor_target_id, check_id);
                    if anchor_target_id == target_id {
                        return Some(rebuild_anchor_cycle_path(&parents, start_id, target_id));
                    }
                    queue.push_back(anchor_target_id);
                }
            }
        }

        None
    }

    fn enqueue_anchor_dependencies(
        &self,
        frame_id: u64,
        target_id: u64,
        queue: &mut VecDeque<u64>,
        seen: &mut FxHashSet<u64>,
    ) -> bool {
        for anchor_target_id in self.anchor_target_ids(frame_id) {
            if anchor_target_id == target_id {
                return true;
            }
            if seen.insert(anchor_target_id) {
                queue.push_back(anchor_target_id);
            }
        }

        false
    }

    fn anchor_target_ids(&self, frame_id: u64) -> impl Iterator<Item = u64> + '_ {
        self.widgets
            .get(&frame_id)
            .into_iter()
            .flat_map(|frame| frame.anchors.iter())
            .filter_map(|anchor| anchor.relative_to_id.map(|target_id| target_id as u64))
    }

    /// Inspect active anchors only, not historical reverse dirty dependencies.
    pub(crate) fn anchor_chain_reaches_region(&self, start_id: u64) -> bool {
        let mut pending = vec![start_id];
        let mut seen = FxHashSet::default();

        while let Some(id) = pending.pop() {
            if !seen.insert(id) {
                continue;
            }
            let Some(frame) = self.widgets.get(&id) else {
                continue;
            };
            if matches!(
                frame.widget_type,
                crate::widget::WidgetType::Texture | crate::widget::WidgetType::FontString
            ) {
                return true;
            }
            pending.extend(self.anchor_target_ids(id));
        }

        false
    }

    /// Record that `frame_id` is anchored to `target_id`.
    pub fn add_anchor_dependent(&mut self, target_id: u64, frame_id: u64) {
        let inserted = self.anchor_dependents.insert(target_id, frame_id);
        self.frame_anchor_targets
            .entry(frame_id)
            .or_default()
            .insert(target_id);
        if inserted {
            self.wake_deferred_roots_reaching(std::iter::once(frame_id));
        }
        if uses_retail_clamp_producers() && inserted {
            self.ordered_anchor_dependents
                .entry(target_id)
                .or_default()
                .push(frame_id);
            self.inherit_anchor_propagation(target_id, frame_id);
        }
    }

    /// Replace a line's tracked endpoint targets and mark the reverse index.
    pub(crate) fn update_line_endpoint_dependents(
        &mut self,
        line_id: u64,
        old_targets: [Option<u64>; 2],
        new_targets: [Option<u64>; 2],
    ) {
        let old_set: FxHashSet<u64> = old_targets.into_iter().flatten().collect();
        let new_set: FxHashSet<u64> = new_targets.into_iter().flatten().collect();
        if old_set == new_set {
            return;
        }
        for target in old_set.difference(&new_set) {
            self.line_endpoint_dependents.remove(*target, line_id);
        }
        for target in new_set.difference(&old_set) {
            self.line_endpoint_dependents.insert(*target, line_id);
        }
        self.wake_deferred_roots_reaching(std::iter::once(line_id));
    }

    fn inherit_anchor_propagation(&mut self, target_id: u64, frame_id: u64) {
        let requested = if target_id == COORDINATE_ROOT as u64 {
            Some(COORDINATE_ROOT_PROPAGATION)
        } else {
            self.widgets
                .get(&target_id)
                .map(|frame| frame.anchor_propagation)
        };
        if let Some(requested) = requested {
            self.request_anchor_propagation(frame_id, requested);
        }
    }

    /// Remove `frame_id` from `target_id`'s dependents.
    pub fn remove_anchor_dependent(&mut self, target_id: u64, frame_id: u64) {
        if let Some(set) = self.frame_anchor_targets.get_mut(&frame_id) {
            set.remove(&target_id);
            if set.is_empty() {
                self.frame_anchor_targets.remove(&frame_id);
            }
        }
        self.remove_anchor_dependent_from_target(target_id, frame_id);
    }

    /// Call before `point` of `frame_id` changes: drop its reverse dependency,
    /// unless another point of the frame still uses the same target.
    pub fn release_anchor_point_dependency(&mut self, frame_id: u64, point: AnchorPoint) {
        let Some(frame) = self.widgets.get(&frame_id) else {
            return;
        };
        let changing = frame.anchors.iter().find(|anchor| anchor.point == point);
        let Some(target) = changing.and_then(|anchor| anchor.relative_to_id) else {
            return;
        };
        let shared = frame
            .anchors
            .iter()
            .any(|anchor| anchor.point != point && anchor.relative_to_id == Some(target));
        if !shared {
            self.remove_anchor_dependent(target as u64, frame_id);
        }
    }

    fn remove_anchor_dependent_from_target(&mut self, target_id: u64, frame_id: u64) {
        self.anchor_dependents.remove(target_id, frame_id);
        if uses_retail_clamp_producers()
            && let Some(ids) = self.ordered_anchor_dependents.get_mut(&target_id)
        {
            ids.retain(|id| *id != frame_id);
            if ids.is_empty() {
                self.ordered_anchor_dependents.remove(&target_id);
            }
        }
    }

    /// Remove `frame_id` from every reverse-index entry it is registered in.
    pub fn remove_all_anchor_dependents_for(&mut self, frame_id: u64) {
        if let Some(targets) = self.frame_anchor_targets.remove(&frame_id) {
            for target in targets {
                self.remove_anchor_dependent_from_target(target, frame_id);
            }
        }
    }

    /// Get frame IDs anchored to `target_id`.
    pub fn get_anchor_dependents(&self, target_id: u64) -> Option<&FxHashSet<u64>> {
        self.anchor_dependents.get(&target_id)
    }

    /// Frames whose layout reads the rect of `target_id`: the frames anchored to
    /// it, then the lines with an end on it. A set that is present is not empty.
    pub(crate) fn layout_dependent_sets(&self, target_id: u64) -> [Option<&FxHashSet<u64>>; 2] {
        [
            self.anchor_dependents.get(&target_id),
            self.line_endpoint_dependents.get(&target_id),
        ]
    }

    /// The members of `layout_dependent_sets`, in the same order.
    pub(crate) fn layout_dependents(&self, target_id: u64) -> impl Iterator<Item = u64> + '_ {
        let sets = self.layout_dependent_sets(target_id);
        sets.into_iter().flatten().flatten().copied()
    }

    fn frame_needs_geometry(&self, id: u64) -> bool {
        let Some(frame) = self.widgets.get(&id) else {
            return false;
        };
        let is_root =
            frame.name.as_deref() == Some("UIParent") || (frame.parent_id.is_none() && id == 1);
        let root_stale = is_root && (!frame.rect_valid || frame.anchor_invalidated);
        frame.layout_rect.is_none()
            || frame.rect_needs_resolution
            || self.is_rect_dirty(id)
            || root_stale
    }

    fn target_needs_resolve(&self, id: u64) -> bool {
        self.widgets
            .get(&id)
            .is_some_and(|target| target.layout_rect.is_none() || self.is_rect_dirty(id))
    }

    fn frame_anchor_target_ids(
        &self,
        frame: &crate::widget::Frame,
        has_layout_path: bool,
    ) -> Vec<u64> {
        if frame.anchors.is_empty() {
            if let Some(line_targets) = crate::layout::line_anchor_targets(frame) {
                line_targets.to_vec()
            } else if has_layout_path {
                frame.parent_id.into_iter().collect()
            } else {
                Vec::new()
            }
        } else {
            frame
                .anchors
                .iter()
                .filter_map(|anchor| {
                    anchor
                        .relative_to_id
                        .map(|id| id as u64)
                        .or(frame.parent_id)
                })
                .collect()
        }
    }

    fn geometry_target_ids(&self, frame: &crate::widget::Frame, id: u64) -> (Vec<u64>, bool) {
        let has_layout_path = crate::layout::frame_has_layout_anchor(self, frame, id)
            || crate::layout::has_sized_slider_thumb_binding(self, frame);
        let ids = self.frame_anchor_target_ids(frame, has_layout_path);
        (ids, has_layout_path)
    }

    pub fn anchor_geometry_targets(&self, id: u64) -> (Vec<(u64, bool)>, bool) {
        let Some(frame) = self.widgets.get(&id) else {
            return (Vec::new(), false);
        };
        let (ids, has_layout_path) = self.geometry_target_ids(frame, id);
        let targets = ids
            .into_iter()
            .map(|target_id| (target_id, self.target_needs_resolve(target_id)))
            .collect();
        (targets, has_layout_path)
    }

    pub(super) fn anchor_geometry_target_ids(&self, id: u64) -> Vec<u64> {
        let Some(frame) = self.widgets.get(&id) else {
            return Vec::new();
        };
        self.geometry_target_ids(frame, id).0
    }

    /// Whether the frame or any cached anchor target needs geometry work.
    pub fn has_pending_geometry_chain(&self, id: u64) -> bool {
        let mut stack = vec![id];
        let mut visited = FxHashSet::default();
        while let Some(current) = stack.pop() {
            if !visited.insert(current) {
                continue;
            }
            #[cfg(test)]
            self.geometry_pending_chain_nodes
                .set(self.geometry_pending_chain_nodes.get() + 1);
            if self.frame_needs_geometry(current) {
                return true;
            }
            stack.extend(self.anchor_geometry_target_ids(current));
        }
        false
    }

    /// Invalidate stored dependent geometry. A dependent without a rectangle
    /// already needs its initial layout and has no cached visual to invalidate.
    /// `moved`: the target has another rectangle, so the dependents move with it.
    /// Otherwise a dependent that moves is marked when its rectangle is stored.
    pub fn mark_anchor_dependents_rect_dirty(&mut self, target_id: u64, moved: bool) {
        let sets = self.layout_dependent_sets(target_id);
        if matches!(sets, [None, None]) {
            return;
        }
        let mut ids = Vec::new();
        for dependents in sets.into_iter().flatten() {
            ids.extend(dependents.iter().copied());
        }
        for dependent_id in ids {
            if self
                .get(dependent_id)
                .is_some_and(|frame| frame.layout_rect.is_some())
            {
                self.queue_rect(dependent_id);
                if moved {
                    self.mark_rect_moved(dependent_id);
                }
            }
        }
    }

    /// Rebuild the reverse anchor index from all existing anchors.
    /// Call once after initial load to capture anchors set during XML parsing
    /// and frame creation.
    pub fn rebuild_anchor_index(&mut self) {
        let frame_ids = if uses_retail_clamp_producers() {
            // Keep existing dependency order; index the rest in
            // simulator creation order.
            self.ordered_ids.clone()
        } else {
            self.anchor_dependents.clear();
            self.frame_anchor_targets.clear();
            self.widgets.keys().copied().collect()
        };
        for frame_id in frame_ids {
            self.reindex_anchor_dependents_for_frame(frame_id);
        }
    }
}

fn rebuild_anchor_cycle_path(
    parents: &HashMap<u64, u64>,
    start_id: u64,
    target_id: u64,
) -> Vec<u64> {
    let mut path = vec![target_id];
    let mut current = target_id;

    while current != start_id {
        current = parents.get(&current).copied().unwrap_or(start_id);
        path.push(current);
    }

    path.reverse();
    path
}
