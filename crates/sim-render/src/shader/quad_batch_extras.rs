use super::quad::{BlendMode, FrameQuadSnapshot, QuadBatch, QuadVertex, TextureRequest};
use iced::{Point, Rectangle, Size};

struct ThreeSliceParams<'a> {
    bounds: Rectangle,
    left_cap_width: f32,
    right_cap_width: f32,
    tex_width: f32,
    color: [f32; 4],
    tex_index: i32,
    blend_mode: BlendMode,
    /// Normalized V of top edge of source strip (0.0 = texture top).
    v_top: f32,
    /// Normalized V of bottom edge of source strip (1.0 = texture bottom).
    v_bottom: f32,
    /// Texture path (when known) used for path-keyed v_bottom overrides.
    path: Option<&'a str>,
}

pub struct ThreeSlicePathParams<'a> {
    pub bounds: Rectangle,
    pub left_cap_width: f32,
    pub right_cap_width: f32,
    pub path: &'a str,
    pub tex_width: f32,
    pub color: [f32; 4],
    pub blend_mode: BlendMode,
    pub v_top: f32,
    pub v_bottom: f32,
}

struct ThreeSliceLayout {
    left_x: f32,
    middle_x: f32,
    right_x: f32,
    middle_width: f32,
    left_uv: f32,
    right_uv_start: f32,
}

#[derive(Clone, Copy, Debug)]
struct UvCorner {
    position: [f32; 2],
    uv: [f32; 2],
}

fn clip_uv_triangle(triangle: [UvCorner; 3]) -> Vec<UvCorner> {
    let mut polygon = triangle.to_vec();
    for axis in 0..2 {
        polygon = clip_uv_edge(&polygon, axis, 0.0, true);
        polygon = clip_uv_edge(&polygon, axis, 1.0, false);
    }
    polygon
}

fn clip_uv_edge(polygon: &[UvCorner], axis: usize, edge: f32, lower: bool) -> Vec<UvCorner> {
    let inside = |corner: UvCorner| {
        if lower {
            corner.uv[axis] >= edge
        } else {
            corner.uv[axis] <= edge
        }
    };
    let mut result = Vec::new();
    let Some(&last) = polygon.last() else {
        return result;
    };
    let mut previous = last;
    for &current in polygon {
        if inside(previous) != inside(current) {
            result.push(intersect_uv_edge(previous, current, axis, edge));
        }
        if inside(current) {
            result.push(current);
        }
        previous = current;
    }
    result
}

fn intersect_uv_edge(a: UvCorner, b: UvCorner, axis: usize, edge: f32) -> UvCorner {
    let t = (edge - a.uv[axis]) / (b.uv[axis] - a.uv[axis]);
    let interpolate = |a: [f32; 2], b: [f32; 2]| std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t);
    let mut uv = interpolate(a.uv, b.uv);
    uv[axis] = edge;
    UvCorner {
        position: interpolate(a.position, b.position),
        uv,
    }
}

impl QuadBatch {
    /// Push a textured quad by path with explicit per-vertex UV coordinates.
    /// Used for rotated UV mappings (e.g., BackdropTemplateMixin edge textures).
    /// `uvs` is [TL, TR, BR, BL] with each entry being [u, v].
    pub fn push_textured_path_uv4(
        &mut self,
        bounds: Rectangle,
        uvs: [[f32; 2]; 4],
        path: &str,
        color: [f32; 4],
        blend_mode: BlendMode,
    ) {
        let positions = quad_positions(bounds);
        let corners = std::array::from_fn(|i| UvCorner {
            position: positions[i],
            uv: uvs[i],
        });
        if uvs.iter().flatten().any(|&v| !(0.0..=1.0).contains(&v)) {
            self.push_clipped_uv_quad(&corners, path, color, blend_mode);
        } else {
            self.push_uv_corners(corners, path, color, blend_mode);
        }
    }

    // Clip each source triangle against the unit texture square, retaining
    // interpolation of position and UV. Pad triangles to four vertices for
    // consumers that process the batch in quads (e.g. masking).
    fn push_clipped_uv_quad(
        &mut self,
        corners: &[UvCorner],
        path: &str,
        color: [f32; 4],
        blend: BlendMode,
    ) {
        for triangle in [
            [corners[0], corners[1], corners[2]],
            [corners[0], corners[2], corners[3]],
        ] {
            let clipped = clip_uv_triangle(triangle);
            for i in 1..clipped.len().saturating_sub(1) {
                self.push_uv_corners(
                    [clipped[0], clipped[i], clipped[i + 1], clipped[i + 1]],
                    path,
                    color,
                    blend,
                );
            }
        }
    }

