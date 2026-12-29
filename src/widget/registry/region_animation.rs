//! What animations currently change in the drawing of regions.
//!
//! VERIFIED (clean-room 132, 136): layout, the rect getters and mouse hit tests
//! do not use it. A frame passes it to its regions and child frames.

use super::WidgetRegistry;
use crate::widget::WidgetType;
use crate::widget::affine::{Affine2, Quad, point_in_quad, raw_offset_in_quad};
use rustc_hash::FxHashMap;

/// What one animation group currently draws differently for its target.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RegionTransform {
    /// Translation and Path offset as sampled: UI units, y up, without a scale.
    pub offset: [f32; 2],
    /// Changes about a point of each recipient, earlier orders first.
    pub pivots: Vec<PivotTransform>,
}

/// A change about an origin point of the region that receives it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PivotTransform {
    pub change: PivotChange,
    /// The origin point as fractions of the quad from its left and its top.
    pub origin: [f32; 2],
    /// The origin offsets as set: raw units in the axes of the quad.
    pub origin_offset: [f32; 2],
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PivotChange {
    /// Factors in screen x and y.
    Scale([f32; 2]),
    /// Angle in radians, counter-clockwise on screen.
    Rotate(f32),
}

impl PivotTransform {
    /// The map on a region whose corners are `quad` now.
    ///
    /// VERIFIED (clean-room 136): each recipient takes the origin from its own
    /// current quad and scales in screen axes. A FontString turns its glyphs
    /// and ignores the origin and the offsets of a rotation.
    /// VERIFIED (clean-room 140): a FontString takes the X factor for its text
    /// size. UNKNOWN: the point its text grows from; the selected origin is used.
    fn map(&self, quad: Quad, is_text: bool) -> Affine2 {
        let (origin, offset) = match self.change {
            // UNKNOWN: where the text-local zero is; the rect centre is used.
            PivotChange::Rotate(_) if is_text => ([0.5; 2], [0.0; 2]),
            _ => (self.origin, self.origin_offset),
        };
        let [x, y] = point_in_quad(quad, origin);
        let [dx, dy] = raw_offset_in_quad(quad, offset);
        let pivot = [x + dx, y + dy];
        match self.change {
            PivotChange::Scale([sx, sy]) => {
                let sy = if is_text { sx } else { sy };
                Affine2::about(pivot, [[sx, 0.0], [0.0, sy]])
            }
            PivotChange::Rotate(angle) => {
                let (sin, cos) = angle.sin_cos();
                Affine2::about(pivot, [[cos, sin], [-sin, cos]])
            }
        }
    }
}

impl RegionTransform {
    fn is_neutral(&self) -> bool {
        *self == Self::default()
    }
}

/// Target frame id to the transforms of the groups that change it. Empty while
/// nothing moves, so that drawing costs one check per region.
#[derive(Debug, Default)]
pub(super) struct RegionAnimations {
    by_target: FxHashMap<u64, Vec<(u64, RegionTransform)>>,
}

impl RegionAnimations {
    fn group_targets(&self, group_id: u64) -> Vec<u64> {
        self.by_target
            .iter()
            .filter(|(_, groups)| groups.iter().any(|(id, _)| *id == group_id))
            .map(|(target, _)| *target)
            .collect()
    }

    /// Store what the group does to the target; returns whether that changed.
    fn set(&mut self, group_id: u64, target: u64, transform: Option<RegionTransform>) -> bool {
        let transform = transform.filter(|transform| !transform.is_neutral());
        let groups = self.by_target.entry(target).or_default();
        let index = groups.iter().position(|(id, _)| *id == group_id);
        let changed = index.map(|i| &groups[i].1) != transform.as_ref();
        match (index, transform) {
            (Some(i), Some(transform)) => groups[i].1 = transform,
            (Some(i), None) => drop(groups.remove(i)),
            (None, Some(transform)) => groups.push((group_id, transform)),
            (None, None) => {}
        }
        if groups.is_empty() {
            self.by_target.remove(&target);
        }
        changed
    }
}

impl WidgetRegistry {
    /// Replace everything the group draws differently. Changed targets and
    /// their descendants are drawn again.
    pub(crate) fn set_group_region_transforms(
        &mut self,
        group_id: u64,
        transforms: Vec<(u64, RegionTransform)>,
    ) {
        let mut targets = self.region_animations.group_targets(group_id);
        targets.retain(|target| transforms.iter().all(|(id, _)| id != target));
        let cleared = targets.into_iter().map(|target| (target, None));
        let written = transforms
            .into_iter()
            .map(|(target, transform)| (target, Some(transform)));
        for (target, transform) in cleared.chain(written).collect::<Vec<_>>() {
            if self.region_animations.set(group_id, target, transform) {
                self.mark_drawn_subtree_dirty(target);
            }
        }
    }

