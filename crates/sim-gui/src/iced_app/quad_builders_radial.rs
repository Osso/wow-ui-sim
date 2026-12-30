//! Draws the radial progress of a texture: only a sector around its center stays.

use iced::Rectangle;

use super::FrameQuadEmit;
use super::animation::transform_point;
use super::clipping::{append_clipped_triangle, clip_polygon_by, take_new_indices};
use crate::iced_app::masking::with_static_rotation;
use wow_ui_sim::render::{QuadBatch, QuadVertex};
use wow_ui_sim::widget::{Affine2, RadialProgress};

/// Sectors up to half a turn are the common part of two half planes.
const HALF_TURN: f64 = 0.5;

/// The angle rule: the direction, x right and y down, in which the bar stands after the
/// part `sweep` of a full turn.
///
/// Documented: offset 0 is at the bottom, and `reverse` fills counterclockwise.
/// INFERRED: the start offset counts clockwise for both fill directions, and the angle is
/// measured in the unit square of the region.
fn direction(progress: &RadialProgress, sweep: f64) -> [f32; 2] {
    let way = if progress.reverse { -sweep } else { sweep };
    let (sin, cos) = ((progress.start_offset + way) * std::f64::consts::TAU).sin_cos();
    [-sin as f32, cos as f32]
}

/// The part of a full turn that is drawn (VERIFIED, answer 499).
fn drawn_sweep(progress: &RadialProgress) -> f64 {
    progress.percent.clamp(0.0, 1.0) * (1.0 - progress.end_offset.clamp(0.0, 1.0))
}

/// The side of a line through the center of the region that a sector keeps.
struct HalfPlane {
    center: [f32; 2],
    normal: [f32; 2],
}

impl HalfPlane {
    /// The side on which `kept` lies of the line through `center` and `end`.
    fn new(center: [f32; 2], end: [f32; 2], kept: [f32; 2]) -> Self {
        let normal = [center[1] - end[1], end[0] - center[0]];
        let plane = Self { center, normal };
        if plane.distance(kept) >= 0.0 {
            plane
        } else {
            Self {
                center,
                normal: normal.map(|part| -part),
            }
        }
    }

    fn distance(&self, [x, y]: [f32; 2]) -> f32 {
        (x - self.center[0]) * self.normal[0] + (y - self.center[1]) * self.normal[1]
    }

    fn cut(&self, points: &[QuadVertex]) -> Vec<QuadVertex> {
        let distance = |vertex: &QuadVertex| self.distance(vertex.position);
        clip_polygon_by(
            points,
            |vertex| distance(vertex) >= 0.0,
            |from, to| distance(from) / (distance(from) - distance(to)),
        )
    }
}

/// Cut what the region drew since `start` to the sector of its radial progress. The sector
/// turns with the texture (INFERRED): the stock key icon turns its ring by 180 degrees, so that
/// the ring starts at its tip at the top.
pub(super) fn cut_radial_progress(
    batch: &mut QuadBatch,
    frame: &FrameQuadEmit<'_>,
    map: Option<&Affine2>,
    start: usize,
) {
    let Some(progress) = frame.registry.radial_progress(frame.id) else {
        return;
    };
    let sweep = drawn_sweep(&progress);
    if sweep >= 1.0 {
        return;
    }
    let indices = take_new_indices(batch, start);
    if sweep <= 0.0 {
        return;
    }
    let map = with_static_rotation(frame.widget, frame.bounds, map.copied());
    let sectors = sectors(&progress, sweep, |direction| {
        let point = point_of(frame.bounds, direction);
        map.as_ref()
            .map_or(point, |map| transform_point(map, point))
    });
    for triangle in indices.chunks_exact(3) {
        for sector in &sectors {
            keep_sector(batch, triangle, sector);
        }
    }
}

/// The screen point in a direction from the center of the region.
fn point_of(bounds: Rectangle, [x, y]: [f32; 2]) -> [f32; 2] {
    let half = [bounds.width / 2.0, bounds.height / 2.0];
    [
        bounds.x + half[0] * (1.0 + x),
        bounds.y + half[1] * (1.0 + y),
    ]
}

/// The one or two sectors that make up `sweep`. `place` gives the screen point of a direction.
fn sectors(
    progress: &RadialProgress,
    sweep: f64,
    place: impl Fn([f32; 2]) -> [f32; 2],
) -> Vec<[HalfPlane; 2]> {
    let count = if sweep > HALF_TURN { 2 } else { 1 };
    let size = sweep / f64::from(count);
    let center = place([0.0, 0.0]);
    let point = |halves: i32| place(direction(progress, size * f64::from(halves) / 2.0));
    (0..count)
        .map(|sector| {
            let first = 2 * sector;
            let middle = point(first + 1);
            [first, first + 2].map(|end| HalfPlane::new(center, point(end), middle))
        })
        .collect()
}

fn keep_sector(batch: &mut QuadBatch, triangle: &[u32], [first, second]: &[HalfPlane; 2]) {
    let vertices: Vec<_> = triangle
        .iter()
        .map(|&index| batch.vertices[index as usize])
        .collect();
    let polygon = second.cut(&first.cut(&vertices));
    for i in 1..polygon.len().saturating_sub(1) {
        append_clipped_triangle(batch, triangle[0], [polygon[0], polygon[i], polygon[i + 1]]);
    }
}

#[cfg(all(test, modern_retail_api))]
#[path = "quad_builders_radial_tests.rs"]
mod tests;
