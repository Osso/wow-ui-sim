//! Layout computation helpers for WoW frame positioning.

use rustc_hash::FxHashMap;
use std::borrow::Cow;

#[path = "layout_cache.rs"]
mod layout_cache;
pub(crate) use layout_cache::LayoutRecompute;
pub use layout_cache::{CachedFrameLayout, LayoutCache};

#[path = "layout_line.rs"]
mod layout_line;
#[path = "layout_render_eligibility.rs"]
mod layout_render_eligibility;
#[path = "layout_slider_thumb.rs"]
mod layout_slider_thumb;

use crate::LayoutRect;
use crate::widget::{Anchor, AnchorPoint, WidgetRegistry, WidgetType};
use layout_line::resolve_line_frame_rect;
pub use layout_line::{line_anchor_targets, line_endpoint};
pub use layout_render_eligibility::{frame_has_layout_anchor, frame_has_render_layout};
pub(crate) use layout_slider_thumb::has_sized_slider_thumb_binding;
pub use layout_slider_thumb::resolved_slider_thumb_rect;

/// Offset contributed by the designated scroll-child edge, in screen pixels.
fn scroll_edge_offset(child: &crate::widget::Frame, parent: &crate::widget::Frame) -> (f32, f32) {
    if parent.widget_type == WidgetType::ScrollFrame && parent.scroll_child_id == Some(child.id) {
        (
            parent.scroll_horizontal as f32 * child.effective_scale,
            parent.scroll_vertical as f32 * child.effective_scale,
        )
    } else {
        (0.0, 0.0)
    }
}

/// Translate presentation geometry without changing logical anchors or layout.
/// Each designated scroll-child edge contributes once, including nested views.
pub fn apply_scroll_offsets(
    registry: &WidgetRegistry,
    id: u64,
    mut rect: LayoutRect,
) -> LayoutRect {
    let mut current_id = id;
    while let Some(child) = registry.get(current_id) {
        let Some(parent) = child.parent_id.and_then(|id| registry.get(id)) else {
            break;
        };
        let (x, y) = scroll_edge_offset(child, parent);
        rect.x -= x;
        rect.y -= y;
        current_id = parent.id;
    }
    rect
}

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

/// Resolved edge constraints from multiple anchors.
struct AnchorEdges {
    left_x: Option<f32>,
    right_x: Option<f32>,
    top_y: Option<f32>,
    bottom_y: Option<f32>,
    center_x: Option<f32>,
    center_y: Option<f32>,
}

/// Resolved anchor targets keyed by the point on the frame being positioned.
struct AnchorPointTargets([Option<(f32, f32)>; 9]);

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
    let kept = constraining_anchors(registry, frame, parent, screen, &mut cache);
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

/// Resolve each anchor in a multi-anchor frame to edge constraints.
fn resolve_multi_anchor_edges(
    registry: &WidgetRegistry,
    frame: &crate::widget::Frame,
    anchors: &[Anchor],
    parent_rect: LayoutRect,
    screen_width: f32,
    screen_height: f32,
    cache: &mut LayoutCache,
) -> AnchorEdges {
    let mut targets = empty_anchor_point_targets();

    for anchor in anchors {
        resolve_multi_anchor_target(
            &mut targets,
            registry,
            anchor,
            parent_rect,
            frame,
            screen_width,
            screen_height,
            cache,
        );
    }

    anchor_point_targets_to_edges(targets)
}

fn empty_anchor_point_targets() -> AnchorPointTargets {
    AnchorPointTargets([None; 9])
}

fn resolve_anchor_relative_rect(
    registry: &WidgetRegistry,
    anchor: &Anchor,
    parent: (Option<u64>, LayoutRect),
    screen_size: (f32, f32),
    cache: &mut LayoutCache,
) -> LayoutRect {
    let (parent_id, parent_rect) = parent;
    let (screen_width, screen_height) = screen_size;
    let target_id = anchor.relative_to_id.map(|id| id as u64);
    if let Some(id) = target_id.filter(|id| Some(*id) != parent_id) {
        return compute_frame_rect_cached(registry, id, screen_width, screen_height, cache).rect;
    }
    parent_rect
}