    fn push_uv_corners(
        &mut self,
        corners: [UvCorner; 4],
        path: &str,
        color: [f32; 4],
        blend: BlendMode,
    ) {
        let start = self.vertices.len() as u32;
        for corner in corners {
            self.vertices.push(QuadVertex {
                position: corner.position,
                tex_coords: corner.uv,
                color,
                tex_index: -2,
                flags: blend as u32,
                local_uv: corner.uv,
                mask_tex_index: -1,
                mask_tex_coords: [0.0, 0.0],
            });
        }
        self.push_quad_indices(start);
        self.push_texture_request(path, start, 4);
    }

    /// Push a horizontal 3-slice texture with custom blend mode.
    pub fn push_three_slice_h_path_blend(&mut self, params: ThreeSlicePathParams<'_>) {
        if params.bounds.width <= params.left_cap_width + params.right_cap_width {
            self.push_textured_path(params.bounds, params.path, params.color, params.blend_mode);
            return;
        }

        let vertex_start = self.vertices.len() as u32;
        self.push_three_slice_quads(ThreeSliceParams {
            bounds: params.bounds,
            left_cap_width: params.left_cap_width,
            right_cap_width: params.right_cap_width,
            tex_width: params.tex_width,
            color: params.color,
            tex_index: -2,
            blend_mode: params.blend_mode,
            v_top: params.v_top,
            v_bottom: params.v_bottom,
            path: Some(params.path),
        });
        self.push_texture_request(params.path, vertex_start, 12);
    }

    /// Push a tiled texture filling the bounds.
    pub fn push_tiled(
        &mut self,
        bounds: Rectangle,
        tile_width: f32,
        tile_height: f32,
        tex_index: i32,
        color: [f32; 4],
    ) {
        self.for_each_tile(
            bounds,
            tile_width,
            tile_height,
            |batch, tile_bounds, tile_uvs| {
                batch.push_quad(tile_bounds, tile_uvs, color, tex_index, BlendMode::Alpha);
            },
        );
    }

    /// Push a tiled textured quad by path (for deferred texture loading).
    pub fn push_tiled_path(
        &mut self,
        bounds: Rectangle,
        tile_width: f32,
        tile_height: f32,
        path: &str,
        color: [f32; 4],
    ) {
        let vertex_start = self.vertices.len() as u32;
        let mut quad_count = 0u32;

        self.for_each_tile(
            bounds,
            tile_width,
            tile_height,
            |batch, tile_bounds, tile_uvs| {
                batch.push_quad(tile_bounds, tile_uvs, color, -2, BlendMode::Alpha);
                quad_count += 1;
            },
        );

        self.push_texture_request(path, vertex_start, quad_count * 4);
    }

    /// Push a rectangle border (4 edge quads).
    pub fn push_border(&mut self, bounds: Rectangle, thickness: f32, color: [f32; 4]) {
        for edge in border_rects(bounds, thickness) {
            self.push_solid(edge, color);
        }
    }

    /// Append all quads from another batch, adjusting indices.
    pub fn append(&mut self, other: &QuadBatch) {
        let base = self.vertices.len() as u32;
        self.vertices.extend_from_slice(&other.vertices);
        self.indices.extend(other.indices.iter().map(|i| i + base));
        self.extend_texture_requests(&other.texture_requests, base, false);
        self.extend_texture_requests(&other.mask_texture_requests, base, true);
    }

    /// OR extra flag bits into the last `count` vertices.
    pub fn set_extra_flags(&mut self, count: usize, extra: u32) {
        let start = self.vertices.len() - count;
        for v in &mut self.vertices[start..] {
            v.flags |= extra;
        }
    }

    /// Take a snapshot of quads added since the given offsets.
    pub fn take_snapshot_since(
        &self,
        vert_start: usize,
        idx_start: usize,
        tex_start: usize,
        mask_start: usize,
    ) -> FrameQuadSnapshot {
        let base = vert_start as u32;
        FrameQuadSnapshot {
            vertices: self.vertices[vert_start..].to_vec(),
            indices: self.indices[idx_start..]
                .iter()
                .map(|&i| i - base)
                .collect(),
            texture_requests: self.snapshot_requests(&self.texture_requests[tex_start..], base),
            mask_texture_requests: self
                .snapshot_requests(&self.mask_texture_requests[mask_start..], base),
        }
    }

    /// Append a cached frame snapshot, adjusting indices and offsets.
    pub fn append_snapshot(&mut self, snap: &FrameQuadSnapshot) {
        if snap.vertices.is_empty() {
            return;
        }

        let base = self.vertices.len() as u32;
        self.vertices.extend_from_slice(&snap.vertices);
        self.indices.extend(snap.indices.iter().map(|&i| i + base));
        self.extend_texture_requests(&snap.texture_requests, base, false);
        self.extend_texture_requests(&snap.mask_texture_requests, base, true);
    }

    fn push_three_slice_quads(&mut self, params: ThreeSliceParams) {
        let layout = three_slice_layout(&params);

        self.push_three_slice_segment(
            &params,
            layout.left_x,
            params.left_cap_width,
            0.0,
            layout.left_uv,
        );
        self.push_three_slice_segment(
            &params,
            layout.middle_x,
            layout.middle_width,
            layout.left_uv,
            layout.right_uv_start - layout.left_uv,
        );
        self.push_three_slice_segment(
            &params,
            layout.right_x,
            params.right_cap_width,
            layout.right_uv_start,
            1.0 - layout.right_uv_start,
        );
    }

