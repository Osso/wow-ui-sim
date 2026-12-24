//! What animations currently change in the drawing of regions.
//!
//! VERIFIED (clean-room 132, 136): layout, the rect getters and mouse hit tests
//! do not use it. A frame passes it to its regions and child frames.

use super::WidgetRegistry;
use rustc_hash::FxHashMap;

/// What one animation group currently draws differently for its target.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RegionTransform {
    /// Translation and Path offset as sampled: UI units, y up, without a scale.
    pub offset: [f32; 2],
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
                self.mark_subtree_visual_dirty(target);
            }
        }
    }

    fn mark_subtree_visual_dirty(&self, root: u64) {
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
}