fn resolve_multi_anchor_target(
    targets: &mut AnchorPointTargets,
    registry: &WidgetRegistry,
    anchor: &crate::widget::Anchor,
    parent_rect: LayoutRect,
    frame: &crate::widget::Frame,
    screen_width: f32,
    screen_height: f32,
    cache: &mut LayoutCache,
) {
    let relative_rect = resolve_anchor_relative_rect(
        registry,
        anchor,
        (frame.parent_id, parent_rect),
        (screen_width, screen_height),
        cache,
    );
    let target = resolve_anchor_target(registry, frame, anchor, relative_rect);
    set_anchor_target(targets, anchor.point, target);
}

fn resolve_anchor_target(
    registry: &WidgetRegistry,
    frame: &crate::widget::Frame,
    anchor: &crate::widget::Anchor,
    relative_rect: LayoutRect,
) -> (f32, f32) {
    let (anchor_x, anchor_y) = anchor_position(
        anchor.relative_point,
        relative_rect.x,
        relative_rect.y,
        relative_rect.width,
        relative_rect.height,
    );
    let (x_offset, y_offset) = if frame.round_layout_to_nearest_pixel {
        (
            registry.round_layout_displacement(frame, anchor.x_offset),
            registry.round_layout_displacement(frame, anchor.y_offset),
        )
    } else {
        (anchor.x_offset, anchor.y_offset)
    };
    (
        anchor_x + x_offset * frame.effective_scale,
        anchor_y - y_offset * frame.effective_scale,
    )
}

fn set_anchor_target(targets: &mut AnchorPointTargets, point: AnchorPoint, target: (f32, f32)) {
    targets.0[anchor_point_slot(point)] = Some(target);
}

fn anchor_point_targets_to_edges(targets: AnchorPointTargets) -> AnchorEdges {
    let target = |point| targets.0[anchor_point_slot(point)];

    AnchorEdges {
        left_x: target_x(target(AnchorPoint::TopLeft))
            .or_else(|| target_x(target(AnchorPoint::Left)))
            .or_else(|| target_x(target(AnchorPoint::BottomLeft))),
        right_x: target_x(target(AnchorPoint::TopRight))
            .or_else(|| target_x(target(AnchorPoint::Right)))
            .or_else(|| target_x(target(AnchorPoint::BottomRight))),
        top_y: target_y(target(AnchorPoint::TopLeft))
            .or_else(|| target_y(target(AnchorPoint::Top)))
            .or_else(|| target_y(target(AnchorPoint::TopRight))),
        bottom_y: target_y(target(AnchorPoint::BottomLeft))
            .or_else(|| target_y(target(AnchorPoint::Bottom)))
            .or_else(|| target_y(target(AnchorPoint::BottomRight))),
        center_x: target_x(target(AnchorPoint::Top))
            .or_else(|| target_x(target(AnchorPoint::Center)))
            .or_else(|| target_x(target(AnchorPoint::Bottom))),
        center_y: target_y(target(AnchorPoint::Left))
            .or_else(|| target_y(target(AnchorPoint::Center)))
            .or_else(|| target_y(target(AnchorPoint::Right))),
    }
}

fn anchor_point_slot(point: AnchorPoint) -> usize {
    match point {
        AnchorPoint::TopLeft => 0,
        AnchorPoint::Top => 1,
        AnchorPoint::TopRight => 2,
        AnchorPoint::Left => 3,
        AnchorPoint::Center => 4,
        AnchorPoint::Right => 5,
        AnchorPoint::BottomLeft => 6,
        AnchorPoint::Bottom => 7,
        AnchorPoint::BottomRight => 8,
    }
}

fn target_x(target: Option<(f32, f32)>) -> Option<f32> {
    target.map(|(x, _)| x)
}

fn target_y(target: Option<(f32, f32)>) -> Option<f32> {
    target.map(|(_, y)| y)
}

fn compute_rect_from_edges(
    registry: &WidgetRegistry,
    edges: AnchorEdges,
    frame: &crate::widget::Frame,
    parent_rect: LayoutRect,
) -> LayoutRect {
    let (width, height) = rounded_intrinsic_size(registry, frame);
    let edges = collapse_inverted_edges(edges);
    let horizontal = resolve_axis_layout(
        edges.left_x,
        edges.right_x,
        edges.center_x,
        width > 0.0,
        scaled_intrinsic_dimension(frame, width.max(0.0)),
        parent_rect.x,
        parent_rect.width,
    );
    let vertical = resolve_axis_layout(
        edges.top_y,
        edges.bottom_y,
        edges.center_y,
        height > 0.0 || frame.fits_simple_html_contents(),
        scaled_intrinsic_dimension(frame, height.max(0.0)),
        parent_rect.y,
        parent_rect.height,
    );
    rect_from_axis_layouts(horizontal, vertical)
}

