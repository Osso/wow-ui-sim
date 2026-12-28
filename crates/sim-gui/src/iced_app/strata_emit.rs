//! Strata-level quad emission for headless and screenshot paths.

use iced::{Point, Rectangle, Size};
use rustc_hash::FxHashSet;

use wow_ui_sim::render::QuadBatch;
use wow_ui_sim::render::font::WowFontSystem;
use wow_ui_sim::render::glyph::GlyphAtlas;
use wow_ui_sim::render::texture::UI_SCALE;
use wow_ui_sim::widget::WidgetRegistry;
use wow_ui_sim::widget::WidgetType;

use super::frame_collect::{CollectedFrames, collect_subtree_ids};
use super::hit_area::hit_grid_rect;
use super::quad_builders::{
    FrameQuadEmit, animate_region_quads, build_texture_quads, draws_deformed,
    emit_button_highlight, emit_frame_quads, region_transform, transformed_bounds,
};
use super::quad_builders_line::drawn_line_ends;
use super::statusbar::collect_statusbar_fills;
use super::tooltip::TooltipRenderData;

pub type MessageFrameMap =
    std::collections::HashMap<u64, wow_ui_sim::lua_api::message_frame::MessageFrameData>;
pub type TooltipDataMap = std::collections::HashMap<u64, TooltipRenderData>;
pub type QuestBlobMap = std::collections::HashMap<u64, wow_ui_sim::lua_api::state::QuestBlobState>;

fn uses_parent_alpha_fallback(frame: &wow_ui_sim::widget::Frame) -> bool {
    matches!(
        frame.parent_key.as_deref(),
        Some("NormalTexture" | "PushedTexture" | "HighlightTexture" | "DisabledTexture")
    )
}

fn chain_effective_alpha_from(
    start_id: Option<u64>,
    registry: &wow_ui_sim::widget::WidgetRegistry,
) -> f32 {
    let Some(mut current_id) = start_id else {
        return 1.0;
    };
    let mut alpha = 1.0;
    loop {
        let Some(frame) = registry.get(current_id) else {
            return 0.0;
        };
        if !frame.is_displayed() {
            return 0.0;
        }
        alpha *= frame.alpha;
        let Some(parent_id) = frame.parent_id else {
            return alpha;
        };
        current_id = parent_id;
    }
}

/// Emit quads for a single strata bucket (used by headless/screenshot paths).
///
/// Reads rect and effective_alpha fresh from the registry for each frame.
/// Button state textures use parent's effective_alpha as fallback.
pub(super) fn emit_single_strata(
    batch: &mut QuadBatch,
    text_ctx: &mut Option<(&mut WowFontSystem, &mut GlyphAtlas)>,
    params: SingleStrataEmit<'_>,
) {
    let render_list = build_render_list(params.bucket, params.registry, params.screen_size);
    let statusbar_fills = collect_statusbar_fills(&render_list, params.registry);

    for entry in &render_list {
        emit_render_list_entry(batch, text_ctx, &statusbar_fills, params, *entry);
    }
}

fn emit_render_list_entry(
    batch: &mut QuadBatch,
    text_ctx: &mut Option<(&mut WowFontSystem, &mut GlyphAtlas)>,
    statusbar_fills: &std::collections::HashMap<u64, super::statusbar::StatusBarFill>,
    params: SingleStrataEmit<'_>,
    entry: (
        u64,
        wow_ui_sim::LayoutRect,
        Option<wow_ui_sim::LayoutRect>,
        f32,
    ),
) {
    let (id, rect, clip_rect, eff_alpha) = entry;
    let Some(frame) = render_list_frame(params, id, rect, eff_alpha) else {
        return;
    };
    let bounds = layout_rect_to_screen_rect(rect);
    emit_frame_quads(
        batch,
        text_ctx,
        FrameQuadEmit {
            id,
            widget: frame,
            bounds,
            clip_bounds: clip_rect.map(layout_rect_to_screen_rect),
            bar_fill: statusbar_fills.get(&id),
            pressed_frame: params.pressed_frame,
            hovered_frame: params.hovered_frame,
            message_frames: params.message_frames,
            tooltip_data: params.tooltip_data,
            quest_blobs: params.quest_blobs,
            registry: params.registry,
            elapsed_secs: params.elapsed_secs,
            eff_alpha,
        },
    );
}

fn render_list_frame(
    params: SingleStrataEmit<'_>,
    id: u64,
    rect: wow_ui_sim::LayoutRect,
    eff_alpha: f32,
) -> Option<&wow_ui_sim::widget::Frame> {
    let frame = params.registry.get(id)?;
    if super::button_vis::should_skip_frame(
        frame,
        id,
        eff_alpha,
        params.visible_ids,
        params.registry,
        params.pressed_frame,
        params.hovered_frame,
    ) {
        return None;
    }
    renderable_frame_with_bounds(frame, rect)
}

fn renderable_frame_with_bounds(
    frame: &wow_ui_sim::widget::Frame,
    rect: wow_ui_sim::LayoutRect,
) -> Option<&wow_ui_sim::widget::Frame> {
    let is_fontstring = matches!(
        frame.widget_type,
        WidgetType::FontString | WidgetType::SimpleHTML
    );
    let is_line = matches!(frame.widget_type, WidgetType::Line);
    let has_height = rect.height > 0.0 || is_line;
    let has_width = rect.width > 0.0 || is_fontstring || is_line;
    (has_height && has_width).then_some(frame)
}

