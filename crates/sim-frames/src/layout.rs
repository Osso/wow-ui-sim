//! Layout computation helpers for WoW frame positioning.

use rustc_hash::FxHashMap;
pub use sim_base::layout::apply_scroll_offsets;
pub use sim_base::layout::compute_frame_rect;
pub use sim_base::layout::compute_frame_rect_cached;
use sim_base::layout::constraining_anchors;
use sim_base::layout::frame_anchor_target_rect_status;
use sim_base::layout::resolve_multi_anchor_edges;
use sim_base::layout::resolve_parent_layout;
use sim_base::layout::scroll_edge_offset;

#[path = "layout_cache.rs"]
pub mod layout_cache;
pub use layout_cache::{CachedFrameLayout, LayoutCache};

use crate::LayoutRect;
use crate::widget::Anchor;
use crate::widget::WidgetRegistry;

/// Cumulative presentation offsets for one traversal of an unchanged registry.
/// Descendants reuse their ancestors' offsets rather than walking to the root.
#[derive(Default)]
pub struct ScrollOffsetCache {
    offsets: FxHashMap<u64, (f32, f32)>,
    missing: Vec<u64>,
}

impl ScrollOffsetCache {
    pub fn apply(
        &mut self,
        registry: &WidgetRegistry,
        id: u64,
        mut rect: LayoutRect,
    ) -> LayoutRect {
        let mut total = self.collect_uncached_ancestors(registry, id);
        for frame_id in self.missing.drain(..).rev() {
            let frame = registry
                .get(frame_id)
                .expect("frame collected from registry");
            if let Some(parent) = frame.parent_id.and_then(|id| registry.get(id)) {
                let (x, y) = scroll_edge_offset(frame, parent);
                total.0 += x;
                total.1 += y;
            }
            self.offsets.insert(frame_id, total);
        }
        rect.x -= total.0;
        rect.y -= total.1;
        rect
    }

    fn collect_uncached_ancestors(&mut self, registry: &WidgetRegistry, id: u64) -> (f32, f32) {
        let mut current_id = id;
        loop {
            if let Some(&offset) = self.offsets.get(&current_id) {
                return offset;
            }
            let Some(frame) = registry.get(current_id) else {
                return (0.0, 0.0);
            };
            self.missing.push(current_id);
            let Some(parent_id) = frame.parent_id else {
                return (0.0, 0.0);
            };
            current_id = parent_id;
        }
    }
}

/// Right minus left of the anchors of `id` in its local units, when both edges
/// have a value (clean-room 220 a). Inverted edges give a negative width.
pub(crate) fn anchored_width(
    registry: &WidgetRegistry,
    id: u64,
    (screen_width, screen_height): (f32, f32),
) -> Option<f32> {
    let frame = registry.get(id).filter(|frame| frame.anchors.len() >= 2)?;
    let mut cache = LayoutCache::default();
    let parent = resolve_parent_layout(registry, frame, screen_width, screen_height, &mut cache);
    let screen = (screen_width, screen_height);
    let own = registry.layout_anchors(frame);
    let kept = constraining_anchors(registry, frame, &own, parent, screen, &mut cache);
    let usable = |anchor: &&Anchor| {
        frame_anchor_target_rect_status(registry, frame, anchor, parent, &cache).0
    };
    let anchors: Vec<Anchor> = kept.iter().filter(usable).cloned().collect();
    let edges = resolve_multi_anchor_edges(
        registry,
        frame,
        &anchors,
        parent.rect,
        screen_width,
        screen_height,
        &mut cache,
    );
    Some((edges.right_x? - edges.left_x?) / frame.effective_scale.max(1e-6))
}