fn intrinsic_layout_height(frame: &crate::widget::Frame) -> f32 {
    let scroll_height = frame
        .editbox_presentation
        .as_ref()
        .and_then(|presentation| presentation.scroll_content_height);
    scroll_height.map_or(frame.height, |scroll| frame.height.max(scroll))
}

fn rounded_intrinsic_size(registry: &WidgetRegistry, frame: &crate::widget::Frame) -> (f32, f32) {
    // The stored size can still be the unanchored FontString's unit default.
    let empty_text = frame.widget_type == WidgetType::FontString && frame.has_no_text();
    let width = if empty_text && frame.width_is_text_auto {
        0.0
    } else {
        frame.width
    };
    let height = if empty_text && frame.height_is_text_auto {
        0.0
    } else {
        intrinsic_layout_height(frame)
    };
    (
        registry.round_layout_dimension(frame, width),
        registry.round_layout_dimension(frame, height),
    )
}

fn scaled_intrinsic_size(registry: &WidgetRegistry, frame: &crate::widget::Frame) -> (f32, f32) {
    let (width, height) = rounded_intrinsic_size(registry, frame);
    (
        scaled_intrinsic_dimension(frame, width),
        scaled_intrinsic_dimension(frame, height),
    )
}

fn scaled_intrinsic_dimension(frame: &crate::widget::Frame, size: f32) -> f32 {
    frame.minimum_extent(size) * frame.effective_scale
}

fn rect_from_axis_layouts(horizontal: AxisLayout, vertical: AxisLayout) -> LayoutRect {
    LayoutRect {
        x: horizontal.position,
        y: vertical.position,
        width: horizontal.size,
        height: vertical.size,
    }
}

struct AxisLayout {
    position: f32,
    size: f32,
}

fn resolve_axis_layout(
    start: Option<f32>,
    end: Option<f32>,
    center: Option<f32>,
    has_intrinsic_size: bool,
    scaled_intrinsic_size: f32,
    parent_start: f32,
    parent_size: f32,
) -> AxisLayout {
    let (start, end) = if has_intrinsic_size {
        (start, end)
    } else {
        complete_axis_bounds(start, end, center)
    };
    let size = match (start, end) {
        (Some(start), Some(end)) => end - start,
        _ => scaled_intrinsic_size,
    };
    let position = resolve_axis_position(start, end, center, size, parent_start, parent_size);
    AxisLayout { position, size }
}

// An unset dimension can be constrained by an edge and the center as well
// as by two opposite edges (e.g. ChromieTimeFrame.Title: LEFT and TOP).
fn complete_axis_bounds(
    start: Option<f32>,
    end: Option<f32>,
    center: Option<f32>,
) -> (Option<f32>, Option<f32>) {
    match (start, end, center) {
        (Some(left), None, Some(mid)) if mid >= left => (Some(left), Some(2.0 * mid - left)),
        (None, Some(right), Some(mid)) if mid <= right => (Some(2.0 * mid - right), Some(right)),
        _ => (start, end),
    }
}

/// Inverted edges give size 0: the right edge goes to the left edge and the top
/// edge to the bottom edge (answer 219). Screen y grows downwards.
fn collapse_inverted_edges(edges: AnchorEdges) -> AnchorEdges {
    let right_x = edges
        .right_x
        .map(|right| edges.left_x.map_or(right, |left| right.max(left)));
    let top_y = edges
        .top_y
        .map(|top| edges.bottom_y.map_or(top, |bottom| top.min(bottom)));
    AnchorEdges {
        right_x,
        top_y,
        ..edges
    }
}

/// A negative size gives an empty rect, by the same edge rule.
fn collapse_negative_size(rect: LayoutRect) -> LayoutRect {
    LayoutRect {
        x: rect.x,
        y: rect.y + rect.height.min(0.0),
        width: rect.width.max(0.0),
        height: rect.height.max(0.0),
    }
}

fn resolve_axis_position(
    start: Option<f32>,
    end: Option<f32>,
    center: Option<f32>,
    size: f32,
    parent_start: f32,
    parent_size: f32,
) -> f32 {
    start
        .or_else(|| end.map(|end| end - size))
        .or_else(|| center.map(|center| center - size / 2.0))
        .unwrap_or_else(|| parent_start + (parent_size - size) / 2.0)
}