    fn mark_drawn_subtree_dirty(&self, root: u64) {
        let mut pending = vec![root];
        while let Some(id) = pending.pop() {
            self.mark_dirty_if_drawn(id);
            if let Some(frame) = self.get(id) {
                pending.extend_from_slice(&frame.children);
            }
        }
    }

    /// For the effects of animations, which also run on hidden frames. A frame without
    /// effective alpha draws nothing; `propagate_effective_alpha` marks it when it shows again.
    pub(crate) fn mark_dirty_if_drawn(&self, id: u64) {
        if self
            .get(id)
            .is_some_and(|frame| frame.effective_alpha > 0.0)
        {
            self.mark_visual_dirty(id);
        }
    }

    pub(super) fn mark_subtree_visual_dirty(&self, root: u64) {
        let mut pending = vec![root];
        while let Some(id) = pending.pop() {
            self.mark_visual_dirty(id);
            if let Some(frame) = self.get(id) {
                pending.extend_from_slice(&frame.children);
            }
        }
    }

    /// Whether any region is drawn away from its layout.
    pub fn has_region_animations(&self) -> bool {
        !self.region_animations.by_target.is_empty()
    }

    /// The transforms of the region and of its ancestors, its own first.
    fn region_transforms(&self, id: u64) -> impl Iterator<Item = &RegionTransform> {
        std::iter::successors(self.get(id), |frame| self.get(frame.parent_id?))
            .filter_map(|frame| self.region_animations.by_target.get(&frame.id))
            .flatten()
            .map(|(_, transform)| transform)
    }

    /// Whether the region or an ancestor of it is drawn away from its layout.
    pub fn is_region_animated(&self, id: u64) -> bool {
        self.has_region_animations() && self.region_transforms(id).next().is_some()
    }

    /// How far the region is drawn from its layout, in layout units, y down.
    ///
    /// VERIFIED (clean-room 136): offsets use the effective scale of the region
    /// that is drawn, also when an ancestor is the animated target.
    pub fn drawn_offset(&self, id: u64) -> [f32; 2] {
        if !self.has_region_animations() {
            return [0.0; 2];
        }
        let Some(scale) = self.get(id).map(|frame| frame.effective_scale) else {
            return [0.0; 2];
        };
        let [x, y] = self
            .region_transforms(id)
            .fold([0.0; 2], |[x, y], transform| {
                [x + transform.offset[0], y + transform.offset[1]]
            });
        [x * scale, -y * scale]
    }

    /// The changes that act on the region, in the order they apply.
    ///
    /// VERIFIED (clean-room 140): a quad takes every factor, so factors
    /// multiply; a FontString takes only the current one.
    fn applied_pivots(&self, id: u64, is_text: bool) -> Vec<&PivotTransform> {
        let is_scale = |pivot: &PivotTransform| matches!(pivot.change, PivotChange::Scale(_));
        let mut pivots: Vec<_> = self
            .region_transforms(id)
            .flat_map(|transform| &transform.pivots)
            .collect();
        if is_text && let Some(current) = pivots.iter().rposition(|pivot| is_scale(pivot)) {
            let mut index = 0;
            pivots.retain(|pivot| {
                let keep = index == current || !is_scale(pivot);
                index += 1;
                keep
            });
        }
        pivots
    }

    /// The map from where region `id` with corners `quad` is laid out to where
    /// it is drawn: the offsets, then each pivot change about a point of the
    /// quad as moved so far. `None` when no animation changes the region.
    ///
    /// UNKNOWN: the native order of several changes.
    pub fn drawn_transform(&self, id: u64, quad: Quad) -> Option<Affine2> {
        if !self.is_region_animated(id) {
            return None;
        }
        let is_text = self.get(id)?.widget_type == WidgetType::FontString;
        let moved = Affine2::translation(self.drawn_offset(id));
        let pivots = self.applied_pivots(id, is_text);
        Some(pivots.into_iter().fold(moved, |map, pivot| {
            let current = quad.map(|corner| map.apply(corner));
            map.then(pivot.map(current, is_text))
        }))
    }
}
