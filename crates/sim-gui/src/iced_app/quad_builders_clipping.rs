use iced::Rectangle;

use wow_ui_sim::render::{QuadBatch, QuadVertex, TextureRequest};
use wow_ui_sim::widget::{MASK_TEXTURE_LIMIT, WrapMode};

/// Clip deformed texture triangles without changing their interpolation or diagonal.
pub(in crate::iced_app) fn clip_deformed_texture(
    batch: &mut QuadBatch,
    start: usize,
    clip: Rectangle,
) {
    clip_deformed_texture_to_cells(batch, start, &[clip]);
}

/// Keep the parts of deformed texture triangles that lie in any of the disjoint `cells`.
pub(in crate::iced_app) fn clip_deformed_texture_to_cells(
    batch: &mut QuadBatch,
    start: usize,
    cells: &[Rectangle],
) {
    let indices = take_new_indices(batch, start);
    for triangle in indices.chunks_exact(3) {
        for cell in cells {
            let edges = [
                (0, cell.x, true),
                (0, cell.x + cell.width, false),
                (1, cell.y, true),
                (1, cell.y + cell.height, false),
            ];
            clip_triangle(batch, triangle, &edges);
        }
    }
}

/// Take the indices of the vertices from `start` out of the batch.
pub(super) fn take_new_indices(batch: &mut QuadBatch, start: usize) -> Vec<u32> {
    // The new indices are at the end. Search from there: a map draws thousands
    // of clipped lines, and a forward search per line is quadratic.
    let index_start = batch.indices.iter().rposition(|&i| (i as usize) < start);
    batch
        .indices
        .split_off(index_start.map_or(0, |last| last + 1))
}

fn clip_triangle(batch: &mut QuadBatch, triangle: &[u32], edges: &[(usize, f32, bool)]) {
    let vertices = triangle
        .iter()
        .map(|&i| batch.vertices[i as usize])
        .collect::<Vec<_>>();
    if vertices
        .iter()
        .all(|v| edges.iter().all(|&edge| inside(v, edge)))
    {
        batch.indices.extend_from_slice(triangle);
        return;
    }
    let polygon = edges
        .iter()
        .fold(vertices, |points, &edge| clip_polygon(&points, edge));
    for i in 1..polygon.len().saturating_sub(1) {
        append_clipped_triangle(batch, triangle[0], [polygon[0], polygon[i], polygon[i + 1]]);
    }
}

/// Axes 0 and 1 are the screen position, 2 and 3 the texture coordinates, 4 and
/// 5 the quad-local UV.
fn coordinate(v: &QuadVertex, axis: usize) -> f32 {
    match axis {
        0 | 1 => v.position[axis],
        2 | 3 => v.tex_coords[axis - 2],
        _ => v.local_uv[axis - 4],
    }
}

fn inside(v: &QuadVertex, (axis, limit, greater): (usize, f32, bool)) -> bool {
    if greater {
        coordinate(v, axis) >= limit
    } else {
        coordinate(v, axis) <= limit
    }
}

pub(super) fn clip_polygon(points: &[QuadVertex], edge: (usize, f32, bool)) -> Vec<QuadVertex> {
    let (axis, limit, _) = edge;
    clip_polygon_by(
        points,
        |vertex| inside(vertex, edge),
        |from, to| {
            let start = coordinate(from, axis);
            (limit - start) / (coordinate(to, axis) - start)
        },
    )
}

/// Keep the part of a polygon that is `inside` a line. `crossing` gives the part of the
/// way between two corners at which the line cuts their side.
pub(super) fn clip_polygon_by(
    points: &[QuadVertex],
    inside: impl Fn(&QuadVertex) -> bool,
    crossing: impl Fn(&QuadVertex, &QuadVertex) -> f32,
) -> Vec<QuadVertex> {
    let mut result = Vec::new();
    let Some(&last) = points.last() else {
        return result;
    };
    let mut previous = last;
    for &current in points {
        if inside(&previous) != inside(&current) {
            let fraction = crossing(&previous, &current);
            result.push(interpolate_vertex(previous, current, fraction));
        }
        if inside(&current) {
            result.push(current);
        }
        previous = current;
    }
    result
}

fn interpolate_vertex(mut from: QuadVertex, to: QuadVertex, fraction: f32) -> QuadVertex {
    fn mix<const N: usize>(a: [f32; N], b: [f32; N], t: f32) -> [f32; N] {
        std::array::from_fn(|i| lerp(a[i], b[i], t))
    }
    from.position = mix(from.position, to.position, fraction);
    from.tex_coords = mix(from.tex_coords, to.tex_coords, fraction);
    from.color = mix(from.color, to.color, fraction);
    from.local_uv = mix(from.local_uv, to.local_uv, fraction);
    from.mask_tex_coords = mix(from.mask_tex_coords, to.mask_tex_coords, fraction);
    from.extra_mask_tex_coords = std::array::from_fn(|slot| {
        let (a, b) = (from.extra_mask_tex_coords, to.extra_mask_tex_coords);
        mix(a[slot], b[slot], fraction)
    });
    from
}

