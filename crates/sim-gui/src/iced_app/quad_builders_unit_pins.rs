//! The unit pins that a `UnitPositionFrame` draws on a map.

use super::FrameQuadEmit;
use crate::render::texture::UI_SCALE;
use crate::render::{BlendMode, QuadBatch};
use iced::{Point, Rectangle, Size};
use wow_ui_sim::c_api::c_map::UnitPin;

pub type UnitPinMap = std::collections::HashMap<u64, Vec<UnitPin>>;

/// Returns whether a pin is turned, so that its quad is not an upright rect.
pub(super) fn emit_unit_pins(batch: &mut QuadBatch, frame: &FrameQuadEmit<'_>) -> bool {
    let Some(pins) = frame.unit_pins.and_then(|pins| pins.get(&frame.id)) else {
        return false;
    };
    for pin in pins {
        emit_unit_pin(batch, frame, pin);
    }
    pins.iter().any(|pin| pin.facing != 0.0)
}

fn emit_unit_pin(batch: &mut QuadBatch, frame: &FrameQuadEmit<'_>, pin: &UnitPin) {
    let (path, uvs) = pin_texture(&pin.asset);
    let center = Point::new(
        frame.bounds.x + frame.bounds.width * pin.position.0,
        frame.bounds.y + frame.bounds.height * pin.position.1,
    );
    let scale = frame.widget.effective_scale * UI_SCALE;
    let size = Size::new(pin.size.0 * scale, pin.size.1 * scale);
    let corner = Point::new(center.x - size.width / 2.0, center.y - size.height / 2.0);
    let [r, g, b, a] = pin.color;
    let first = batch.vertices.len();
    batch.push_textured_path_uv(
        Rectangle::new(corner, size),
        uvs,
        path,
        [r, g, b, a * frame.eff_alpha],
        BlendMode::Alpha,
    );
    let (sin, cos) = pin.facing.sin_cos();
    for vertex in &mut batch.vertices[first..] {
        let (x, y) = (vertex.position[0] - center.x, vertex.position[1] - center.y);
        vertex.position = [center.x + x * cos + y * sin, center.y - x * sin + y * cos];
    }
}

fn pin_texture(asset: &str) -> (&str, Rectangle) {
    let Some(lookup) = wow_ui_sim::atlas::get_atlas_info(asset) else {
        return (asset, Rectangle::new(Point::ORIGIN, Size::new(1.0, 1.0)));
    };
    let info = lookup.info;
    let size = Size::new(
        info.right_tex_coord - info.left_tex_coord,
        info.bottom_tex_coord - info.top_tex_coord,
    );
    let start = Point::new(info.left_tex_coord, info.top_tex_coord);
    (info.file, Rectangle::new(start, size))
}
