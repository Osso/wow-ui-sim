//! Sampling flags of textured quads: the filter and the border wrap modes.

use iced::Rectangle;

use wow_ui_sim::render::shader::{FLAG_BORDER_SHIFT, FLAG_NEAREST};
use wow_ui_sim::render::{QuadBatch, QuadVertex, TextureRequest};
use wow_ui_sim::texture::LEVELS_SUFFIX;
use wow_ui_sim::widget::{TextureFilter, WrapMode};

use super::super::slice_render::{decode_crop_path, full_uv_rect};
use super::clipping::{append_clipped_triangle, clip_polygon};

/// Distance of an axis without a border: farther from an edge than any texel.
const NO_BORDER_DISTANCE: f32 = 1.0e6;

/// Border colour code of CLAMPTOBLACK, CLAMPTOBLACKADDITIVE or CLAMPTOWHITE.
pub(in crate::iced_app) fn border_code(mode: WrapMode) -> Option<u32> {
    match mode {
        WrapMode::ClampToBlack => Some(1),
        WrapMode::ClampToBlackAdditive => Some(2),
        WrapMode::ClampToWhite => Some(3),
        WrapMode::Clamp | WrapMode::Repeat | WrapMode::Mirror => None,
    }
}

/// Set the sampling state of the quads since `start`. Quads that draw LINEAR
/// without a border mode stay as they are. Runs after the UVs are wrapped.
pub(super) fn apply_texture_sampling(
    batch: &mut QuadBatch,
    start: usize,
    modes: [WrapMode; 2],
    filter: TextureFilter,
) {
    match filter {
        TextureFilter::Nearest => {
            for vertex in &mut batch.vertices[start..] {
                vertex.flags |= FLAG_NEAREST;
            }
        }
        TextureFilter::Linear => {}
        TextureFilter::Trilinear => request_levels(batch, start),
    }
    let codes = modes.map(border_code);
    // INFERRED: a quad takes one border colour, the horizontal one first.
    let Some(code) = codes[0].or(codes[1]) else {
        return;
    };
    let bordered = codes.map(|code| code.is_some());
    split_at_file_middle(batch, start, bordered);
    write_edge_distances(batch, start, bordered, code << FLAG_BORDER_SHIFT);
}

/// Request the files of the quads since `start` with their mip levels. A cropped
/// part of a file has level 0 only. The requests are in the order of their vertices.
fn request_levels(batch: &mut QuadBatch, start: usize) {
    let requests = batch.texture_requests.iter_mut().rev();
    for request in requests.take_while(|request| request.vertex_start as usize >= start) {
        if decode_crop_path(&request.path).is_none() {
            request.path.push_str(LEVELS_SUFFIX);
        }
    }
}

/// The distance to the nearer file edge turns at the middle of the file: cut the
/// triangles there, so that it is linear in each piece.
fn split_at_file_middle(batch: &mut QuadBatch, start: usize, bordered: [bool; 2]) {
    // The new indices are at the end.
    let index_start = batch.indices.iter().rposition(|&i| (i as usize) < start);
    let indices = batch
        .indices
        .split_off(index_start.map_or(0, |last| last + 1));
    for triangle in indices.as_chunks::<3>().0 {
        match file_middle(&batch.texture_requests, triangle[0]) {
            Some(middle) => split_triangle(batch, *triangle, middle, bordered),
            None => batch.indices.extend_from_slice(triangle),
        }
    }
}

/// The middle of the file in the quad-local UV of the request that covers `vertex`.
fn file_middle(requests: &[TextureRequest], vertex: u32) -> Option<[f32; 2]> {
    // The requests of the region are at the end.
    let request = requests.iter().rev().find(|request| {
        let offset = vertex.checked_sub(request.vertex_start);
        offset.is_some_and(|offset| offset < request.vertex_count)
    })?;
    let crop = file_crop(&request.path);
    Some([(0.5 - crop.x) / crop.width, (0.5 - crop.y) / crop.height])
}

fn split_triangle(
    batch: &mut QuadBatch,
    triangle: [u32; 3],
    middle: [f32; 2],
    bordered: [bool; 2],
) {
    let vertices = triangle.map(|index| batch.vertices[index as usize]);
    let straddles = [0, 1].map(|axis| {
        bordered[axis]
            && vertices.iter().any(|v| v.local_uv[axis] < middle[axis])
            && vertices.iter().any(|v| v.local_uv[axis] > middle[axis])
    });
    if straddles == [false, false] {
        batch.indices.extend_from_slice(&triangle);
        return;
    }
    let mut pieces = vec![vertices.to_vec()];
    for axis in [0, 1].into_iter().filter(|&axis| straddles[axis]) {
        pieces = pieces
            .iter()
            .flat_map(|piece| {
                [false, true].map(|above| clip_polygon(piece, (4 + axis, middle[axis], above)))
            })
            .collect();
    }
    for polygon in pieces {
        append_fan(batch, triangle[0], &polygon);
    }
}

fn append_fan(batch: &mut QuadBatch, base: u32, polygon: &[QuadVertex]) {
    for i in 1..polygon.len().saturating_sub(1) {
        let corners = [polygon[0], polygon[i], polygon[i + 1]];
        append_clipped_triangle(batch, base, corners);
    }
}

fn write_edge_distances(batch: &mut QuadBatch, start: usize, bordered: [bool; 2], flags: u32) {
    let requests = batch.texture_requests.iter();
    for request in requests.filter(|request| request.vertex_start as usize >= start) {
        let crop = file_crop(&request.path);
        let first = request.vertex_start as usize;
        for vertex in &mut batch.vertices[first..first + request.vertex_count as usize] {
            vertex.flags |= flags;
            vertex.local_uv = edge_distance(vertex.local_uv, crop, bordered);
        }
    }
}