pub(super) fn append_clipped_triangle(
    batch: &mut QuadBatch,
    source: u32,
    vertices: [QuadVertex; 3],
) {
    let start = batch.vertices.len() as u32;
    batch.vertices.extend(vertices);
    batch.vertices.push(vertices[2]);
    batch
        .indices
        .extend([start, start + 1, start + 2, start, start + 2, start + 3]);
    extend_texture_request(&mut batch.texture_requests, source, start);
    extend_texture_request(&mut batch.mask_texture_requests, source, start);
}

/// Cover the four vertices at `start` as `source` is covered, once per mask slot.
fn extend_texture_request(requests: &mut Vec<TextureRequest>, source: u32, start: u32) {
    for slot in 0..MASK_TEXTURE_LIMIT {
        let covering = requests.iter().find(|r| {
            let offset = source.checked_sub(r.vertex_start);
            r.mask_slot == slot && offset.is_some_and(|offset| offset < r.vertex_count)
        });
        let Some(mut copy) = covering.map(|request| request.with_vertex_start(start)) else {
            continue;
        };
        copy.vertex_count = 4;
        requests.push(copy);
    }
}

/// Part of a texture coordinate axis, and the linear map that brings it into 0..1.
struct UvSpan {
    low: f32,
    high: f32,
    scale: f32,
    offset: f32,
}

impl UvSpan {
    fn new(low: f32, high: f32, scale: f32, offset: f32) -> Self {
        Self {
            low,
            high,
            scale,
            offset,
        }
    }

    fn map(&self, value: f32) -> f32 {
        (value * self.scale + self.offset).clamp(0.0, 1.0)
    }
}

/// Repeats beyond this count per axis are smaller than a pixel on any screen.
const MAX_UV_REPEATS: f32 = 4096.0;

fn uv_spans(values: [f32; 3], mode: WrapMode) -> Vec<UvSpan> {
    let low = values.into_iter().fold(f32::INFINITY, f32::min);
    let high = values.into_iter().fold(f32::NEG_INFINITY, f32::max);
    match mode {
        WrapMode::Repeat | WrapMode::Mirror => repeated_uv_spans(low, high, mode),
        _ => clamped_uv_spans(low, high),
    }
}

fn clamped_uv_spans(low: f32, high: f32) -> Vec<UvSpan> {
    let edges = [
        (low < 0.0).then(|| UvSpan::new(low, 0.0, 0.0, 0.0)),
        (low <= 1.0 && high >= 0.0).then(|| UvSpan::new(0.0, 1.0, 1.0, 0.0)),
        (high > 1.0).then(|| UvSpan::new(1.0, high, 0.0, 1.0)),
    ];
    edges.into_iter().flatten().collect()
}

fn repeated_uv_spans(low: f32, high: f32, mode: WrapMode) -> Vec<UvSpan> {
    if high - low > MAX_UV_REPEATS {
        let scale = 1.0 / (high - low);
        return vec![UvSpan::new(low, high, scale, -low * scale)];
    }
    let first = low.floor() as i32;
    let last = (high.ceil() as i32).max(first + 1);
    (first..last)
        .map(|cell| {
            let start = cell as f32;
            if mode == WrapMode::Mirror && cell.rem_euclid(2) == 1 {
                UvSpan::new(start, start + 1.0, -1.0, start + 1.0)
            } else {
                UvSpan::new(start, start + 1.0, 1.0, -start)
            }
        })
        .collect()
}

const UV_TOLERANCE: f32 = 0.0001;

pub(in crate::iced_app) fn uv_outside_unit(value: f32) -> bool {
    !(-UV_TOLERANCE..=1.0 + UV_TOLERANCE).contains(&value)
}

/// Split triangles whose UVs leave 0..1, so that no piece samples outside its
/// own texture. INFERRED: REPEAT and MIRROR tile, the clamp modes hold the edge.
pub(in crate::iced_app) fn wrap_texture_uvs(
    batch: &mut QuadBatch,
    start: usize,
    modes: [WrapMode; 2],
) {
    let leaves_unit = |vertex: &QuadVertex| vertex.tex_coords.into_iter().any(uv_outside_unit);
    if !batch.vertices[start..].iter().any(leaves_unit) {
        return;
    }
    let Some(index_start) = batch.indices.iter().position(|&i| i as usize >= start) else {
        return;
    };
    let indices = batch.indices.split_off(index_start);
    for triangle in indices.as_chunks::<3>().0 {
        let vertices = triangle.map(|index| batch.vertices[index as usize]);
        if vertices.iter().any(leaves_unit) {
            wrap_triangle(batch, triangle[0], vertices, modes);
        } else {
            batch.indices.extend_from_slice(triangle);
        }
    }
}