#[derive(Clone, Copy)]
pub(super) struct SingleStrataEmit<'a> {
    bucket: &'a [u64],
    registry: &'a wow_ui_sim::widget::WidgetRegistry,
    visible_ids: &'a Option<FxHashSet<u64>>,
    screen_size: (f32, f32),
    pressed_frame: Option<u64>,
    hovered_frame: Option<u64>,
    message_frames: Option<&'a MessageFrameMap>,
    tooltip_data: Option<&'a TooltipDataMap>,
    quest_blobs: Option<&'a QuestBlobMap>,
    elapsed_secs: f64,
}

/// Id, rect, clip rect and effective alpha.
pub(super) type RenderListEntry = (
    u64,
    wow_ui_sim::LayoutRect,
    Option<wow_ui_sim::LayoutRect>,
    f32,
);

/// Build the render list: visible frames with resolved rects and effective alpha.
pub(super) fn build_render_list(
    bucket: &[u64],
    registry: &wow_ui_sim::widget::WidgetRegistry,
    screen_size: (f32, f32),
) -> Vec<RenderListEntry> {
    let mut list = Vec::new();
    let mut offsets = wow_ui_sim::layout::ScrollOffsetCache::default();
    for &id in bucket {
        let Some(f) = rect_owner(registry, id) else {
            continue;
        };
        if !has_renderable_rect(registry, f, f.id) {
            continue;
        }
        let rect = render_rect_for_frame(f, registry, f.id, screen_size, &mut offsets);
        let clip_rect = resolve_clip_rect(id, registry, &mut offsets);
        let eff_alpha = resolve_eff_alpha(f, registry);
        if eff_alpha <= 0.0 {
            continue;
        }
        if clip_hides_frame(registry, f, rect, clip_rect) {
            continue;
        }
        list.push((id, rect, clip_rect, eff_alpha));
    }
    list
}

/// The frame whose rect and alpha `id` is drawn with: a Cooldown part is drawn
/// where its Cooldown is.
fn rect_owner(
    registry: &wow_ui_sim::widget::WidgetRegistry,
    id: u64,
) -> Option<&wow_ui_sim::widget::Frame> {
    let frame = registry.get(id)?;
    let owner = registry.cooldown_part(frame).map(|(cooldown, _)| cooldown);
    Some(owner.unwrap_or(frame))
}

/// Lines, deformed textures and animated regions can reach a clip that their
/// layout rect misses. A line is culled by the corners it is drawn with.
fn clip_hides_frame(
    registry: &wow_ui_sim::widget::WidgetRegistry,
    frame: &wow_ui_sim::widget::Frame,
    rect: wow_ui_sim::LayoutRect,
    clip_rect: Option<wow_ui_sim::LayoutRect>,
) -> bool {
    let Some(clip) = clip_rect.filter(|_| !registry.is_region_animated(frame.id)) else {
        return false;
    };
    if matches!(frame.widget_type, WidgetType::Line) {
        return super::quad_builders_line::drawn_line_bounds(frame, registry)
            .is_none_or(|drawn| intersect_rects(drawn, clip).is_none());
    }
    intersect_rects(rect, clip).is_none() && !super::quad_builders::needs_triangle_clip(frame)
}

fn render_rect_for_frame(
    frame: &wow_ui_sim::widget::Frame,
    registry: &wow_ui_sim::widget::WidgetRegistry,
    id: u64,
    screen_size: (f32, f32),
    offsets: &mut wow_ui_sim::layout::ScrollOffsetCache,
) -> wow_ui_sim::LayoutRect {
    let rect = if matches!(frame.widget_type, WidgetType::Line) {
        line_endpoint_bounds(frame, registry)
    } else {
        None
    }
    .unwrap_or_else(|| {
        frame.layout_rect.unwrap_or_else(|| {
            wow_ui_sim::layout::compute_frame_rect(registry, id, screen_size.0, screen_size.1)
        })
    });
    offsets.apply(registry, id, rect)
}

fn line_endpoint_bounds(
    frame: &wow_ui_sim::widget::Frame,
    registry: &wow_ui_sim::widget::WidgetRegistry,
) -> Option<wow_ui_sim::LayoutRect> {
    let (start, end, _) = drawn_line_ends(frame, registry)?;
    let min_x = start.0.min(end.0);
    let min_y = start.1.min(end.1);
    let max_x = start.0.max(end.0);
    let max_y = start.1.max(end.1);
    Some(wow_ui_sim::LayoutRect {
        x: min_x,
        y: min_y,
        width: (max_x - min_x).max(1.0),
        height: (max_y - min_y).max(1.0),
    })
}

/// A region is drawn when its own rect and the rects it depends on are placed.
fn has_renderable_rect(
    registry: &wow_ui_sim::widget::WidgetRegistry,
    frame: &wow_ui_sim::widget::Frame,
    id: u64,
) -> bool {
    has_own_renderable_rect(registry, frame, id)
        && (has_renderable_parent_chain(registry, frame) || has_placed_targets(registry, frame))
}