fn resolve_single_anchor(
    registry: &WidgetRegistry,
    frame: &crate::widget::Frame,
    anchor: &Anchor,
    parent_rect: LayoutRect,
    screen_width: f32,
    screen_height: f32,
    cache: &mut LayoutCache,
) -> LayoutRect {
    let (width, height) = scaled_intrinsic_size(registry, frame);
    let relative_rect = resolve_anchor_relative_rect(
        registry,
        anchor,
        (frame.parent_id, parent_rect),
        (screen_width, screen_height),
        cache,
    );
    let (target_x, target_y) = resolve_anchor_target(registry, frame, anchor, relative_rect);
    let (frame_x, frame_y) =
        frame_position_from_anchor(anchor.point, target_x, target_y, width, height);

    collapse_negative_size(LayoutRect {
        x: frame_x,
        y: frame_y,
        width,
        height,
    })
}

pub fn compute_frame_rect_cached(
    registry: &WidgetRegistry,
    id: u64,
    screen_width: f32,
    screen_height: f32,
    cache: &mut LayoutCache,
) -> CachedFrameLayout {
    if let Some(cached) = cache.claim_for_resolve(id) {
        return cached;
    }
    // The cached sentinel also marks in-progress frames: recursive lookups
    // return it above, so no separate visiting set is needed.
    // Break parent/anchor cycles. Real WoW tolerates invalid layout graphs
    // without recursing forever; the unresolved edge falls back to zero rect
    // for the recursive leg, then the outer frame result overwrites it.
    compute_frame_rect_with_sentinel(registry, id, screen_width, screen_height, cache)
}

/// Resolve a frame after its in-progress cycle sentinel is installed.
pub(crate) fn compute_frame_rect_with_sentinel(
    registry: &WidgetRegistry,
    id: u64,
    screen_width: f32,
    screen_height: f32,
    cache: &mut LayoutCache,
) -> CachedFrameLayout {
    let cycle_observations = cache.cycle_observations();
    let result = if id == crate::widget::clamp_geometry::COORDINATE_ROOT as u64
        && crate::widget::clamp_geometry::uses_retail_clamp_producers()
    {
        coordinate_root_layout(screen_width, screen_height)
    } else if let Some(frame) = registry.get(id) {
        resolve_uncached_frame_layout(registry, id, frame, screen_width, screen_height, cache)
    } else {
        missing_frame_layout()
    };
    cache.store_resolution(id, result, cycle_observations);
    result
}

fn coordinate_root_layout(screen_width: f32, screen_height: f32) -> CachedFrameLayout {
    CachedFrameLayout {
        rect: full_screen_rect(screen_width, screen_height),
        rect_valid: true,
        anchor_invalidated: false,
        eff_scale: 1.0,
    }
}

fn resolve_uncached_frame_layout(
    registry: &WidgetRegistry,
    id: u64,
    frame: &crate::widget::Frame,
    screen_width: f32,
    screen_height: f32,
    cache: &mut LayoutCache,
) -> CachedFrameLayout {
    if is_root_screen_frame(frame, id) {
        return root_frame_layout(frame, screen_width, screen_height);
    }

    let parent = resolve_parent_layout(registry, frame, screen_width, screen_height, cache);
    let anchors = constraining_anchors(
        registry,
        frame,
        parent,
        (screen_width, screen_height),
        cache,
    );
    let rect = resolve_adjusted_rect(
        registry,
        frame,
        &anchors,
        parent.rect,
        (screen_width, screen_height),
        cache,
    );
    let (rect_valid, anchor_invalidated) =
        frame_rect_status(registry, frame, id, anchors.len(), parent, cache);
    CachedFrameLayout {
        rect,
        rect_valid,
        anchor_invalidated,
        eff_scale: frame.effective_scale,
    }
}

