//! `SetCollapsesLayout`: a region that is not visible lends its anchors to the regions
//! anchored to it. See docs/specs/collapses-layout.md.

use std::borrow::Cow;

use super::WidgetRegistry;
use crate::widget::{Anchor, Frame};

impl WidgetRegistry {
    pub(crate) fn set_collapses_layout(&mut self, id: u64, collapses: bool) {
        let changed = if collapses {
            self.collapsing_ids.insert(id)
        } else {
            self.collapsing_ids.remove(&id)
        };
        if changed && !self.is_ancestor_visible(id) {
            self.layout_collapse_changed(id);
        }
    }

    pub(crate) fn collapses_layout(&self, id: u64) -> bool {
        self.collapsing_ids.contains(&id)
    }

    /// A hidden ancestor collapses the region too.
    pub(crate) fn is_collapsed(&self, id: u64) -> bool {
        self.collapses_layout(id) && !self.is_ancestor_visible(id)
    }

    /// `root_id` became visible or lost its visibility: the collapsing regions of its subtree
    /// place their dependents again.
    pub(super) fn note_collapse_changes(&mut self, root_id: u64) {
        if self.collapsing_ids.is_empty() {
            return;
        }
        let ids = self.collapsing_ids.iter().copied();
        let changed: Vec<u64> = ids.filter(|&id| self.is_in_subtree(id, root_id)).collect();
        for id in changed {
            self.layout_collapse_changed(id);
        }
    }

    fn layout_collapse_changed(&mut self, id: u64) {
        if self.get_anchor_dependents(id).is_some() {
            self.invalidate_rect_chain(id);
            self.queue_anchor_layout(id);
        }
    }

    fn is_in_subtree(&self, id: u64, root_id: u64) -> bool {
        let parent = |id: &u64| self.get(*id).and_then(|frame| frame.parent_id);
        std::iter::successors(Some(id), parent).any(|id| id == root_id)
    }

    /// The anchors that place `frame`: its own, or for a collapsed relative region the
    /// ones that this region lends.
    pub(crate) fn layout_anchors<'frame>(&self, frame: &'frame Frame) -> Cow<'frame, [Anchor]> {
        if self.lent_anchors(frame).next().is_none() {
            return Cow::Borrowed(&frame.anchors);
        }
        let mut anchors = frame.anchors.clone();
        for (index, lent) in self.lent_anchors(frame) {
            anchors[index] = lent;
        }
        Cow::Owned(anchors)
    }

    /// The anchors of `frame` that collapsed regions replace, with their index.
    pub(crate) fn lent_anchors(&self, frame: &Frame) -> impl Iterator<Item = (usize, Anchor)> {
        let own: &[Anchor] = if self.collapsing_ids.is_empty() {
            &[]
        } else {
            &frame.anchors
        };
        let lent = move |(index, anchor)| Some((index, self.lent_anchor(frame, anchor)?));
        own.iter().enumerate().filter_map(lent)
    }

    /// The anchor that replaces `anchor` of `frame`: the same point of the collapsed region
    /// that it is anchored to, with target, relative point and offsets. This repeats while
    /// the new target is collapsed too. `None` when the anchor stays.
    pub(crate) fn lent_anchor(&self, frame: &Frame, anchor: &Anchor) -> Option<Anchor> {
        let first = target_of(frame, anchor)?;
        let mut target = first;
        let mut lent = None;
        // A chain passes each collapsing region at most once.
        for _ in 0..self.collapsing_ids.len() {
            let Some(next) = self.point_of_collapsed(target, anchor) else {
                break;
            };
            target = next.relative_to_id? as u64;
            lent = Some(next);
            if target == first {
                break;
            }
        }
        lent
    }

    /// The point of the collapsed region `id` that has the name of `anchor`.
    fn point_of_collapsed(&self, id: u64, anchor: &Anchor) -> Option<Anchor> {
        if !self.is_collapsed(id) {
            return None;
        }
        let region = self.get(id)?;
        let same_point = |own: &&Anchor| own.point == anchor.point;
        let mut point = region.anchors.iter().find(same_point)?.clone();
        point.relative_to_id = Some(target_of(region, &point)? as usize);
        Some(point)
    }
}

/// An anchor without a relative region uses the parent.
fn target_of(frame: &Frame, anchor: &Anchor) -> Option<u64> {
    let own = anchor.relative_to_id.map(|id| id as u64);
    own.or(frame.parent_id)
}