fn has_renderable_parent_chain(
    registry: &wow_ui_sim::widget::WidgetRegistry,
    frame: &wow_ui_sim::widget::Frame,
) -> bool {
    let mut current = frame.parent_id;
    while let Some(parent_id) = current {
        let Some(parent) = registry.get(parent_id) else {
            return false;
        };
        if !has_own_renderable_rect(registry, parent, parent_id) {
            return false;
        }
        current = parent.parent_id;
    }
    true
}

fn has_own_renderable_rect(
    registry: &wow_ui_sim::widget::WidgetRegistry,
    frame: &wow_ui_sim::widget::Frame,
    id: u64,
) -> bool {
    wow_ui_sim::layout::resolved_slider_thumb_rect(registry, frame).is_some()
        || !frame.anchors.is_empty()
        || wow_ui_sim::layout::line_anchor_targets(frame).is_some()
        || frame.name.as_deref() == Some("UIParent")
        || id == 1
        || is_statusbar_bar_child(registry, frame)
}

/// Below an ancestor without a rect, the anchor targets decide: each target,
/// the parent too, must be placed, and then what that target depends on. So a
/// NineSlice on an inactive flyout is not drawn: its anchors end at the flyout.
/// Targets that lead only to each other reach no placed parent chain.
fn has_placed_targets(
    registry: &wow_ui_sim::widget::WidgetRegistry,
    frame: &wow_ui_sim::widget::Frame,
) -> bool {
    let mut targets = Vec::new();
    add_anchor_targets(&mut targets, frame);
    let mut reached_placed_chain = false;
    let mut next = 0;
    while let Some(&id) = targets.get(next) {
        next += 1;
        let Some(target) = registry.get(id) else {
            return false;
        };
        if !has_own_renderable_rect(registry, target, id) {
            return false;
        }
        if has_renderable_parent_chain(registry, target) {
            reached_placed_chain = true;
        } else if !add_anchor_targets(&mut targets, target) {
            return false;
        }
    }
    reached_placed_chain
}

/// Add the anchor targets of `frame` that are not in the list yet. Returns
/// whether it has a target. An anchor without a target is on the parent.
fn add_anchor_targets(targets: &mut Vec<u64>, frame: &wow_ui_sim::widget::Frame) -> bool {
    let of_line = wow_ui_sim::layout::line_anchor_targets(frame);
    let of_anchors = frame.anchors.iter().filter_map(|anchor| {
        let target = anchor.relative_to_id.map(|target| target as u64);
        target.or(frame.parent_id)
    });
    let mut found = false;
    for target in of_line.into_iter().flatten().chain(of_anchors) {
        found = true;
        if !targets.contains(&target) {
            targets.push(target);
        }
    }
    found
}

fn is_statusbar_bar_child(
    registry: &wow_ui_sim::widget::WidgetRegistry,
    frame: &wow_ui_sim::widget::Frame,
) -> bool {
    let Some(parent_id) = frame.parent_id else {
        return false;
    };
    registry
        .get(parent_id)
        .is_some_and(|parent| parent.statusbar_bar_id == Some(frame.id))
}

/// Resolve alpha for render-list culling and dirty-strata pruning.
pub(super) fn resolve_eff_alpha(
    f: &wow_ui_sim::widget::Frame,
    registry: &wow_ui_sim::widget::WidgetRegistry,
) -> f32 {
    if f.widget_type == WidgetType::Texture && f.gradient.is_some() {
        return super::quad_builders::texture_render_alpha(f, registry, f.alpha);
    }
    if f.alpha > 0.0 && uses_parent_alpha_fallback(f) {
        return chain_effective_alpha_from(f.parent_id, registry) * f.alpha;
    }
    chain_effective_alpha_from(Some(f.id), registry)
}

fn resolve_clip_rect(
    id: u64,
    registry: &wow_ui_sim::widget::WidgetRegistry,
    offsets: &mut wow_ui_sim::layout::ScrollOffsetCache,
) -> Option<wow_ui_sim::LayoutRect> {
    let mut current_id = id;
    let mut clip_rect: Option<wow_ui_sim::LayoutRect> = None;
    while let Some(parent_id) = registry.get(current_id).and_then(|f| f.parent_id) {
        let Some(parent) = registry.get(parent_id) else {
            break;
        };
        if let Some(parent_rect) = child_clip_rect(registry, parent, current_id, offsets) {
            let parent_rect = drawn_clip_rect(registry, parent_id, parent_rect);
            clip_rect = Some(match clip_rect {
                // An empty intersection is an empty clip, not absence of clipping.
                Some(existing) => intersect_rects(existing, parent_rect).unwrap_or_default(),
                None => parent_rect,
            });
        }
        current_id = parent_id;
    }
    clip_rect
}