/// The points that constrain the rect. A point whose relative has no valid rect is skipped
/// while another point resolves (clean-room requests 82 and 94). Without such a point the
/// frame has no valid rect and all points still place it.
fn constraining_anchors<'frame>(
    registry: &WidgetRegistry,
    frame: &'frame crate::widget::Frame,
    parent: CachedFrameLayout,
    (screen_width, screen_height): (f32, f32),
    cache: &mut LayoutCache,
) -> Cow<'frame, [Anchor]> {
    if frame.anchors.len() < 2 {
        return Cow::Borrowed(&frame.anchors);
    }
    let mut skipped = 0u32;
    for (index, anchor) in frame.anchors.iter().enumerate() {
        if let Some(id) = anchor.relative_to_id.map(|id| id as u64)
            && Some(id) != frame.parent_id
        {
            compute_frame_rect_cached(registry, id, screen_width, screen_height, cache);
        }
        if !frame_anchor_target_rect_status(registry, frame, anchor, parent, cache).0 {
            skipped |= 1 << index;
        }
    }
    if skipped == 0 || skipped.count_ones() as usize == frame.anchors.len() {
        return Cow::Borrowed(&frame.anchors);
    }
    let kept = frame.anchors.iter().enumerate();
    let kept = kept.filter(|(index, _)| skipped & (1 << index) == 0);
    Cow::Owned(kept.map(|(_, anchor)| anchor.clone()).collect())
}

fn resolve_adjusted_rect(
    registry: &WidgetRegistry,
    frame: &crate::widget::Frame,
    anchors: &[Anchor],
    parent_rect: LayoutRect,
    (screen_width, screen_height): (f32, f32),
    cache: &mut LayoutCache,
) -> LayoutRect {
    let base = resolve_frame_layout_rect(
        registry,
        frame,
        anchors,
        parent_rect,
        screen_width,
        screen_height,
        cache,
    );
    // Runs for every rect of a layout pass, so other widgets skip the call.
    let line_rect = if frame.widget_type == WidgetType::Line {
        resolve_line_frame_rect(frame, registry, screen_width, screen_height, cache)
    } else {
        None
    };
    let mut rect = line_rect.unwrap_or(base);
    maybe_clamp_frame_rect(frame, &mut rect, screen_width, screen_height);
    rect
}

fn missing_frame_layout() -> CachedFrameLayout {
    CachedFrameLayout {
        rect: LayoutRect::default(),
        rect_valid: false,
        anchor_invalidated: true,
        eff_scale: 1.0,
    }
}

fn root_frame_layout(
    frame: &crate::widget::Frame,
    screen_width: f32,
    screen_height: f32,
) -> CachedFrameLayout {
    CachedFrameLayout {
        rect: full_screen_rect(screen_width, screen_height),
        rect_valid: true,
        anchor_invalidated: false,
        eff_scale: frame.effective_scale,
    }
}

fn cached_target_rect_status(
    registry: &WidgetRegistry,
    target_id: u64,
    cache: &LayoutCache,
) -> (bool, bool) {
    let Some(target) = cache.get(target_id) else {
        return (false, false);
    };
    resolved_target_rect_status(registry, target_id, target)
}

fn resolved_target_rect_status(
    registry: &WidgetRegistry,
    target_id: u64,
    target: CachedFrameLayout,
) -> (bool, bool) {
    let anchor_invalidated = target.anchor_invalidated && registry.is_rect_dirty(target_id);
    (target.rect_valid && !anchor_invalidated, anchor_invalidated)
}

fn frame_rect_status(
    registry: &WidgetRegistry,
    frame: &crate::widget::Frame,
    id: u64,
    constraining_count: usize,
    parent: CachedFrameLayout,
    cache: &LayoutCache,
) -> (bool, bool) {
    let has_layout_anchor = frame_has_layout_anchor(registry, frame, id)
        || layout_slider_thumb::has_sized_slider_thumb_binding(registry, frame);
    if !has_layout_anchor {
        return (false, false);
    }

    let (has_geometry_source, targets_valid, anchor_invalidated) =
        read_frame_anchor_target_status(registry, frame, parent, cache);
    let has_position = !has_single_anchor_without_size(frame, constraining_count);
    let rect_valid = has_geometry_source && targets_valid && has_position;
    (rect_valid, anchor_invalidated)
}

fn read_frame_anchor_target_status(
    registry: &WidgetRegistry,
    frame: &crate::widget::Frame,
    parent: CachedFrameLayout,
    cache: &LayoutCache,
) -> (bool, bool, bool) {
    if frame.anchors.is_empty() {
        if let Some(targets) = line_anchor_targets(frame) {
            return line_target_status(registry, frame, targets, parent, cache);
        }
        let Some(parent_id) = frame.parent_id else {
            return (false, true, false);
        };
        let (valid, invalidated) = resolved_target_rect_status(registry, parent_id, parent);
        return (true, valid, invalidated);
    }
    // One point with a valid relative is enough; `constraining_anchors` drops the others.
    let mut targets_valid = false;
    let mut anchor_invalidated = false;
    for anchor in &frame.anchors {
        let (target_valid, target_invalidated) =
            frame_anchor_target_rect_status(registry, frame, anchor, parent, cache);
        targets_valid |= target_valid;
        anchor_invalidated |= target_invalidated;
    }
    (true, targets_valid, anchor_invalidated)
}