/// Distance to the nearer file edge of each bordered axis, as a part of the
/// sampled image; negative outside the file.
fn edge_distance(uv: [f32; 2], crop: Rectangle, bordered: [bool; 2]) -> [f32; 2] {
    let origin = [crop.x, crop.y];
    let size = [crop.width, crop.height];
    std::array::from_fn(|axis| {
        if !bordered[axis] || size[axis] <= 0.0 {
            return NO_BORDER_DISTANCE;
        }
        let file = origin[axis] + uv[axis] * size[axis];
        file.min(1.0 - file) / size[axis]
    })
}

/// The part of the file that a request samples.
fn file_crop(path: &str) -> Rectangle {
    decode_crop_path(path).map_or_else(full_uv_rect, |(_, crop)| crop)
}

#[cfg(test)]
mod tests {
    use super::super::textures::build_texture_quads;
    use iced::{Point, Rectangle, Size};
    use wow_ui_sim::render::shader::{FLAG_BORDER_MASK, FLAG_BORDER_SHIFT, FLAG_NEAREST};
    use wow_ui_sim::render::{QuadBatch, QuadVertex};
    use wow_ui_sim::widget::{Frame, TextureFilter, WidgetType, WrapMode};

    const SAMPLING_FLAGS: u32 = FLAG_NEAREST | FLAG_BORDER_MASK;

    const UNIT_CORNERS: [[f32; 2]; 4] = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];

    fn texture(modes: [WrapMode; 2]) -> Frame {
        let mut frame = Frame::new(WidgetType::Texture, None, None);
        frame.texture = Some(r"Interface\AddOns\Test\file".to_string());
        frame.wrap_modes = modes;
        frame
    }

    fn quads(frame: &Frame) -> QuadBatch {
        let bounds = Rectangle::new(Point::ORIGIN, Size::new(32.0, 16.0));
        let mut batch = QuadBatch::new();
        build_texture_quads(&mut batch, bounds, frame, None, 1.0);
        batch
    }

    fn drawn(batch: &QuadBatch) -> Vec<&QuadVertex> {
        let indices = batch.indices.iter();
        indices.map(|&i| &batch.vertices[i as usize]).collect()
    }

    fn near(actual: f32, expected: f32) -> bool {
        (actual - expected).abs() < 1e-5
    }

    #[test]
    fn linear_clamp_quad_keeps_its_vertices() {
        let batch = quads(&texture([WrapMode::Clamp; 2]));

        assert_eq!(batch.vertices.len(), 4);
        assert_eq!(batch.indices, [0, 1, 2, 0, 2, 3]);
        for (vertex, corner) in batch.vertices.iter().zip(UNIT_CORNERS) {
            assert_eq!(vertex.flags & SAMPLING_FLAGS, 0);
            assert_eq!(vertex.tex_coords, corner);
            assert_eq!(vertex.local_uv, corner);
        }
    }

    #[test]
    fn nearest_sets_its_flag_and_trilinear_requests_the_levels_of_the_file() {
        const FILE: &str = r"Interface\AddOns\Test\file";
        const LEVELS: &str = r"Interface\AddOns\Test\file@levels";
        for (filter, flag, path) in [
            (TextureFilter::Linear, 0, FILE),
            (TextureFilter::Nearest, FLAG_NEAREST, FILE),
            (TextureFilter::Trilinear, 0, LEVELS),
        ] {
            let mut frame = texture([WrapMode::Clamp; 2]);
            frame.texture_filter = filter;

            let batch = quads(&frame);

            assert_eq!(batch.texture_requests.len(), 1);
            assert_eq!(batch.texture_requests[0].path, path, "{filter:?}");
            assert_eq!(batch.vertices.len(), 4);
            for (vertex, corner) in batch.vertices.iter().zip(UNIT_CORNERS) {
                assert_eq!(vertex.flags & SAMPLING_FLAGS, flag, "{filter:?}");
                assert_eq!(vertex.local_uv, corner);
            }
        }
    }

    #[test]
    fn border_quad_splits_at_the_middle_of_the_file_for_reversed_axes() {
        for tex_coords in [None, Some((1.0, 0.0, 1.0, 0.0))] {
            let mut frame = texture([WrapMode::ClampToWhite; 2]);
            frame.tex_coords = tex_coords;

            let batch = quads(&frame);
            let vertices = drawn(&batch);

            assert!(vertices.iter().any(|v| v.local_uv == [0.5, 0.5]));
            for vertex in vertices {
                assert_eq!(vertex.flags & FLAG_BORDER_MASK, 3 << FLAG_BORDER_SHIFT);
                for axis in 0..2 {
                    let file = vertex.tex_coords[axis];
                    assert!(near(vertex.local_uv[axis], file.min(1.0 - file)));
                }
            }
        }
    }

    #[test]
    fn border_distance_is_negative_outside_the_file() {
        let mut frame = texture([WrapMode::ClampToBlack, WrapMode::Clamp]);
        frame.tex_coords = Some((-0.5, 1.5, 0.0, 1.0));

        let batch = quads(&frame);
        let vertices = drawn(&batch);

        for edge in [0.0, 32.0] {
            let mut at_edge = vertices.iter().filter(|v| near(v.position[0], edge));
            assert!(at_edge.all(|v| near(v.local_uv[0], -0.5)));
        }
        for vertex in vertices {
            assert_eq!(vertex.flags & FLAG_BORDER_MASK, 1 << FLAG_BORDER_SHIFT);
            assert!((0.0..=1.0).contains(&vertex.tex_coords[0]));
            assert!(
                vertex.local_uv[1] > 1000.0,
                "no border on the vertical axis"
            );
        }
    }
}