/// The area `parent` leaves of its child for draw and mouse, None when it does not
/// clip it. A clipping frame without a valid rect leaves nothing, also of a child
/// that is placed on another frame.
///
/// INFERRED: a ScrollFrame does the same to its scroll child.
pub(in crate::iced_app) fn child_clip_rect(
    registry: &wow_ui_sim::widget::WidgetRegistry,
    parent: &wow_ui_sim::widget::Frame,
    child_id: u64,
    offsets: &mut wow_ui_sim::layout::ScrollOffsetCache,
) -> Option<wow_ui_sim::LayoutRect> {
    let clips_scroll_child = matches!(parent.widget_type, WidgetType::ScrollFrame)
        && parent.scroll_child_id == Some(child_id);
    if !parent.clips_children && !clips_scroll_child {
        return None;
    }
    let rect = parent.placed_rect();
    Some(rect.map_or_else(Default::default, |rect| {
        offsets.apply(registry, parent.id, rect)
    }))
}

/// The area a clipping frame clips to while an animation changes it: the
/// upright rect around the frame as drawn.
///
/// UNKNOWN: whether the native clip follows the drawn frame; here it does.
fn drawn_clip_rect(
    registry: &wow_ui_sim::widget::WidgetRegistry,
    id: u64,
    rect: wow_ui_sim::LayoutRect,
) -> wow_ui_sim::LayoutRect {
    let bounds = layout_rect_to_screen_rect(rect);
    let Some(map) = region_transform(registry, id, bounds) else {
        return rect;
    };
    let drawn = transformed_bounds(&map, bounds);
    wow_ui_sim::LayoutRect {
        x: drawn.x / UI_SCALE,
        y: drawn.y / UI_SCALE,
        width: drawn.width / UI_SCALE,
        height: drawn.height / UI_SCALE,
    }
}

fn intersect_rects(
    a: wow_ui_sim::LayoutRect,
    b: wow_ui_sim::LayoutRect,
) -> Option<wow_ui_sim::LayoutRect> {
    let left = a.x.max(b.x);
    let top = a.y.max(b.y);
    let right = (a.x + a.width).min(b.x + b.width);
    let bottom = (a.y + a.height).min(b.y + b.height);
    (right > left && bottom > top).then_some(wow_ui_sim::LayoutRect {
        x: left,
        y: top,
        width: right - left,
        height: bottom - top,
    })
}

fn layout_rect_to_screen_rect(rect: wow_ui_sim::LayoutRect) -> Rectangle {
    Rectangle::new(
        Point::new(rect.x * UI_SCALE, rect.y * UI_SCALE),
        Size::new(rect.width * UI_SCALE, rect.height * UI_SCALE),
    )
}

pub struct RegistryQuadBatchParams<'a, 'font> {
    pub registry: &'a WidgetRegistry,
    pub screen_size: (f32, f32),
    pub root_name: Option<&'a str>,
    pub pressed_frame: Option<u64>,
    pub hovered_frame: Option<u64>,
    pub text_ctx: Option<(&'font mut WowFontSystem, &'font mut GlyphAtlas)>,
    pub message_frames: Option<&'a MessageFrameMap>,
    pub tooltip_data: Option<&'a TooltipDataMap>,
    pub quest_blobs: Option<&'a QuestBlobMap>,
    pub strata_buckets: &'a [Vec<u64>],
}

impl<'a, 'font> RegistryQuadBatchParams<'a, 'font> {
    pub fn new(
        registry: &'a WidgetRegistry,
        screen_size: (f32, f32),
        strata_buckets: &'a [Vec<u64>],
    ) -> Self {
        Self {
            registry,
            screen_size,
            root_name: None,
            pressed_frame: None,
            hovered_frame: None,
            text_ctx: None,
            message_frames: None,
            tooltip_data: None,
            quest_blobs: None,
            strata_buckets,
        }
    }

    pub fn root_name(mut self, root_name: Option<&'a str>) -> Self {
        self.root_name = root_name;
        self
    }

    pub fn pressed_frame(mut self, pressed_frame: Option<u64>) -> Self {
        self.pressed_frame = pressed_frame;
        self
    }

    pub fn hovered_frame(mut self, hovered_frame: Option<u64>) -> Self {
        self.hovered_frame = hovered_frame;
        self
    }

    pub fn text_ctx(
        mut self,
        text_ctx: Option<(&'font mut WowFontSystem, &'font mut GlyphAtlas)>,
    ) -> Self {
        self.text_ctx = text_ctx;
        self
    }

    pub fn message_frames(mut self, message_frames: Option<&'a MessageFrameMap>) -> Self {
        self.message_frames = message_frames;
        self
    }

    pub fn tooltip_data(mut self, tooltip_data: Option<&'a TooltipDataMap>) -> Self {
        self.tooltip_data = tooltip_data;
        self
    }

    pub fn quest_blobs(mut self, quest_blobs: Option<&'a QuestBlobMap>) -> Self {
        self.quest_blobs = quest_blobs;
        self
    }
}

/// Build a QuadBatch from a WidgetRegistry without needing an App instance.
pub fn build_quad_batch_for_registry(params: RegistryQuadBatchParams<'_, '_>) -> QuadBatch {
    build_quad_batch_for_registry_with_quest_blobs(params)
}

pub fn build_quad_batch_for_registry_with_quest_blobs(
    mut params: RegistryQuadBatchParams<'_, '_>,
) -> QuadBatch {
    let mut batch = build_background_batch(params.screen_size);
    let visible_ids = params
        .root_name
        .map(|name| collect_subtree_ids(params.registry, name));
    emit_cached_strata(&mut batch, &mut params, &visible_ids);
    append_hover_highlight(&mut batch, &params, &visible_ids);
    batch
}