fn frame_anchor_target_rect_status(
    registry: &WidgetRegistry,
    frame: &crate::widget::Frame,
    anchor: &Anchor,
    parent: CachedFrameLayout,
    cache: &LayoutCache,
) -> (bool, bool) {
    let target_id = anchor
        .relative_to_id
        .map(|target_id| target_id as u64)
        .or(frame.parent_id);
    let Some(target_id) = target_id else {
        return (true, false);
    };
    target_rect_status(registry, frame, target_id, parent, cache)
}

/// The status of a line without `SetPoint`: it depends on its two targets.
fn line_target_status(
    registry: &WidgetRegistry,
    frame: &crate::widget::Frame,
    targets: [u64; 2],
    parent: CachedFrameLayout,
    cache: &LayoutCache,
) -> (bool, bool, bool) {
    let [start, end] =
        targets.map(|target_id| target_rect_status(registry, frame, target_id, parent, cache));
    (true, start.0 && end.0, start.1 || end.1)
}

fn target_rect_status(
    registry: &WidgetRegistry,
    frame: &crate::widget::Frame,
    target_id: u64,
    parent: CachedFrameLayout,
    cache: &LayoutCache,
) -> (bool, bool) {
    if Some(target_id) == frame.parent_id {
        return resolved_target_rect_status(registry, target_id, parent);
    }
    cached_target_rect_status(registry, target_id, cache)
}

/// One point gives a rect only with a size in both dimensions (answer 219). A
/// FontString has the minimum extent. See `keeps_rect_with_one_dimension`.
fn has_single_anchor_without_size(frame: &crate::widget::Frame, anchor_count: usize) -> bool {
    if frame.widget_type == WidgetType::FontString || anchor_count != 1 {
        return false;
    }
    let no_width = frame.width == 0.0;
    let no_height = lacks_height(frame);
    if keeps_rect_with_one_dimension(frame) {
        no_width && no_height
    } else {
        no_width || no_height
    }
}

/// A multi-line EditBox writes its own height from its text (clean-room 220 b).
fn lacks_height(frame: &crate::widget::Frame) -> bool {
    let writes_height = frame.widget_type == WidgetType::EditBox && frame.editbox_multi_line;
    frame.height == 0.0
        && intrinsic_layout_height(frame) <= 0.0
        && !frame.fits_simple_html_contents()
        && !writes_height
}

/// Whether one dimension is enough: for a texture with an image or a color,
/// whose natural size is not known, and for a model, a GameTooltip and a
/// ScrollingMessageFrame, which size themselves or are not examined
/// (clean-room 220 b).
fn keeps_rect_with_one_dimension(frame: &crate::widget::Frame) -> bool {
    let sizes_itself = matches!(
        frame.widget_type,
        WidgetType::Model
            | WidgetType::ModelScene
            | WidgetType::PlayerModel
            | WidgetType::GameTooltip
    );
    sizes_itself
        || has_texture_content(frame)
        || frame.object_type_name.as_deref() == Some("ScrollingMessageFrame")
}

fn has_texture_content(frame: &crate::widget::Frame) -> bool {
    frame.texture.is_some()
        || frame.texture_file_data_id.is_some()
        || frame.atlas.is_some()
        || frame.color_texture.is_some()
}

fn is_root_screen_frame(frame: &crate::widget::Frame, id: u64) -> bool {
    (frame.parent_id.is_none() && id == 1) || frame.name.as_deref() == Some("UIParent")
}

fn full_screen_rect(screen_width: f32, screen_height: f32) -> LayoutRect {
    LayoutRect {
        x: 0.0,
        y: 0.0,
        width: screen_width,
        height: screen_height,
    }
}

fn resolve_parent_layout(
    registry: &WidgetRegistry,
    frame: &crate::widget::Frame,
    screen_width: f32,
    screen_height: f32,
    cache: &mut LayoutCache,
) -> CachedFrameLayout {
    frame.parent_id.map_or_else(
        || coordinate_root_layout(screen_width, screen_height),
        |id| compute_frame_rect_cached(registry, id, screen_width, screen_height, cache),
    )
}

