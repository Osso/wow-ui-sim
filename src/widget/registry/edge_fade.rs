//! `Frame:SetAlphaGradient`: how the edges of a frame fade what is drawn in it.

use super::WidgetRegistry;
use rustc_hash::FxHashMap;

/// The lengths of the fades of one frame in its units, x and y. Zero does not fade.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct EdgeFade {
    /// Index 0: from the left and the top edge. Stock `ScrollBox.lua` sets it when
    /// there is content above.
    pub first: [f32; 2],
    /// Index 1: from the right and the bottom edge.
    pub second: [f32; 2],
}

/// Fades by frame. Empty for most screens, so that drawing costs one check per region.
#[derive(Debug, Default)]
pub(super) struct EdgeFades(FxHashMap<u64, EdgeFade>);

impl WidgetRegistry {
    /// Set the vector of one index. VERIFIED (answer 495): another index writes no
    /// vector, but the frame then has a gradient.
    pub(crate) fn set_edge_fade(&mut self, id: u64, index: f64, vector: [f32; 2]) {
        let previous = self.edge_fades.0.get(&id).copied();
        let mut fade = previous.unwrap_or_default();
        if index == 0.0 {
            fade.first = vector;
        } else if index == 1.0 {
            fade.second = vector;
        }
        self.edge_fades.0.insert(id, fade);
        if fade != previous.unwrap_or_default() {
            self.mark_subtree_visual_dirty(id);
        }
    }

    pub(crate) fn clear_edge_fade(&mut self, id: u64) {
        if self.edge_fades.0.remove(&id).is_some() {
            self.mark_subtree_visual_dirty(id);
        }
    }

    pub(crate) fn has_edge_fade(&self, id: u64) -> bool {
        self.edge_fades.0.contains_key(&id)
    }

    /// The frame that fades the region `id`: itself or its nearest ancestor with a
    /// gradient. VERIFIED (answer 495): a drawing group has one gradient, not a list.
    /// INFERRED: all descendants fade with the frame.
    pub fn edge_fade_of(&self, id: u64) -> Option<(u64, EdgeFade)> {
        if self.edge_fades.0.is_empty() {
            return None;
        }
        std::iter::successors(self.get(id), |frame| self.get(frame.parent_id?))
            .find_map(|frame| Some((frame.id, *self.edge_fades.0.get(&frame.id)?)))
    }
}
