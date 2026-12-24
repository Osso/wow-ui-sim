//! The one drawing step that puts a region away from its layout while an
//! animation changes it. Layout, rect getters and hit tests do not use it.

use iced::{Point, Rectangle};

use wow_ui_sim::render::QuadBatch;
use wow_ui_sim::render::texture::UI_SCALE;
use wow_ui_sim::widget::WidgetRegistry;

/// Move the vertices emitted for region `id` since `vert_before`.
pub(in crate::iced_app) fn animate_region_quads(
    batch: &mut QuadBatch,
    registry: &WidgetRegistry,
    id: u64,
    vert_before: usize,
) {
    let [x, y] = registry.drawn_offset(id);
    if [x, y] == [0.0; 2] {
        return;
    }
    for vertex in &mut batch.vertices[vert_before..] {
        vertex.position[0] += x * UI_SCALE;
        vertex.position[1] += y * UI_SCALE;
    }
}

/// Screen rect at which region `id` is drawn, from its layout screen rect.
pub(in crate::iced_app) fn drawn_rect(
    registry: &WidgetRegistry,
    id: u64,
    rect: Rectangle,
) -> Rectangle {
    let [x, y] = registry.drawn_offset(id);
    let origin = Point::new(rect.x + x * UI_SCALE, rect.y + y * UI_SCALE);
    Rectangle::new(origin, rect.size())
}