fn resolve_frame_layout_rect(
    registry: &WidgetRegistry,
    frame: &crate::widget::Frame,
    anchors: &[Anchor],
    parent_rect: LayoutRect,
    screen_width: f32,
    screen_height: f32,
    cache: &mut LayoutCache,
) -> LayoutRect {
    match anchors.len() {
        0 => anchorless_rect(registry, frame, parent_rect),
        1 => resolve_single_anchor(
            registry,
            frame,
            &anchors[0],
            parent_rect,
            screen_width,
            screen_height,
            cache,
        ),
        _ => resolve_multiple_anchors(
            registry,
            frame,
            anchors,
            parent_rect,
            screen_width,
            screen_height,
            cache,
        ),
    }
}

fn resolve_multiple_anchors(
    registry: &WidgetRegistry,
    frame: &crate::widget::Frame,
    anchors: &[Anchor],
    parent_rect: LayoutRect,
    screen_width: f32,
    screen_height: f32,
    cache: &mut LayoutCache,
) -> LayoutRect {
    if let Some(rect) = resolve_parent_opposite_corners(registry, frame, anchors, parent_rect) {
        return rect;
    }
    let edges = resolve_multi_anchor_edges(
        registry,
        frame,
        anchors,
        parent_rect,
        screen_width,
        screen_height,
        cache,
    );
    compute_rect_from_edges(registry, edges, frame, parent_rect)
}

/// Two opposite corners constrain both dimensions regardless of explicit size.
fn resolve_parent_opposite_corners(
    registry: &WidgetRegistry,
    frame: &crate::widget::Frame,
    anchors: &[Anchor],
    parent_rect: LayoutRect,
) -> Option<LayoutRect> {
    use AnchorPoint::{BottomRight, TopLeft};
    let [first, second] = anchors else {
        return None;
    };
    let uses_parent = |anchor: &Anchor| {
        anchor
            .relative_to_id
            .is_none_or(|id| Some(id as u64) == frame.parent_id)
    };
    if !uses_parent(first) || !uses_parent(second) {
        return None;
    }
    let (top_left, bottom_right) = match (first.point, second.point) {
        (TopLeft, BottomRight) => (first, second),
        (BottomRight, TopLeft) => (second, first),
        _ => return None,
    };
    let top_left = resolve_anchor_target(registry, frame, top_left, parent_rect);
    let bottom_right = resolve_anchor_target(registry, frame, bottom_right, parent_rect);
    Some(rect_from_opposite_corners(top_left, bottom_right))
}

fn rect_from_opposite_corners(top_left: (f32, f32), bottom_right: (f32, f32)) -> LayoutRect {
    let (left, right) = ordered_coordinates(top_left.0, bottom_right.0);
    let (top, bottom) = ordered_coordinates(top_left.1, bottom_right.1);
    LayoutRect {
        x: left,
        y: top,
        width: right - left,
        height: bottom - top,
    }
}

fn ordered_coordinates(start: f32, end: f32) -> (f32, f32) {
    if start > end {
        (end, start)
    } else {
        (start, end)
    }
}

fn anchorless_rect(
    registry: &WidgetRegistry,
    frame: &crate::widget::Frame,
    parent_rect: LayoutRect,
) -> LayoutRect {
    if let Some(rect) = layout_slider_thumb::slider_thumb_rect(registry, frame, parent_rect) {
        return rect;
    }
    let (width, height) = scaled_intrinsic_size(registry, frame);
    if width == 0.0 && height == 0.0 && is_statusbar_bar_child(registry, frame) {
        return parent_rect;
    }
    LayoutRect {
        x: parent_rect.x,
        y: parent_rect.y,
        width,
        height,
    }
}

fn is_statusbar_bar_child(registry: &WidgetRegistry, frame: &crate::widget::Frame) -> bool {
    let Some(parent_id) = frame.parent_id else {
        return false;
    };
    let Some(parent) = registry.get(parent_id) else {
        return false;
    };
    parent.statusbar_bar_id == Some(frame.id)
}

fn maybe_clamp_frame_rect(
    frame: &crate::widget::Frame,
    rect: &mut LayoutRect,
    screen_width: f32,
    screen_height: f32,
) {
    if should_clamp_frame_to_screen(frame) && rect.width > 0.0 && rect.height > 0.0 {
        clamp_rect_to_screen(
            rect,
            screen_width,
            screen_height,
            frame.clamp_rect_insets,
            frame.effective_scale,
        );
    }
}