    fn push_three_slice_segment(
        &mut self,
        params: &ThreeSliceParams,
        dest_x: f32,
        dest_width: f32,
        uv_x: f32,
        uv_width: f32,
    ) {
        let v_bottom = three_slice_v_bottom(params.path, params.v_bottom);
        let v_height = v_bottom - params.v_top;
        self.push_quad(
            Rectangle::new(
                Point::new(dest_x, params.bounds.y),
                Size::new(dest_width, params.bounds.height),
            ),
            Rectangle::new(
                Point::new(uv_x, params.v_top),
                Size::new(uv_width, v_height),
            ),
            params.color,
            params.tex_index,
            params.blend_mode,
        );
    }

    fn for_each_tile<F>(&mut self, bounds: Rectangle, tile_width: f32, tile_height: f32, mut f: F)
    where
        F: FnMut(&mut Self, Rectangle, Rectangle),
    {
        let max_y = bounds.y + bounds.height;
        let max_x = bounds.x + bounds.width;
        let mut y = bounds.y;

        while y < max_y {
            let h = (max_y - y).min(tile_height);
            let v_ratio = h / tile_height;
            let mut x = bounds.x;

            while x < max_x {
                let w = (max_x - x).min(tile_width);
                let u_ratio = w / tile_width;
                let tile_bounds = Rectangle::new(Point::new(x, y), Size::new(w, h));
                let tile_uvs = Rectangle::new(Point::ORIGIN, Size::new(u_ratio, v_ratio));
                f(self, tile_bounds, tile_uvs);
                x += tile_width;
            }

            y += tile_height;
        }
    }

    fn push_quad_indices(&mut self, base_index: u32) {
        self.indices.extend_from_slice(&[
            base_index,
            base_index + 1,
            base_index + 2,
            base_index,
            base_index + 2,
            base_index + 3,
        ]);
    }

    fn push_texture_request(&mut self, path: &str, vertex_start: u32, vertex_count: u32) {
        self.texture_requests
            .push(TextureRequest::new(path, vertex_start, vertex_count));
    }

    fn extend_texture_requests(&mut self, requests: &[TextureRequest], base: u32, is_mask: bool) {
        let target = if is_mask {
            &mut self.mask_texture_requests
        } else {
            &mut self.texture_requests
        };

        target.extend(
            requests
                .iter()
                .map(|req| req.with_vertex_start(req.vertex_start + base)),
        );
    }

    fn snapshot_requests(&self, requests: &[TextureRequest], base: u32) -> Vec<TextureRequest> {
        requests
            .iter()
            .map(|r| r.with_vertex_start(r.vertex_start - base))
            .collect()
    }
}

fn quad_positions(bounds: Rectangle) -> [[f32; 2]; 4] {
    [
        [bounds.x, bounds.y],
        [bounds.x + bounds.width, bounds.y],
        [bounds.x + bounds.width, bounds.y + bounds.height],
        [bounds.x, bounds.y + bounds.height],
    ]
}

fn three_slice_layout(params: &ThreeSliceParams) -> ThreeSliceLayout {
    ThreeSliceLayout {
        left_x: params.bounds.x,
        middle_x: params.bounds.x + params.left_cap_width,
        right_x: params.bounds.x + params.bounds.width - params.right_cap_width,
        middle_width: params.bounds.width - params.left_cap_width - params.right_cap_width,
        left_uv: params.left_cap_width / params.tex_width,
        right_uv_start: 1.0 - (params.right_cap_width / params.tex_width),
    }
}

fn three_slice_v_bottom(path: Option<&str>, fallback: f32) -> f32 {
    match path {
        Some("Interface/Buttons/UI-Panel-Button-Up")
        | Some("Interface\\Buttons\\UI-Panel-Button-Up")
        | Some("Interface/Buttons/UI-Panel-Button-Highlight")
        | Some("Interface\\Buttons\\UI-Panel-Button-Highlight") => 22.0 / 32.0,
        _ => fallback,
    }
}

fn border_rects(bounds: Rectangle, thickness: f32) -> [Rectangle; 4] {
    [
        Rectangle::new(
            Point::new(bounds.x, bounds.y),
            Size::new(bounds.width, thickness),
        ),
        Rectangle::new(
            Point::new(bounds.x, bounds.y + bounds.height - thickness),
            Size::new(bounds.width, thickness),
        ),
        Rectangle::new(
            Point::new(bounds.x, bounds.y + thickness),
            Size::new(thickness, bounds.height - thickness * 2.0),
        ),
        Rectangle::new(
            Point::new(bounds.x + bounds.width - thickness, bounds.y + thickness),
            Size::new(thickness, bounds.height - thickness * 2.0),
        ),
    ]
}
