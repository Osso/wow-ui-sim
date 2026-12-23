use iced::Rectangle;

use wow_ui_sim::render::{QuadBatch, QuadVertex, TextureRequest};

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
    let index_start = batch.indices.iter().position(|&i| i as usize >= start);
    let Some(index_start) = index_start else {
        return;
    };
    let indices = batch.indices.split_off(index_start);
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

fn inside(v: &QuadVertex, (axis, limit, greater): (usize, f32, bool)) -> bool {
    if greater {
        v.position[axis] >= limit
    } else {
        v.position[axis] <= limit
    }
}

fn clip_polygon(points: &[QuadVertex], edge: (usize, f32, bool)) -> Vec<QuadVertex> {
    let mut result = Vec::new();
    let Some(&last) = points.last() else {
        return result;
    };
    let mut previous = last;
    for &current in points {
        if inside(&previous, edge) != inside(&current, edge) {
            let (axis, limit, _) = edge;
            let fraction = (limit - previous.position[axis])
                / (current.position[axis] - previous.position[axis]);
            result.push(interpolate_vertex(previous, current, fraction));
        }
        if inside(&current, edge) {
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
    from
}

fn append_clipped_triangle(batch: &mut QuadBatch, source: u32, vertices: [QuadVertex; 3]) {
    let start = batch.vertices.len() as u32;
    batch.vertices.extend(vertices);
    batch.vertices.push(vertices[2]);
    batch
        .indices
        .extend([start, start + 1, start + 2, start, start + 2, start + 3]);
    extend_texture_request(&mut batch.texture_requests, source, start);
    extend_texture_request(&mut batch.mask_texture_requests, source, start);
}

fn extend_texture_request(requests: &mut Vec<TextureRequest>, source: u32, start: u32) {
    if let Some(request) = requests
        .iter()
        .find(|r| source >= r.vertex_start && source - r.vertex_start < r.vertex_count)
    {
        let mut copy = request.with_vertex_start(start);
        copy.vertex_count = 4;
        requests.push(copy);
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
