//! The one drawing step that puts a region away from its layout while an
//! animation changes it. Layout, rect getters and hit tests do not use it.

use iced::{Point, Rectangle, Size};

use wow_ui_sim::render::texture::UI_SCALE;
use wow_ui_sim::render::{QuadBatch, QuadVertex};
use wow_ui_sim::widget::{Affine2, Quad, WidgetRegistry, WidgetType};

/// The map, in layout units, that animations apply to region `id` whose layout
/// screen rect is `bounds`. A line takes its stroke as its quad.
pub(in crate::iced_app) fn region_transform(
    registry: &WidgetRegistry,
    id: u64,
    bounds: Rectangle,
) -> Option<Affine2> {
    if !registry.has_region_animations() {
        return None;
    }
    let region = registry.get(id)?;
    let stroke = (region.widget_type == WidgetType::Line)
        .then(|| super::super::quad_builders_line::drawn_line_quad(region, registry))
        .flatten();
    let quad = stroke.unwrap_or_else(|| rect_quad(bounds));
    registry.drawn_transform(id, quad.map(|[x, y]| [x / UI_SCALE, y / UI_SCALE]))
}

fn rect_quad(rect: Rectangle) -> Quad {
    let (left, top) = (rect.x, rect.y);
    let (right, bottom) = (rect.x + rect.width, rect.y + rect.height);
    [[left, top], [right, top], [right, bottom], [left, bottom]]
}

/// Apply a layout-unit map to screen positions.
pub(in crate::iced_app) fn transform_vertices(vertices: &mut [QuadVertex], map: &Affine2) {
    for vertex in vertices {
        vertex.position = transform_point(map, vertex.position);
    }
}

pub(super) fn transform_point(map: &Affine2, [x, y]: [f32; 2]) -> [f32; 2] {
    let [x, y] = map.apply([x / UI_SCALE, y / UI_SCALE]);
    [x * UI_SCALE, y * UI_SCALE]
}

/// Draw the vertices emitted for region `id` since `vert_before` where its
/// animations put them.
pub(in crate::iced_app) fn animate_region_quads(
    batch: &mut QuadBatch,
    registry: &WidgetRegistry,
    id: u64,
    bounds: Rectangle,
    vert_before: usize,
) {
    if let Some(map) = region_transform(registry, id, bounds) {
        transform_vertices(&mut batch.vertices[vert_before..], &map);
    }
}

/// The upright screen rect around `rect` as the map draws it.
pub(in crate::iced_app) fn transformed_bounds(map: &Affine2, rect: Rectangle) -> Rectangle {
    let corners = rect_quad(rect).map(|corner| transform_point(map, corner));
    let edge = |axis: usize, pick: fn(f32, f32) -> f32| {
        corners.iter().map(|c| c[axis]).fold(corners[0][axis], pick)
    };
    let (left, top) = (edge(0, f32::min), edge(1, f32::min));
    let size = Size::new(edge(0, f32::max) - left, edge(1, f32::max) - top);
    Rectangle::new(Point::new(left, top), size)
}
