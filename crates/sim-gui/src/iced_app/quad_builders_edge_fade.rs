//! Draws the fade of `Frame:SetAlphaGradient` into the vertex alpha of a region.

use iced::{Point, Rectangle, Size};

use super::{FrameQuadEmit, clip_deformed_texture_to_cells};
use wow_ui_sim::render::texture::UI_SCALE;
use wow_ui_sim::render::{QuadBatch, QuadVertex};

/// The fade along one screen axis, in screen pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
struct AxisFade {
    start: f32,
    end: f32,
    first: f32,
    second: f32,
}

impl AxisFade {
    /// INFERRED: linear from 0 at the edge to 1 at the length; where both fades overlap
    /// they multiply, and outside the frame the value of the nearest edge holds.
    fn alpha(self, position: f32) -> f32 {
        let position = position.clamp(self.start, self.end.max(self.start));
        ramp(position - self.start, self.first) * ramp(self.end - position, self.second)
    }

    /// The parts of `from..to` in which the fade is one straight line.
    fn parts(self, from: f32, to: f32) -> Vec<(f32, f32)> {
        let mut cuts = vec![from, to];
        for (length, bend) in [
            (self.first, self.start + self.first),
            (self.second, self.end - self.second),
        ] {
            if length > 0.0 {
                cuts.extend([self.start, bend, self.end]);
            }
        }
        cuts.retain(|cut| (from..=to).contains(cut));
        cuts.sort_unstable_by(f32::total_cmp);
        cuts.dedup();
        cuts.windows(2).map(|pair| (pair[0], pair[1])).collect()
    }
}

/// The part of the way through a fade of `length`; without a length there is no fade.
fn ramp(distance: f32, length: f32) -> f32 {
    if length > 0.0 {
        (distance / length).clamp(0.0, 1.0)
    } else {
        1.0
    }
}

/// Fade what the region drew since `start`. Triangles are cut where a fade begins or
/// ends, because the vertex alpha is linear between vertices.
pub(super) fn apply_edge_fade(batch: &mut QuadBatch, frame: &FrameQuadEmit<'_>, start: usize) {
    let Some((owner, fade)) = frame.registry.edge_fade_of(frame.id) else {
        return;
    };
    if batch.vertices.len() == start {
        return;
    }
    let Some(owner) = frame.registry.get(owner) else {
        return;
    };
    let Some(rect) = owner.placed_rect() else {
        return;
    };
    let rect = wow_ui_sim::layout::apply_scroll_offsets(frame.registry, owner.id, rect);
    let pixels = owner.effective_scale * UI_SCALE;
    let axis = |axis: usize, start: f32, size: f32| AxisFade {
        start: start * UI_SCALE,
        end: (start + size) * UI_SCALE,
        first: fade.first[axis] * pixels,
        second: fade.second[axis] * pixels,
    };
    let axes = [axis(0, rect.x, rect.width), axis(1, rect.y, rect.height)];
    fade_vertices(batch, start, axes);
}

fn fade_vertices(batch: &mut QuadBatch, start: usize, [x, y]: [AxisFade; 2]) {
    let cells = straight_cells(&batch.vertices[start..], [x, y]);
    if cells.len() > 1 {
        clip_deformed_texture_to_cells(batch, start, &cells);
    }
    for vertex in &mut batch.vertices[start..] {
        vertex.color[3] *= x.alpha(vertex.position[0]) * y.alpha(vertex.position[1]);
    }
}

/// Cells around all `vertices`, in each of which both fades are straight lines.
fn straight_cells(vertices: &[QuadVertex], axes: [AxisFade; 2]) -> Vec<Rectangle> {
    let [columns, rows] = [0, 1].map(|axis| {
        let positions = || vertices.iter().map(|vertex| vertex.position[axis]);
        // One pixel more, so that rounding cuts nothing off at the outer sides.
        let from = positions().fold(f32::MAX, f32::min) - 1.0;
        let to = positions().fold(f32::MIN, f32::max) + 1.0;
        axes[axis].parts(from, to)
    });
    let mut cells = Vec::with_capacity(rows.len() * columns.len());
    for &(top, bottom) in &rows {
        for &(left, right) in &columns {
            let size = Size::new(right - left, bottom - top);
            cells.push(Rectangle::new(Point::new(left, top), size));
        }
    }
    cells
}

#[cfg(test)]
#[path = "quad_builders_edge_fade_tests.rs"]
mod tests;