fn wrap_triangle(
    batch: &mut QuadBatch,
    source: u32,
    vertices: [QuadVertex; 3],
    modes: [WrapMode; 2],
) {
    let [columns, rows] =
        [0, 1].map(|axis| uv_spans(vertices.map(|vertex| vertex.tex_coords[axis]), modes[axis]));
    for column in &columns {
        for row in &rows {
            let edges = [
                (2, column.low, true),
                (2, column.high, false),
                (3, row.low, true),
                (3, row.high, false),
            ];
            let mut polygon = edges.iter().fold(vertices.to_vec(), |points, &edge| {
                clip_polygon(&points, edge)
            });
            for vertex in &mut polygon {
                let [u, v] = vertex.tex_coords;
                vertex.tex_coords = [column.map(u), row.map(v)];
            }
            for i in 1..polygon.len().saturating_sub(1) {
                append_clipped_triangle(batch, source, [polygon[0], polygon[i], polygon[i + 1]]);
            }
        }
    }
}

pub(in crate::iced_app) fn clip_recent_quads(
    batch: &mut QuadBatch,
    vert_before: usize,
    clip: Rectangle,
) {
    for chunk in batch.vertices[vert_before..].chunks_exact_mut(4) {
        clip_axis_aligned_quad(chunk, clip);
    }
}

fn clip_axis_aligned_quad(chunk: &mut [QuadVertex], clip: Rectangle) {
    let original = [chunk[0], chunk[1], chunk[2], chunk[3]];
    let left = chunk[0].position[0].min(chunk[3].position[0]);
    let right = chunk[1].position[0].max(chunk[2].position[0]);
    let top = chunk[0].position[1].min(chunk[1].position[1]);
    let bottom = chunk[2].position[1].max(chunk[3].position[1]);

    let clipped_left = left.max(clip.x);
    let clipped_right = right.min(clip.x + clip.width);
    let clipped_top = top.max(clip.y);
    let clipped_bottom = bottom.min(clip.y + clip.height);

    if clipped_left >= clipped_right || clipped_top >= clipped_bottom {
        hide_clipped_quad(chunk);
        return;
    }

    let x0 = inv_lerp(left, right, clipped_left);
    let x1 = inv_lerp(left, right, clipped_right);
    let y0 = inv_lerp(top, bottom, clipped_top);
    let y1 = inv_lerp(top, bottom, clipped_bottom);

    clip_vertex(chunk, &original, 0, clipped_left, clipped_top, x0, y0);
    clip_vertex(chunk, &original, 1, clipped_right, clipped_top, x1, y0);
    clip_vertex(chunk, &original, 2, clipped_right, clipped_bottom, x1, y1);
    clip_vertex(chunk, &original, 3, clipped_left, clipped_bottom, x0, y1);
}

fn hide_clipped_quad(chunk: &mut [QuadVertex]) {
    let start = chunk[0].position;
    for vertex in chunk {
        vertex.color[3] = 0.0;
        let blend = vertex.flags & 0xff;
        if blend == wow_ui_sim::BlendMode::Modulate as u32
            || blend == wow_ui_sim::BlendMode::Opaque as u32
        {
            vertex.position = start;
        }
    }
}

fn clip_vertex(
    chunk: &mut [QuadVertex],
    original: &[QuadVertex; 4],
    index: usize,
    x: f32,
    y: f32,
    tx: f32,
    ty: f32,
) {
    const FLAG_COOLDOWN_SWIPE: u32 = 0x200;
    chunk[index].position = [x, y];
    if (chunk[index].flags & FLAG_COOLDOWN_SWIPE) == 0 {
        chunk[index].tex_coords = [
            lerp(original[0].tex_coords[0], original[1].tex_coords[0], tx),
            lerp(original[0].tex_coords[1], original[3].tex_coords[1], ty),
        ];
        chunk[index].local_uv = [
            lerp(original[0].local_uv[0], original[1].local_uv[0], tx),
            lerp(original[0].local_uv[1], original[3].local_uv[1], ty),
        ];
        if original[index].mask_tex_index != -1 || original[index].mask_tex_coords != [0.0, 0.0] {
            chunk[index].mask_tex_coords = [
                lerp(
                    original[0].mask_tex_coords[0],
                    original[1].mask_tex_coords[0],
                    tx,
                ),
                lerp(
                    original[0].mask_tex_coords[1],
                    original[3].mask_tex_coords[1],
                    ty,
                ),
            ];
        }
    }
}

fn inv_lerp(a: f32, b: f32, v: f32) -> f32 {
    let denom = b - a;
    if denom.abs() < f32::EPSILON {
        0.0
    } else {
        ((v - a) / denom).clamp(0.0, 1.0)
    }
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}