/// Scale hittable layout rects to screen coordinates, applying hit rect insets.
pub fn build_hittable_rects(
    collected: &CollectedFrames,
    registry: &wow_ui_sim::widget::WidgetRegistry,
) -> Vec<(u64, Rectangle, super::frame_collect::HitOrderKey)> {
    let mut offsets = wow_ui_sim::layout::ScrollOffsetCache::default();
    collected
        .hittable
        .iter()
        .filter_map(|&(id, key, rect)| {
            hit_grid_rect(registry, id, rect, &mut offsets).map(|rect| (id, rect, key))
        })
        .collect()
}

fn build_background_batch(screen_size: (f32, f32)) -> QuadBatch {
    let mut batch = QuadBatch::with_capacity(1000);
    let size = Size::new(screen_size.0, screen_size.1);

    batch.push_tiled_path(
        Rectangle::new(Point::ORIGIN, size),
        256.0,
        256.0,
        "framegeneral/ui-background-marble",
        [0.55, 0.55, 0.55, 1.0],
    );

    batch
}

fn emit_cached_strata(
    batch: &mut QuadBatch,
    params: &mut RegistryQuadBatchParams<'_, '_>,
    visible_ids: &Option<FxHashSet<u64>>,
) {
    for bucket in params.strata_buckets {
        emit_single_strata(
            batch,
            &mut params.text_ctx,
            SingleStrataEmit {
                bucket,
                registry: params.registry,
                visible_ids,
                screen_size: params.screen_size,
                pressed_frame: params.pressed_frame,
                hovered_frame: params.hovered_frame,
                message_frames: params.message_frames,
                tooltip_data: params.tooltip_data,
                quest_blobs: params.quest_blobs,
                elapsed_secs: 0.0,
            },
        );
    }
}

fn append_hover_highlight(
    batch: &mut QuadBatch,
    params: &RegistryQuadBatchParams<'_, '_>,
    visible_ids: &Option<FxHashSet<u64>>,
) {
    let hovered_id = params
        .hovered_frame
        .filter(|id| visible_ids.as_ref().is_none_or(|ids| ids.contains(id)));
    let Some(frame) = hovered_id.and_then(|id| params.registry.get(id)) else {
        return;
    };
    if !matches!(
        frame.widget_type,
        WidgetType::Button | WidgetType::CheckButton
    ) {
        return;
    }
    if !super::button_vis::should_append_hover_highlight(params.registry, frame) {
        return;
    }

    append_hover_highlight_from_frame(batch, params.registry, frame);
}

fn append_hover_highlight_from_frame(
    batch: &mut QuadBatch,
    registry: &WidgetRegistry,
    frame: &wow_ui_sim::widget::Frame,
) {
    if !frame.children_keys.contains_key("HighlightTexture") {
        if let Some(rect) = frame.layout_rect {
            let rect = wow_ui_sim::layout::apply_scroll_offsets(registry, frame.id, rect);
            let before = batch.vertices.len();
            emit_button_highlight(batch, layout_rect_to_screen_rect(rect), frame, frame.alpha);
            let bounds = layout_rect_to_screen_rect(rect);
            animate_region_quads(batch, registry, frame.id, bounds, before);
            clip_hover_highlight(batch, before, frame.id, bounds, registry);
        }
        return;
    }

    let Some(&highlight_id) = frame.children_keys.get("HighlightTexture") else {
        return;
    };
    let Some(highlight) = registry.get(highlight_id).filter(|region| region.visible) else {
        return;
    };
    append_texture_hover_highlight(batch, registry, highlight);
}

fn append_texture_hover_highlight(
    batch: &mut QuadBatch,
    registry: &WidgetRegistry,
    highlight: &wow_ui_sim::widget::Frame,
) {
    let highlight_id = highlight.id;
    if let Some(rect) = highlight.layout_rect {
        let rect = wow_ui_sim::layout::apply_scroll_offsets(registry, highlight_id, rect);
        let before = batch.vertices.len();
        build_texture_quads(
            batch,
            layout_rect_to_screen_rect(rect),
            highlight,
            None,
            super::quad_builders::texture_render_alpha(highlight, registry, highlight.alpha),
        );
        let bounds = layout_rect_to_screen_rect(rect);
        animate_region_quads(batch, registry, highlight_id, bounds, before);
        clip_hover_highlight(batch, before, highlight_id, bounds, registry);
    }
}