fn should_clamp_frame_to_screen(frame: &crate::widget::Frame) -> bool {
    frame.effective_screen_clamp()
}

pub fn compute_frame_rect(
    registry: &WidgetRegistry,
    id: u64,
    screen_width: f32,
    screen_height: f32,
) -> LayoutRect {
    let mut cache = LayoutCache::default();
    compute_frame_rect_cached(registry, id, screen_width, screen_height, &mut cache).rect
}

fn clamp_rect_to_screen(
    rect: &mut LayoutRect,
    screen_w: f32,
    screen_h: f32,
    (left, right, top, bottom): (f32, f32, f32, f32),
    effective_scale: f32,
) {
    use crate::widget::clamp_geometry::{inset_to_public, uses_retail_clamp_producers};

    let [left, right, top, bottom] = [left, right, top, bottom].map(inset_to_public);
    let left_edge = -left * effective_scale;
    let right_edge = screen_w - right * effective_scale;
    let top_edge = top * effective_scale;
    let bottom_edge = screen_h + bottom * effective_scale;

    if uses_retail_clamp_producers() {
        retail_clamp_rect(rect, left_edge, right_edge, top_edge, bottom_edge);
    } else {
        legacy_clamp_horizontal(rect, screen_w, left_edge, right_edge);
        legacy_clamp_vertical(rect, screen_h, top_edge, bottom_edge);
    }
}

fn retail_clamp_rect(rect: &mut LayoutRect, left: f32, right: f32, top: f32, bottom: f32) {
    // Y grows downward, so the native bottom correction moves y up
    // and the top correction moves y down.
    if rect.x < left {
        rect.x = left;
    }
    if rect.y + rect.height > bottom {
        rect.y = bottom - rect.height;
    }
    if rect.x + rect.width > right {
        rect.x = right - rect.width;
    }
    if rect.y < top {
        rect.y = top;
    }
}

fn legacy_clamp_horizontal(rect: &mut LayoutRect, width: f32, left: f32, right: f32) {
    if rect.width >= width {
        rect.x = 0.0;
    } else {
        if rect.x < left {
            rect.x = left;
        }
        if rect.x + rect.width > right {
            rect.x = right - rect.width;
        }
    }
}

fn legacy_clamp_vertical(rect: &mut LayoutRect, height: f32, top: f32, bottom: f32) {
    if rect.height >= height {
        rect.y = 0.0;
    } else {
        // Native checks the bottom boundary before the top boundary.
        if rect.y + rect.height > bottom {
            rect.y = bottom - rect.height;
        }
        if rect.y < top {
            rect.y = top;
        }
    }
}

pub fn anchor_position(point: AnchorPoint, x: f32, y: f32, w: f32, h: f32) -> (f32, f32) {
    match point {
        AnchorPoint::TopLeft => (x, y),
        AnchorPoint::Top => (x + w / 2.0, y),
        AnchorPoint::TopRight => (x + w, y),
        AnchorPoint::Left => (x, y + h / 2.0),
        AnchorPoint::Center => (x + w / 2.0, y + h / 2.0),
        AnchorPoint::Right => (x + w, y + h / 2.0),
        AnchorPoint::BottomLeft => (x, y + h),
        AnchorPoint::Bottom => (x + w / 2.0, y + h),
        AnchorPoint::BottomRight => (x + w, y + h),
    }
}

pub fn frame_position_from_anchor(
    point: AnchorPoint,
    anchor_x: f32,
    anchor_y: f32,
    w: f32,
    h: f32,
) -> (f32, f32) {
    match point {
        AnchorPoint::TopLeft => (anchor_x, anchor_y),
        AnchorPoint::Top => (anchor_x - w / 2.0, anchor_y),
        AnchorPoint::TopRight => (anchor_x - w, anchor_y),
        AnchorPoint::Left => (anchor_x, anchor_y - h / 2.0),
        AnchorPoint::Center => (anchor_x - w / 2.0, anchor_y - h / 2.0),
        AnchorPoint::Right => (anchor_x - w, anchor_y - h / 2.0),
        AnchorPoint::BottomLeft => (anchor_x, anchor_y - h),
        AnchorPoint::Bottom => (anchor_x - w / 2.0, anchor_y - h),
        AnchorPoint::BottomRight => (anchor_x - w, anchor_y - h),
    }
}

#[cfg(test)]
#[path = "layout_tests.rs"]
mod tests;