fn clip_hover_highlight(
    batch: &mut QuadBatch,
    before: usize,
    id: u64,
    bounds: iced::Rectangle,
    registry: &WidgetRegistry,
) {
    if let Some(clip) = resolve_clip_rect(id, registry, &mut Default::default()) {
        let clip = layout_rect_to_screen_rect(clip);
        let map = region_transform(registry, id, bounds);
        if registry
            .get(id)
            .is_some_and(|region| draws_deformed(region, map.as_ref()))
        {
            super::quad_builders::clip_deformed_texture(batch, before, clip);
        } else {
            super::quad_builders::clip_recent_quads(batch, before, clip);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{build_render_list, resolve_eff_alpha};
    use wow_ui_sim::widget::{AnchorPoint, Frame, WidgetRegistry, WidgetType};

    const BYTE_LAYOUT_FIXTURE: &str = r#"
        LayoutByteFixture = CreateFrame('Frame', 'LayoutByteFixture', UIParent)
        LayoutByteFixture:SetSize(400, 400)
        LayoutByteFixture:SetPoint('TOPLEFT', UIParent, 'TOPLEFT', 20, -20)
        for index = 1, 64 do
            local child = CreateFrame('Frame', nil, LayoutByteFixture)
            child:SetSize(12, 12)
            child:SetPoint('TOPLEFT', LayoutByteFixture, 'TOPLEFT', index * 3, -index * 3)
            local texture = child:CreateTexture(nil, 'ARTWORK')
            texture:SetAllPoints(child)
            texture:SetColorTexture(index / 64, 0.25, 0.75, 1)
        end
    "#;

    fn fixture_batch(
        state: &mut wow_ui_sim::lua_api::SimState,
    ) -> (Vec<Vec<u64>>, wow_ui_sim::render::QuadBatch) {
        let buckets = state.get_strata_buckets().unwrap().clone();
        let batch = super::build_quad_batch_for_registry(
            super::RegistryQuadBatchParams::new(&state.widgets, (1024.0, 768.0), &buckets)
                .root_name(Some("LayoutByteFixture")),
        );
        (buckets, batch)
    }

    fn assert_batch_bytes_match(
        before: &wow_ui_sim::render::QuadBatch,
        after: &wow_ui_sim::render::QuadBatch,
    ) {
        assert_eq!(
            bytemuck::cast_slice::<_, u8>(&before.vertices),
            bytemuck::cast_slice::<_, u8>(&after.vertices)
        );
        assert_eq!(before.indices, after.indices);
        assert_eq!(before.texture_requests.len(), after.texture_requests.len());
        for (left, right) in before.texture_requests.iter().zip(&after.texture_requests) {
            assert_eq!(left.path, right.path);
            assert_eq!(left.vertex_start, right.vertex_start);
            assert_eq!(left.vertex_count, right.vertex_count);
            assert_eq!(left.use_uv_inset, right.use_uv_inset);
        }
        assert!(before.mask_texture_requests.is_empty());
        assert!(after.mask_texture_requests.is_empty());
    }

    #[test]
    fn bulk_layout_produces_identical_strata_and_quad_bytes_to_root_recompute() {
        let env = wow_ui_sim::lua_api::WowLuaEnv::new().unwrap();
        env.set_screen_size(1024.0, 768.0);
        env.exec(BYTE_LAYOUT_FIXTURE).unwrap();
        let mut state = env.state().borrow_mut();
        let ids: Vec<_> = state.widgets.iter_ids().collect();
        for id in ids {
            state.widgets.mark_rect_dirty(id);
        }
        let (buckets, before) = fixture_batch(&mut state);
        assert!(before.quad_count() >= 64);
        let root = state.widgets.get_id_by_name("UIParent").unwrap();
        state.invalidate_layout(root);
        state.strata_buckets = None;
        let (rebuilt_buckets, after) = fixture_batch(&mut state);
        assert_eq!(buckets, rebuilt_buckets);
        assert_batch_bytes_match(&before, &after);
    }

    const RENDER_SLIDER_FIXTURE_LUA: &str = r#"
            slider = CreateFrame("Slider", "RenderModelSlider", UIParent)
            slider:SetSize(160, 40)
            slider:SetPoint("CENTER")
            slider:SetMinMaxValues(10, 110)
            slider:SetValue(60)
            thumb = slider:CreateTexture()
            thumb:SetSize(18, 24)
            thumb:SetColorTexture(1, 0, 1, 1)
            slider:SetThumbTexture(thumb)
            ordinary = slider:CreateTexture("RenderModelOrdinary")
            ordinary:SetSize(18, 24)
        "#;

    fn render_slider_thumb(
        env: &wow_ui_sim::lua_api::WowLuaEnv,
    ) -> (wow_ui_sim::LayoutRect, wow_ui_sim::LayoutRect) {
        let state_handle = env.state();
        let mut state = state_handle.borrow_mut();
        // Match normal pre-render resolution, without any Lua geometry query.
        state.ensure_layout_rects();
        let slider_id = state.widgets.get_id_by_name("RenderModelSlider").unwrap();
        let slider = state.widgets.get(slider_id).unwrap();
        let thumb_id = slider.children_keys["ThumbTexture"];
        let ordinary_id = state.widgets.get_id_by_name("RenderModelOrdinary").unwrap();
        let list = build_render_list(
            &[thumb_id, ordinary_id],
            &state.widgets,
            (state.screen_width, state.screen_height),
        );
        assert_eq!(list.len(), 1, "ordinary unanchored texture stays omitted");
        assert_eq!(list[0].0, thumb_id);
        (
            list[0].1,
            state.widgets.get(slider_id).unwrap().layout_rect.unwrap(),
        )
    }

    fn assert_thumb_centered(thumb: wow_ui_sim::LayoutRect, track: wow_ui_sim::LayoutRect) {
        assert!((thumb.x + thumb.width / 2.0 - track.x - track.width / 2.0).abs() < 0.01);
        assert!((thumb.y + thumb.height / 2.0 - track.y - track.height / 2.0).abs() < 0.01);
    }

    #[test]
    fn slider_thumb_render_rect_tracks_mutations_without_query_side_effects() {
        let env = wow_ui_sim::lua_api::WowLuaEnv::new().unwrap();
        env.exec(RENDER_SLIDER_FIXTURE_LUA).unwrap();
        let render_thumb = || render_slider_thumb(&env);
        let (mid, track) = render_thumb();
        assert_eq!((mid.width, mid.height), (18.0, 24.0));
        assert_thumb_centered(mid, track);
        env.exec("slider:SetValue(35)").unwrap();
        let (low, _) = render_thumb();
        assert!(low.x < mid.x);
        env.exec("slider:SetMinMaxValues(10, 60)").unwrap();
        let (range_mid, _) = render_thumb();
        assert!((range_mid.x - mid.x).abs() < 0.01);
        env.exec("slider:SetOrientation('VERTICAL'); slider:SetSize(40, 160)")
            .unwrap();
        let (vertical_mid, track) = render_thumb();
        assert_thumb_centered(vertical_mid, track);
        env.exec("slider:SetValue(50)").unwrap();
        let (down, _) = render_thumb();
        assert!(
            down.y > vertical_mid.y,
            "increasing vertical value moves down in screen space"
        );
        env.exec("slider:SetHeight(320); thumb:SetSize(20, 30)")
            .unwrap();
        let (resized, _) = render_thumb();
        assert_eq!((resized.width, resized.height), (20.0, 30.0));
        assert!(resized.y > down.y);
    }

    #[test]
    fn button_state_texture_alpha_fallback_multiplies_own_alpha() {
        let mut registry = WidgetRegistry::new();

        let root = Frame::new(WidgetType::Frame, Some("UIParent".to_string()), None);
        let root_id = root.id;
        registry.register(root);

        let mut button = Frame::new(
            WidgetType::Button,
            Some("GameMenuButton".to_string()),
            Some(root_id),
        );
        button.alpha = 0.8;
        let button_id = button.id;
        registry.register(button);
        registry.add_child(root_id, button_id);

        let mut normal = Frame::new(WidgetType::Texture, None, Some(button_id));
        normal.visible = false;
        normal.alpha = 0.4;
        normal.parent_key = Some("NormalTexture".to_string());
        let normal_id = normal.id;
        registry.register(normal);
        registry.add_child(button_id, normal_id);

        registry.propagate_all_effective_alpha();

        let alpha = resolve_eff_alpha(registry.get(normal_id).unwrap(), &registry);
        assert!(
            (alpha - 0.32).abs() < f32::EPSILON,
            "expected hidden button texture alpha fallback to keep child alpha, got {alpha}"
        );
    }

    #[test]
    fn render_list_keeps_gradient_with_zero_uniform_alpha() {
        let env = wow_ui_sim::lua_api::WowLuaEnv::new().unwrap();
        env.exec(
            r#"
            local parent = CreateFrame('Frame', nil, UIParent)
            parent:SetAllPoints()
            parent:SetAlpha(0.5)
            local t = parent:CreateTexture('GradientCullProbe')
            t:SetAllPoints()
            t:SetColorTexture(1, 1, 1)
            t:SetAlpha(0)
            t:SetGradient('HORIZONTAL', CreateColor(1, 0, 0, 1), CreateColor(0, 1, 0, 1))
            "#,
        )
        .unwrap();
        let state = env.state().borrow();
        let registry = &state.widgets;
        let id = registry.get_id_by_name("GradientCullProbe").unwrap();
        assert_eq!(registry.get(id).unwrap().alpha, 0.0);
        let list = build_render_list(&[id], registry, (1024.0, 768.0));
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].3, 0.5);
    }

    /// `Clip` has no point and is computed at the origin of UIParent, where the
    /// regions below it stand. They are placed on UIParent.
    const UNPLACED_CLIP: &str = r#"
        Clip:SetSize(200, 200)
        ClipRegion = Clip:CreateTexture("ClipRegion")
        ClipChild = CreateFrame("Frame", "ClipChild", holder)
        ClipChildRegion = ClipChild:CreateTexture("ClipChildRegion")
        for _, region in ipairs({ ClipRegion, ClipChild, ClipChildRegion }) do
            region:SetSize(50, 50)
            region:SetPoint("TOPLEFT", UIParent, "TOPLEFT", 20, -20)
        end
    "#;

    fn drawn_names(env: &wow_ui_sim::lua_api::WowLuaEnv) -> Vec<&'static str> {
        let mut state = env.state().borrow_mut();
        state.ensure_layout_rects();
        let registry = &state.widgets;
        let is_drawn = |name: &&str| {
            let id = registry.get_id_by_name(name).unwrap();
            !build_render_list(&[id], registry, (1024.0, 768.0)).is_empty()
        };
        let names = ["ClipRegion", "ClipChild", "ClipChildRegion"];
        names.into_iter().filter(is_drawn).collect()
    }

    #[test]
    fn a_clipping_frame_without_a_valid_rect_draws_nothing_below_it() {
        let env = wow_ui_sim::lua_api::WowLuaEnv::new().unwrap();
        env.exec("Clip = CreateFrame('Frame', nil, UIParent); holder = Clip")
            .unwrap();
        env.exec(UNPLACED_CLIP).unwrap();
        let all = ["ClipRegion", "ClipChild", "ClipChildRegion"];
        assert_eq!(drawn_names(&env), all, "it does not clip");
        env.exec("Clip:SetClipsChildren(true)").unwrap();
        assert_eq!(drawn_names(&env), [""; 0]);
        env.exec("Clip:SetPoint('TOPLEFT')").unwrap();
        assert_eq!(drawn_names(&env), all);
    }

    #[test]
    fn a_scroll_frame_without_a_valid_rect_draws_nothing_of_its_scroll_child() {
        let env = wow_ui_sim::lua_api::WowLuaEnv::new().unwrap();
        env.exec(
            r#"
            Clip = CreateFrame("ScrollFrame", nil, UIParent)
            holder = CreateFrame("Frame", nil, Clip)
            holder:SetSize(200, 200)
            Clip:SetScrollChild(holder)
            "#,
        )
        .unwrap();
        env.exec(UNPLACED_CLIP).unwrap();
        assert_eq!(drawn_names(&env), ["ClipRegion"], "not in the scroll child");
        env.exec("Clip:SetPoint('TOPLEFT')").unwrap();
        let all = ["ClipRegion", "ClipChild", "ClipChildRegion"];
        assert_eq!(drawn_names(&env), all);
    }

    #[test]
    fn render_list_skips_unanchored_child_frames() {
        let mut registry = WidgetRegistry::new();

        let mut root = Frame::new(WidgetType::Frame, Some("UIParent".to_string()), None);
        root.layout_rect = Some(wow_ui_sim::LayoutRect {
            x: 0.0,
            y: 0.0,
            width: 1024.0,
            height: 768.0,
        });
        let root_id = root.id;
        registry.register(root);

        let mut unanchored = Frame::new(WidgetType::EditBox, None, Some(root_id));
        unanchored.set_size(256.0, 32.0);
        let unanchored_id = unanchored.id;
        registry.register(unanchored);
        registry.add_child(root_id, unanchored_id);

        let render_list = build_render_list(&[unanchored_id], &registry, (1024.0, 768.0));

        assert!(
            render_list.is_empty(),
            "unanchored children have no valid WoW rect and should not render at parent origin"
        );
    }

    #[test]
    fn render_list_keeps_anchored_child_frames() {
        let mut registry = WidgetRegistry::new();

        let mut root = Frame::new(WidgetType::Frame, Some("UIParent".to_string()), None);
        root.layout_rect = Some(wow_ui_sim::LayoutRect {
            x: 0.0,
            y: 0.0,
            width: 1024.0,
            height: 768.0,
        });
        let root_id = root.id;
        registry.register(root);

        let mut anchored = Frame::new(WidgetType::EditBox, None, Some(root_id));
        anchored.set_size(256.0, 32.0);
        anchored.set_point(
            AnchorPoint::TopLeft,
            Some(root_id as usize),
            AnchorPoint::TopLeft,
            20.0,
            -20.0,
        );
        let anchored_id = anchored.id;
        registry.register(anchored);
        registry.add_child(root_id, anchored_id);

        let render_list = build_render_list(&[anchored_id], &registry, (1024.0, 768.0));

        assert_eq!(render_list.len(), 1);
        assert_eq!(render_list[0].0, anchored_id);
    }

    #[test]
    fn render_list_skips_children_of_unanchored_frames() {
        let mut registry = WidgetRegistry::new();

        let mut root = Frame::new(WidgetType::Frame, Some("UIParent".to_string()), None);
        root.layout_rect = Some(wow_ui_sim::LayoutRect {
            x: 0.0,
            y: 0.0,
            width: 1024.0,
            height: 768.0,
        });
        let root_id = root.id;
        registry.register(root);

        let mut unanchored = Frame::new(WidgetType::EditBox, None, Some(root_id));
        unanchored.set_size(256.0, 32.0);
        let unanchored_id = unanchored.id;
        registry.register(unanchored);
        registry.add_child(root_id, unanchored_id);

        let mut child_texture = Frame::new(WidgetType::Texture, None, Some(unanchored_id));
        child_texture.set_size(256.0, 32.0);
        child_texture.set_point(
            AnchorPoint::TopLeft,
            Some(unanchored_id as usize),
            AnchorPoint::TopLeft,
            0.0,
            0.0,
        );
        let child_id = child_texture.id;
        registry.register(child_texture);
        registry.add_child(unanchored_id, child_id);

        let render_list = build_render_list(&[child_id], &registry, (1024.0, 768.0));

        assert!(
            render_list.is_empty(),
            "children anchored to an unanchored frame should not render through a fallback parent-origin rect"
        );
    }
}

#[cfg(test)]
#[path = "strata_emit_endpoint_tests.rs"]
mod endpoint_tests;

#[cfg(test)]
#[path = "slider_scale_tests.rs"]
mod slider_scale_tests;
