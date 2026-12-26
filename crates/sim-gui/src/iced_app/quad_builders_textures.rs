use iced::{Point, Rectangle, Size};
use std::borrow::Cow;

use wow_ui_sim::atlas::{AtlasSliceMode, get_atlas_slice_info};
use wow_ui_sim::render::{BlendMode, QuadBatch, QuadVertex};
use wow_ui_sim::widget::{
    Color, Frame, Gradient, WidgetRegistry, WidgetType, texture_alpha_byte, texture_alpha_from_byte,
};

use super::super::slice_render::{
    StretchSliceRender, TextureUvs, TexturedSlice, ThreeSliceRender, TileSliceRender,
    emit_stretch_slice_atlas, emit_three_slice_h_atlas, emit_tile_slice_atlas,
};
use super::super::statusbar::StatusBarFill;
use super::super::tiling::{emit_tiled_texture, has_uv_repeat};
use super::clipping::{uv_outside_unit, wrap_texture_uvs};
use super::sampling::{apply_texture_sampling, border_code};

const TEXTURE_SLICE_MODE_STRETCHED: i32 = 0;
const TEXTURE_SLICE_MODE_TILED: i32 = 1;

/// Build quads for a Texture widget, optionally clipped by a StatusBar fill.
pub(crate) fn build_texture_quads(
    batch: &mut QuadBatch,
    bounds: Rectangle,
    f: &wow_ui_sim::widget::Frame,
    bar_fill: Option<&StatusBarFill>,
    alpha: f32,
) {
    let start = batch.vertices.len();
    emit_texture_geometry(batch, bounds, f, bar_fill, alpha);
    for vertex in &mut batch.vertices[start..] {
        vertex.flags = (vertex.flags & !0xff) | f.blend_mode as u32;
    }
    if let Some(offsets) = f.vertex_offsets {
        deform_texture(
            &mut batch.vertices[start..],
            bounds,
            offsets,
            f.effective_scale,
        );
    }
    if f.rotation != 0.0 {
        let region = apply_bar_fill(bounds, bar_fill);
        rotate_texture(&mut batch.vertices[start..], region, f);
    }
}

fn has_border_wrap(frame: &Frame) -> bool {
    frame
        .wrap_modes
        .into_iter()
        .any(|m| border_code(m).is_some())
}

/// Whether a texture can draw triangles that are not axis-aligned rects:
/// after rotation, vertex offsets, the split at wrapped UVs or the split of a
/// border wrap mode.
pub(crate) fn texture_is_deformed(frame: &Frame) -> bool {
    let wrapped = || {
        let uvs = region_uv_quad(frame);
        uvs.into_iter().flatten().any(uv_outside_unit) && !has_uv_repeat(frame)
    };
    frame.widget_type == WidgetType::Texture
        && (frame.rotation != 0.0
            || frame.vertex_offsets.is_some()
            || has_border_wrap(frame)
            || wrapped())
}

/// Turn the drawn vertices about the normalized pivot. The native formula is
/// y-up with a positive angle counter-clockwise; screen y points down.
fn rotate_texture(
    vertices: &mut [wow_ui_sim::render::QuadVertex],
    bounds: Rectangle,
    frame: &Frame,
) {
    let (sin, cos) = frame.rotation.sin_cos();
    let (point_x, point_y) = frame.rotation_point;
    let center_x = bounds.x + point_x * bounds.width;
    let center_y = bounds.y + (1.0 - point_y) * bounds.height;
    for vertex in vertices {
        let dx = vertex.position[0] - center_x;
        let dy = vertex.position[1] - center_y;
        vertex.position = [
            center_x + dx * cos + dy * sin,
            center_y - dx * sin + dy * cos,
        ];
    }
}

pub(crate) fn texture_render_alpha(frame: &Frame, registry: &WidgetRegistry, alpha: f32) -> f32 {
    if frame.gradient.is_none() {
        return alpha;
    }
    if frame.ignore_parent_alpha {
        return 1.0;
    }
    frame
        .parent_id
        .and_then(|id| registry.get(id))
        .map_or(1.0, |parent| parent.effective_alpha)
}

fn deform_texture(
    vertices: &mut [wow_ui_sim::render::QuadVertex],
    bounds: Rectangle,
    offsets: [(f32, f32); 4],
    scale: f32,
) {
    if bounds.width <= 0.0 || bounds.height <= 0.0 {
        return;
    }
    for vertex in vertices {
        let u = (vertex.position[0] - bounds.x) / bounds.width;
        let v = (vertex.position[1] - bounds.y) / bounds.height;
        let weights = [(1.0 - u) * (1.0 - v), (1.0 - u) * v, u * (1.0 - v), u * v];
        for ((x, y), weight) in offsets.into_iter().zip(weights) {
            vertex.position[0] += x * weight * scale;
            vertex.position[1] -= y * weight * scale;
        }
    }
}

fn emit_texture_geometry(
    batch: &mut QuadBatch,
    bounds: Rectangle,
    f: &wow_ui_sim::widget::Frame,
    bar_fill: Option<&StatusBarFill>,
    alpha: f32,
) {
    if let Some(ref ns) = f.nine_slice_atlas {
        super::super::nine_slice::emit_nine_slice_atlas(batch, bounds, ns, alpha);
        return;
    }

    let tint = resolve_tint(f, bar_fill, alpha);

    if let Some(color) = f.color_texture {
        emit_color_texture(batch, bounds, f, bar_fill, tint, alpha, color);
        return;
    }

    let Some(tex_path) = resolve_texture_path(f) else {
        emit_bar_fill_fallback(batch, bar_fill, bounds, alpha);
        return;
    };
    let vertex_start = batch.vertices.len();
    emit_textured_quad(batch, bounds, f, bar_fill, tex_path.as_ref(), tint, alpha);
    wrap_texture_uvs(batch, vertex_start, f.wrap_modes);
    apply_texture_sampling(batch, vertex_start, f.wrap_modes, f.nearest_filter);
    apply_texture_effects(batch, vertex_start, bounds, f, alpha);
}

fn apply_texture_effects(
    batch: &mut QuadBatch,
    vertex_start: usize,
    bounds: Rectangle,
    f: &wow_ui_sim::widget::Frame,
    alpha: f32,
) {
    if f.desaturated {
        apply_desaturate_flag(batch, vertex_start);
    }
    if let Some(gradient) = &f.gradient {
        let gradient = scale_gradient_alpha(*gradient, alpha);
        apply_image_gradient(batch, vertex_start, bounds, &gradient);
    }
}

fn emit_color_texture(
    batch: &mut QuadBatch,
    bounds: Rectangle,
    f: &wow_ui_sim::widget::Frame,
    bar_fill: Option<&StatusBarFill>,
    tint: [f32; 4],
    alpha: f32,
    color: wow_ui_sim::widget::Color,
) {
    let fill_bounds = apply_bar_fill(bounds, bar_fill);
    if let Some(ref grad) = f.gradient {
        let gradient = scale_gradient_alpha(*grad, alpha);
        push_gradient_quad(batch, fill_bounds, color, &gradient, tint);
    } else {
        batch.push_solid(
            fill_bounds,
            [
                color.r * tint[0],
                color.g * tint[1],
                color.b * tint[2],
                color.a * alpha,
            ],
        );
    }
}

fn resolve_texture_path(f: &wow_ui_sim::widget::Frame) -> Option<Cow<'_, str>> {
    if let Some(path) = f.texture.as_deref() {
        return Some(Cow::Borrowed(path));
    }

    let file_data_id = u32::try_from(f.texture_file_data_id?).ok()?;
    let Some(path) = wow_ui_sim::manifest_interface_data::get_texture_path(file_data_id) else {
        return wow_ui_sim::texture::file_data_id_texture_path(file_data_id).map(Cow::Owned);
    };
    Some(Cow::Owned(format!(
        "Interface\\{}",
        path.replace('/', "\\")
    )))
}

/// Compute the vertex color tint from vertex_color and bar fill override.
fn resolve_tint(
    f: &wow_ui_sim::widget::Frame,
    bar_fill: Option<&StatusBarFill>,
    alpha: f32,
) -> [f32; 4] {
    if let Some(fill) = bar_fill
        && let Some(c) = &fill.color
    {
        return [c.r, c.g, c.b, c.a * alpha];
    }
    let vc = f.vertex_color.map(|color| color.tint());
    [
        vc.map_or(1.0, |c| c.r),
        vc.map_or(1.0, |c| c.g),
        vc.map_or(1.0, |c| c.b),
        vc.map_or(1.0, |c| c.a) * alpha,
    ]
}

/// Emit a solid color quad when no texture path exists but a bar fill has a color.
fn emit_bar_fill_fallback(
    batch: &mut QuadBatch,
    bar_fill: Option<&StatusBarFill>,
    bounds: Rectangle,
    alpha: f32,
) {
    if let Some(fill) = bar_fill
        && let Some(c) = &fill.color
    {
        let fill_bounds = apply_bar_fill(bounds, bar_fill);
        batch.push_solid(fill_bounds, [c.r, c.g, c.b, c.a * alpha]);
    }
}

/// Emit a gradient quad with per-vertex colors (VERTICAL or HORIZONTAL).
fn push_gradient_quad(
    batch: &mut QuadBatch,
    bounds: Rectangle,
    base: wow_ui_sim::widget::Color,
    grad: &wow_ui_sim::widget::Gradient,
    tint: [f32; 4],
) {
    let min = tinted_gradient_color(base, grad.min_color, tint);
    let max = tinted_gradient_color(base, grad.max_color, tint);
    let (top_color, bottom_color) = if grad.vertical {
        (max, min)
    } else {
        (min, min)
    };
    let colors = if grad.vertical {
        [top_color, top_color, bottom_color, bottom_color]
    } else {
        let right = max;
        let left = min;
        [left, right, right, left]
    };
    batch.push_gradient(bounds, colors);
}

fn scale_gradient_alpha(mut gradient: Gradient, parent_alpha: f32) -> Gradient {
    let parent = u16::from(texture_alpha_byte(parent_alpha));
    for endpoint in [&mut gradient.min_color, &mut gradient.max_color] {
        let byte = u16::from(texture_alpha_byte(endpoint.a));
        endpoint.a = texture_alpha_from_byte((byte * parent / 255) as u8);
    }
    gradient
}

fn tinted_gradient_color(base: Color, stop: Color, tint: [f32; 4]) -> [f32; 4] {
    [
        base.r * stop.r * tint[0],
        base.g * stop.g * tint[1],
        base.b * stop.b * tint[2],
        stop.a,
    ]
}

/// Multiply an image texture's tint by a gradient over the original region bounds.
fn apply_image_gradient(
    batch: &mut QuadBatch,
    vertex_start: usize,
    bounds: Rectangle,
    gradient: &wow_ui_sim::widget::Gradient,
) {
    if bounds.width <= 0.0 || bounds.height <= 0.0 {
        return;
    }
    let (start, end) = if gradient.vertical {
        (gradient.max_color, gradient.min_color)
    } else {
        (gradient.min_color, gradient.max_color)
    };
    let start = [start.r, start.g, start.b, start.a];
    let end = [end.r, end.g, end.b, end.a];
    for vertex in &mut batch.vertices[vertex_start..] {
        let horizontal = ((vertex.position[0] - bounds.x) / bounds.width).clamp(0.0, 1.0);
        let vertical = ((vertex.position[1] - bounds.y) / bounds.height).clamp(0.0, 1.0);
        let fraction = if gradient.vertical {
            vertical
        } else {
            horizontal
        };
        for channel in 0..3 {
            vertex.color[channel] *= start[channel] + (end[channel] - start[channel]) * fraction;
        }
        vertex.color[3] = start[3] + (end[3] - start[3]) * fraction;
    }
}

/// Emit a textured quad with atlas cropping, three-slice and tiling.
fn emit_textured_quad(
    batch: &mut QuadBatch,
    bounds: Rectangle,
    f: &wow_ui_sim::widget::Frame,
    bar_fill: Option<&StatusBarFill>,
    tex_path: &str,
    tint: [f32; 4],
    alpha: f32,
) {
    if emit_explicit_texture_slice(batch, bounds, f, bar_fill, tex_path, tint) {
        return;
    }
    if let Some(fill) = bar_fill
        && let Some(uv4) = rotated_quad_uvs(f)
    {
        let fill_bounds = apply_bar_fill(bounds, bar_fill);
        let cropped_uv4 = clip_bar_quad_uvs(uv4, fill);
        let atlas_uv4 = map_quad_into_atlas(cropped_uv4, f.atlas_tex_coords);
        let (effective_path, effective_uv4) =
            remap_atlas_crop_uv4(tex_path, atlas_uv4, f.atlas_tex_coords);
        batch.push_textured_path_uv4(
            fill_bounds,
            effective_uv4,
            &effective_path,
            tint,
            f.blend_mode,
        );
        return;
    }

    if bar_fill.is_none()
        && let Some(uv4) = single_quad_uvs(f)
    {
        let (effective_path, effective_uv4) =
            remap_atlas_crop_uv4(tex_path, uv4, f.atlas_tex_coords);
        batch.push_textured_path_uv4(bounds, effective_uv4, &effective_path, tint, f.blend_mode);
        return;
    }

    let (fill_bounds, fill_uvs) = apply_bar_fill_with_uvs(bounds, f.tex_coords, bar_fill);
    let (effective_path, effective_uvs) = remap_atlas_crop(tex_path, fill_uvs, f.atlas_tex_coords);
    emit_texture_fill(
        batch,
        fill_bounds,
        effective_uvs,
        &effective_path,
        f,
        tint,
        alpha,
    );
}

fn emit_explicit_texture_slice(
    batch: &mut QuadBatch,
    bounds: Rectangle,
    frame: &wow_ui_sim::widget::Frame,
    bar_fill: Option<&StatusBarFill>,
    tex_path: &str,
    tint: [f32; 4],
) -> bool {
    if bar_fill.is_some() {
        return false;
    }
    let supported = |slice: &TextureSlice| {
        slice_margins_supported(slice.margins)
            && slice_dimensions_fit(bounds, slice.margins, slice.source_size)
    };
    let Some(slice) = texture_slice(frame).filter(supported) else {
        return false;
    };
    let (path, _) = remap_atlas_crop(tex_path, None, frame.atlas_tex_coords);
    emit_mapped_texture_slice(batch, bounds, frame, slice, &path, tint)
}

/// The slice grid covers the whole texture or atlas entry. SetTexCoord maps
/// that grid through its UV quad and does not change the margins.
fn emit_mapped_texture_slice(
    batch: &mut QuadBatch,
    bounds: Rectangle,
    frame: &wow_ui_sim::widget::Frame,
    slice: TextureSlice,
    path: &str,
    tint: [f32; 4],
) -> bool {
    let TextureSlice {
        margins,
        mode,
        source_size,
    } = slice;
    let quad = region_uv_quad(frame);
    let crop = upright_crop(quad);
    let texture = TexturedSlice {
        path,
        uvs: crop.unwrap_or(FULL_UVS),
        isolate_tiles: crop.is_some(),
        tint,
        blend: frame.blend_mode,
    };
    let start = batch.vertices.len();
    let emitted =
        emit_explicit_texture_slice_mode(batch, mode, bounds, texture, margins, source_size);
    if crop.is_none() {
        map_slice_uvs(&mut batch.vertices[start..], frame, quad);
    }
    emitted
}

/// A border wrap measures its edge distance from the mapped UVs.
fn map_slice_uvs(
    vertices: &mut [QuadVertex],
    frame: &wow_ui_sim::widget::Frame,
    quad: [[f32; 2]; 4],
) {
    map_uvs_through_quad(vertices, quad);
    if has_border_wrap(frame) {
        follow_tex_coords(vertices);
    }
}

/// A border wrap mode takes the distance to the file edge from `local_uv`, so
/// it has to name the same texels as `tex_coords`.
fn follow_tex_coords(vertices: &mut [wow_ui_sim::render::QuadVertex]) {
    for vertex in vertices {
        vertex.local_uv = vertex.tex_coords;
    }
}

const FULL_UVS: TextureUvs = (0.0, 1.0, 0.0, 1.0);

struct TextureSlice {
    /// Left, right, top, bottom.
    margins: (f32, f32, f32, f32),
    mode: i32,
    source_size: (f32, f32),
}

/// Slice state of a texture. Atlas slice metadata without an eight-corner
/// SetTexCoord keeps its own path in `emit_texture_fill`.
fn texture_slice(frame: &wow_ui_sim::widget::Frame) -> Option<TextureSlice> {
    let margins = frame.texture_slice_margins;
    let explicit = margins != (0.0, 0.0, 0.0, 0.0);
    if !explicit && frame.tex_coords_quad.is_none() {
        return None;
    }
    let (margins, mode) = if explicit {
        (margins, frame.texture_slice_mode)
    } else {
        atlas_slice_margins(frame.atlas.as_deref()?)?
    };
    Some(TextureSlice {
        margins,
        mode,
        source_size: slice_source_size(frame)?,
    })
}

/// Size in texels that the slice grid covers: the atlas entry or the whole texture.
pub(in crate::iced_app) fn slice_source_size(
    frame: &wow_ui_sim::widget::Frame,
) -> Option<(f32, f32)> {
    match frame.atlas.as_deref() {
        Some(name) => {
            let lookup = wow_ui_sim::atlas::get_render_atlas_info(name)?;
            // A texel count: an atlas size with a fraction is cut.
            Some((lookup.width().trunc(), lookup.height().trunc()))
        }
        None => frame
            .texture_source_dimensions
            .map(|(width, height)| (width as f32, height as f32)),
    }
}

fn atlas_slice_margins(atlas_name: &str) -> Option<((f32, f32, f32, f32), i32)> {
    let slice = get_atlas_slice_info(atlas_name)?;
    let margins = (
        slice.left as f32,
        slice.right as f32,
        slice.top as f32,
        slice.bottom as f32,
    );
    let mode = match slice.mode {
        AtlasSliceMode::Stretch => TEXTURE_SLICE_MODE_STRETCHED,
        AtlasSliceMode::Tile => TEXTURE_SLICE_MODE_TILED,
    };
    Some((margins, mode))
}

/// Corner UVs (TL, TR, BR, BL) relative to the texture or its atlas entry.
fn region_uv_quad(frame: &wow_ui_sim::widget::Frame) -> [[f32; 2]; 4] {
    if let Some(raw) = frame.tex_coords_quad {
        return [
            [raw[0], raw[1]],
            [raw[4], raw[5]],
            [raw[6], raw[7]],
            [raw[2], raw[3]],
        ];
    }
    let (region_left, region_right, region_top, region_bottom) =
        frame.atlas_tex_coords.unwrap_or(FULL_UVS);
    let (width, height) = (region_right - region_left, region_bottom - region_top);
    let (left, right, top, bottom) = match frame.tex_coords {
        Some((left, right, top, bottom)) if width > 0.0 && height > 0.0 => (
            (left - region_left) / width,
            (right - region_left) / width,
            (top - region_top) / height,
            (bottom - region_top) / height,
        ),
        _ => FULL_UVS,
    };
    [[left, top], [right, top], [right, bottom], [left, bottom]]
}

/// The quad as a crop rect when it is upright, not mirrored and inside the texture.
fn upright_crop([tl, tr, br, bl]: [[f32; 2]; 4]) -> Option<TextureUvs> {
    let upright = tl[0] == bl[0] && tr[0] == br[0] && tl[1] == tr[1] && bl[1] == br[1];
    let inside = tl[0] >= 0.0 && tl[1] >= 0.0 && br[0] <= 1.0 && br[1] <= 1.0;
    (upright && inside && br[0] > tl[0] && br[1] > tl[1]).then_some((tl[0], br[0], tl[1], br[1]))
}

/// Treat each vertex UV as a position in the unit square and move it into `quad`.
fn map_uvs_through_quad(
    vertices: &mut [wow_ui_sim::render::QuadVertex],
    [tl, tr, br, bl]: [[f32; 2]; 4],
) {
    for vertex in vertices {
        let [u, v] = vertex.tex_coords;
        let weights = [(1.0 - u) * (1.0 - v), u * (1.0 - v), u * v, (1.0 - u) * v];
        vertex.tex_coords = std::array::from_fn(|axis| {
            [tl, tr, br, bl]
                .iter()
                .zip(weights)
                .map(|(corner, weight)| corner[axis] * weight)
                .sum()
        });
    }
}

fn slice_margins_supported((left, right, top, bottom): (f32, f32, f32, f32)) -> bool {
    [left, right, top, bottom]
        .into_iter()
        .all(|margin| margin.is_finite() && margin >= 0.0)
}

fn slice_dimensions_fit(
    bounds: Rectangle,
    (left_px, right_px, top_px, bottom_px): (f32, f32, f32, f32),
    (width, height): (f32, f32),
) -> bool {
    let source_is_valid = width > 0.0 && height > 0.0;
    let source_has_center = width > left_px + right_px && height > top_px + bottom_px;
    let destination_has_center =
        bounds.width > left_px + right_px && bounds.height > top_px + bottom_px;
    source_is_valid && source_has_center && destination_has_center
}

fn emit_explicit_texture_slice_mode(
    batch: &mut QuadBatch,
    mode: i32,
    bounds: Rectangle,
    texture: TexturedSlice<'_>,
    (left_px, right_px, top_px, bottom_px): (f32, f32, f32, f32),
    (width, height): (f32, f32),
) -> bool {
    match mode {
        TEXTURE_SLICE_MODE_STRETCHED => {
            emit_stretch_slice_atlas(
                batch,
                StretchSliceRender {
                    bounds,
                    texture,
                    left_px,
                    top_px,
                    right_px,
                    bottom_px,
                    atlas_width_px: width,
                    atlas_height_px: height,
                },
            );
            true
        }
        TEXTURE_SLICE_MODE_TILED => {
            emit_tile_slice_atlas(
                batch,
                TileSliceRender {
                    bounds,
                    texture,
                    left_px,
                    top_px,
                    right_px,
                    bottom_px,
                    atlas_width_px: width,
                    atlas_height_px: height,
                },
            );
            true
        }
        _ => false,
    }
}

/// Explicit 8-arg SetTexCoord values describe one quad (TL, TR, BR, BL),
/// including axis-aligned crops and mirrors. Texture wrap flags do not add
/// repeats to a crop inside [0, 1]; BackdropTemplate corners rely on this
/// when their rendered size differs from their stored size due to UI scale.
/// Axis-aligned UV repeats are handled separately; rotated UVs retain their mapping.
fn explicit_quad_uvs(f: &wow_ui_sim::widget::Frame) -> Option<[[f32; 2]; 4]> {
    let raw = f.tex_coords_quad?;
    if has_uv_repeat(f) {
        return None;
    }
    let tl = [raw[0], raw[1]];
    let bl = [raw[2], raw[3]];
    let tr = [raw[4], raw[5]];
    let br = [raw[6], raw[7]];
    Some([tl, tr, br, bl])
}

/// Corner UVs for the single-quad path without a status-bar fill. On a
/// plain file texture every explicit quad qualifies. On an atlas slot only
/// a rotated quad does: an axis-aligned one keeps the rect path, which
/// already maps `tex_coords` into the slot and honours slice modes.
fn single_quad_uvs(f: &wow_ui_sim::widget::Frame) -> Option<[[f32; 2]; 4]> {
    if f.atlas_tex_coords.is_none() {
        explicit_quad_uvs(f)
    } else {
        rotated_quad_uvs(f)
    }
}

/// Returns the 4 corner UVs (TL, TR, BR, BL) when the frame has an 8-arg
/// SetTexCoord that can't be represented as an axis-aligned rect. Excludes
/// axis-aligned UV-repeat tiling, which is handled separately.
fn rotated_quad_uvs(f: &wow_ui_sim::widget::Frame) -> Option<[[f32; 2]; 4]> {
    let [tl, tr, br, bl] = explicit_quad_uvs(f)?;
    let axis_aligned = (tl[0] - bl[0]).abs() < f32::EPSILON
        && (tr[0] - br[0]).abs() < f32::EPSILON
        && (tl[1] - tr[1]).abs() < f32::EPSILON
        && (bl[1] - br[1]).abs() < f32::EPSILON;
    if axis_aligned {
        return None;
    }
    Some([tl, tr, br, bl])
}

fn clip_bar_quad_uvs(uv4: [[f32; 2]; 4], fill: &StatusBarFill) -> [[f32; 2]; 4] {
    let (start, end) = if fill.reverse {
        (1.0 - fill.fraction, 1.0)
    } else {
        (0.0, fill.fraction)
    };
    let interpolate = |a: [f32; 2], b: [f32; 2], fraction: f32| {
        [
            a[0] + (b[0] - a[0]) * fraction,
            a[1] + (b[1] - a[1]) * fraction,
        ]
    };
    if fill.vertical {
        let (top, bottom) = if fill.reverse {
            (0.0, fill.fraction)
        } else {
            (1.0 - fill.fraction, 1.0)
        };
        [
            interpolate(uv4[0], uv4[3], top),
            interpolate(uv4[1], uv4[2], top),
            interpolate(uv4[1], uv4[2], bottom),
            interpolate(uv4[0], uv4[3], bottom),
        ]
    } else {
        [
            interpolate(uv4[0], uv4[1], start),
            interpolate(uv4[0], uv4[1], end),
            interpolate(uv4[3], uv4[2], end),
            interpolate(uv4[3], uv4[2], start),
        ]
    }
}

fn map_quad_into_atlas(uv4: [[f32; 2]; 4], atlas: Option<(f32, f32, f32, f32)>) -> [[f32; 2]; 4] {
    let Some((left, right, top, bottom)) = atlas else {
        return uv4;
    };
    uv4.map(|[u, v]| [left + u * (right - left), top + v * (bottom - top)])
}

/// Apply atlas-slot cropping to 4-corner UVs. Returns the rewritten path
/// (with `@crop:` key when the texture is a sub-region) and corner UVs in
/// [0,1] of the slot's local space.
fn remap_atlas_crop_uv4(
    tex_path: &str,
    uv4: [[f32; 2]; 4],
    atlas_tex_coords: Option<TextureUvs>,
) -> (String, [[f32; 2]; 4]) {
    let Some((cl, cr, ct, cb)) = atlas_tex_coords else {
        return (tex_path.to_string(), uv4);
    };
    let is_full = (cl - 0.0).abs() < 0.001
        && (cr - 1.0).abs() < 0.001
        && (ct - 0.0).abs() < 0.001
        && (cb - 1.0).abs() < 0.001;
    if is_full {
        return (tex_path.to_string(), uv4);
    }
    let crop_key = format!("{tex_path}@crop:{cl:.6},{cr:.6},{ct:.6},{cb:.6}");
    let cw = cr - cl;
    let ch = cb - ct;
    if cw <= 0.0 || ch <= 0.0 {
        return (crop_key, [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]]);
    }
    let remapped = uv4.map(|[u, v]| [(u - cl) / cw, (v - ct) / ch]);
    (crop_key, remapped)
}

fn emit_texture_fill(
    batch: &mut QuadBatch,
    fill_bounds: Rectangle,
    effective_uvs: Option<TextureUvs>,
    effective_path: &str,
    f: &wow_ui_sim::widget::Frame,
    tint: [f32; 4],
    alpha: f32,
) {
    let Some(uvs) = effective_uvs else {
        batch.push_textured_path(fill_bounds, &effective_path, tint, f.blend_mode);
        return;
    };

    let texture = TexturedSlice {
        path: effective_path,
        uvs,
        isolate_tiles: true,
        tint,
        blend: f.blend_mode,
    };

    if emit_specialized_textured_fill(batch, fill_bounds, f, texture) {
        return;
    }

    emit_basic_textured_fill(batch, fill_bounds, texture, f, alpha);
}

fn emit_specialized_textured_fill(
    batch: &mut QuadBatch,
    fill_bounds: Rectangle,
    f: &wow_ui_sim::widget::Frame,
    texture: TexturedSlice<'_>,
) -> bool {
    if let Some(render) = stretch_slice_render(f, fill_bounds, texture) {
        emit_stretch_slice_atlas(batch, render);
        return true;
    }

    if let Some(render) = tile_slice_render(f, fill_bounds, texture) {
        emit_tile_slice_atlas(batch, render);
        return true;
    }

    if let Some(render) = three_slice_render(f, fill_bounds, texture) {
        emit_three_slice_h_atlas(batch, render);
        return true;
    }

    false
}

fn stretch_slice_render<'a>(
    f: &wow_ui_sim::widget::Frame,
    bounds: Rectangle,
    texture: TexturedSlice<'a>,
) -> Option<StretchSliceRender<'a>> {
    let atlas_name = f.atlas.as_deref()?;
    let slice = get_atlas_slice_info(atlas_name)?;
    if slice.mode != AtlasSliceMode::Stretch {
        return None;
    }

    if bounds.width <= (slice.left + slice.right) as f32
        || bounds.height <= (slice.top + slice.bottom) as f32
    {
        return None;
    }

    let atlas_info = wow_ui_sim::atlas::get_atlas_info(atlas_name)?;
    Some(StretchSliceRender {
        bounds,
        texture,
        left_px: slice.left as f32,
        top_px: slice.top as f32,
        right_px: slice.right as f32,
        bottom_px: slice.bottom as f32,
        // Texel counts: an atlas size with a fraction is cut.
        atlas_width_px: atlas_info.width().trunc(),
        atlas_height_px: atlas_info.height().trunc(),
    })
}

fn tile_slice_render<'a>(
    f: &wow_ui_sim::widget::Frame,
    bounds: Rectangle,
    texture: TexturedSlice<'a>,
) -> Option<TileSliceRender<'a>> {
    let atlas_name = f.atlas.as_deref()?;
    let slice = get_atlas_slice_info(atlas_name)?;
    if slice.mode != AtlasSliceMode::Tile {
        return None;
    }

    if bounds.width < (slice.left + slice.right) as f32
        || bounds.height < (slice.top + slice.bottom) as f32
    {
        return None;
    }

    let atlas_info = wow_ui_sim::atlas::get_atlas_info(atlas_name)?;
    Some(TileSliceRender {
        bounds,
        texture,
        left_px: slice.left as f32,
        top_px: slice.top as f32,
        right_px: slice.right as f32,
        bottom_px: slice.bottom as f32,
        // Texel counts: an atlas size with a fraction is cut.
        atlas_width_px: atlas_info.width().trunc(),
        atlas_height_px: atlas_info.height().trunc(),
    })
}

fn three_slice_render<'a>(
    f: &wow_ui_sim::widget::Frame,
    bounds: Rectangle,
    texture: TexturedSlice<'a>,
) -> Option<ThreeSliceRender<'a>> {
    let (left_cap_px, right_cap_px, atlas_width_px) = f.three_slice_h?;
    if bounds.width <= left_cap_px + right_cap_px {
        return None;
    }

    Some(ThreeSliceRender {
        bounds,
        texture,
        left_cap_px,
        right_cap_px,
        atlas_width_px,
    })
}

fn emit_basic_textured_fill(
    batch: &mut QuadBatch,
    bounds: Rectangle,
    texture: TexturedSlice<'_>,
    f: &wow_ui_sim::widget::Frame,
    alpha: f32,
) {
    let uvs = uv_rect(texture.uvs);
    if f.horiz_tile || f.vert_tile || has_uv_repeat(f) {
        emit_tiled_texture(batch, bounds, &uvs, texture.path, f, alpha);
        return;
    }

    batch.push_textured_path_uv(bounds, uvs, texture.path, texture.tint, texture.blend);
}

fn uv_rect((left, right, top, bottom): TextureUvs) -> Rectangle {
    Rectangle::new(Point::new(left, top), Size::new(right - left, bottom - top))
}

/// Apply StatusBar fill clipping to bounds.
fn apply_bar_fill(bounds: Rectangle, bar_fill: Option<&StatusBarFill>) -> Rectangle {
    let Some(fill) = bar_fill else { return bounds };
    if fill.vertical {
        let fill_height = bounds.height * fill.fraction;
        let top = if fill.reverse {
            bounds.y
        } else {
            bounds.y + bounds.height - fill_height
        };
        return Rectangle::new(
            Point::new(bounds.x, top),
            Size::new(bounds.width, fill_height),
        );
    }
    let fill_width = bounds.width * fill.fraction;
    if fill.reverse {
        Rectangle::new(
            Point::new(bounds.x + bounds.width - fill_width, bounds.y),
            Size::new(fill_width, bounds.height),
        )
    } else {
        Rectangle::new(bounds.position(), Size::new(fill_width, bounds.height))
    }
}

/// Remap atlas sub-region textures: encode crop coords in path, remap UVs to [0,1].
pub(super) fn remap_atlas_crop(
    tex_path: &str,
    fill_uvs: Option<TextureUvs>,
    atlas_tex_coords: Option<TextureUvs>,
) -> (String, Option<TextureUvs>) {
    let Some((cl, cr, ct, cb)) = atlas_tex_coords else {
        return (tex_path.to_string(), fill_uvs);
    };
    let is_full = (cl - 0.0).abs() < 0.001
        && (cr - 1.0).abs() < 0.001
        && (ct - 0.0).abs() < 0.001
        && (cb - 1.0).abs() < 0.001;
    if is_full {
        return (tex_path.to_string(), fill_uvs);
    }

    let crop_key = format!("{tex_path}@crop:{cl:.6},{cr:.6},{ct:.6},{cb:.6}");
    let remapped_uvs = fill_uvs.map(|(fl, fr, ft, fb)| {
        let cw = cr - cl;
        let ch = cb - ct;
        if cw <= 0.0 || ch <= 0.0 {
            return (0.0, 1.0, 0.0, 1.0);
        }
        (
            (fl - cl) / cw,
            (fr - cl) / cw,
            (ft - ct) / ch,
            (fb - ct) / ch,
        )
    });

    (crop_key, remapped_uvs)
}

/// Apply StatusBar fill clipping to bounds and UV coordinates.
fn apply_bar_fill_with_uvs(
    bounds: Rectangle,
    tex_coords: Option<TextureUvs>,
    bar_fill: Option<&StatusBarFill>,
) -> (Rectangle, Option<TextureUvs>) {
    let Some(fill) = bar_fill else {
        return (bounds, tex_coords);
    };
    let fill_bounds = apply_bar_fill(bounds, bar_fill);
    let (uv_left, uv_right, uv_top, uv_bottom) = tex_coords.unwrap_or((0.0, 1.0, 0.0, 1.0));
    let uv_range = uv_right - uv_left;
    if fill.vertical {
        let height = uv_bottom - uv_top;
        let (top, bottom) = if fill.reverse {
            (uv_top, uv_top + height * fill.fraction)
        } else {
            (uv_bottom - height * fill.fraction, uv_bottom)
        };
        return (fill_bounds, Some((uv_left, uv_right, top, bottom)));
    }
    let fill_uvs = if fill.reverse {
        (
            uv_left + uv_range * (1.0 - fill.fraction),
            uv_right,
            uv_top,
            uv_bottom,
        )
    } else {
        (
            uv_left,
            uv_left + uv_range * fill.fraction,
            uv_top,
            uv_bottom,
        )
    };
    (fill_bounds, Some(fill_uvs))
}

/// Apply the desaturation flag to vertices added after `vert_before`.
fn apply_desaturate_flag(batch: &mut QuadBatch, vert_before: usize) {
    use wow_ui_sim::render::shader::FLAG_DESATURATE;
    for v in &mut batch.vertices[vert_before..] {
        v.flags |= FLAG_DESATURATE;
    }
}

const DEFAULT_MINIMAP_MASK_TEXTURE: &str = r"Interface\HUD\UIMinimapMask";

/// Build quads for a Minimap widget - map texture clipped by the active minimap mask.
pub(crate) fn build_minimap_quads(
    batch: &mut QuadBatch,
    bounds: Rectangle,
    f: &wow_ui_sim::widget::Frame,
    alpha: f32,
) {
    let vert_before = batch.vertices.len();
    batch.push_textured_path(
        bounds,
        r"Interface\AddOns\SimCommands\textures\minimap-placeholder",
        [1.0, 1.0, 1.0, alpha],
        BlendMode::Alpha,
    );
    let mask_texture = f
        .minimap_mask_texture
        .as_deref()
        .unwrap_or(DEFAULT_MINIMAP_MASK_TEXTURE);
    let mask_path = minimap_mask_asset(mask_texture);
    crate::iced_app::masking::apply_mask_path(batch, vert_before, bounds, &mask_path);
    // HUD minimap masks can carry grayscale coverage in RGB.
    if is_luminance_minimap_mask(mask_texture) {
        for vertex in &mut batch.vertices[vert_before..] {
            vertex.flags |= wow_ui_sim::render::shader::FLAG_MASK_LUMINANCE;
        }
    }
}

// Camelot Minimap.lua:11,16,33–43 passes an atlas member, not a file path.
fn minimap_mask_asset(mask: &str) -> String {
    let Some(atlas) = wow_ui_sim::atlas::get_render_atlas_info(mask) else {
        return mask.to_owned();
    };
    let info = atlas.info;
    let uv = (
        info.left_tex_coord,
        info.right_tex_coord,
        info.top_tex_coord,
        info.bottom_tex_coord,
    );
    remap_atlas_crop(info.file, Some(uv), Some(uv)).0
}

fn is_luminance_minimap_mask(mask: &str) -> bool {
    mask.replace('/', "\\")
        .eq_ignore_ascii_case(DEFAULT_MINIMAP_MASK_TEXTURE)
        || mask.eq_ignore_ascii_case("ui-hud-minimap-frame-generic-mask")
}

#[cfg(test)]
mod tests {
    use super::{
        BlendMode, DEFAULT_MINIMAP_MASK_TEXTURE, TexturedSlice, build_minimap_quads,
        build_texture_quads, emit_texture_fill, remap_atlas_crop, stretch_slice_render,
        texture_render_alpha, tile_slice_render,
    };
    use crate::iced_app::slice_render::{tile_slice_center_height, tile_slice_center_width};
    use iced::{Point, Rectangle, Size};
    use wow_ui_sim::atlas::get_render_atlas_info;
    use wow_ui_sim::render::QuadBatch;
    use wow_ui_sim::widget::{
        Color, Frame, Gradient, WidgetRegistry, WidgetType, texture_alpha_from_byte,
    };

    fn texture_frame_with_atlas(name: &str) -> Frame {
        let mut frame = Frame::new(WidgetType::Texture, None, None);
        frame.atlas = Some(name.to_string());
        frame
    }

    fn render_texture_slice(name: &str) -> TexturedSlice<'static> {
        let lookup = get_render_atlas_info(name)
            .unwrap_or_else(|| panic!("missing render atlas info for {name}"));
        TexturedSlice {
            path: lookup.info.file,
            uvs: (
                lookup.info.left_tex_coord,
                lookup.info.right_tex_coord,
                lookup.info.top_tex_coord,
                lookup.info.bottom_tex_coord,
            ),
            isolate_tiles: true,
            tint: [1.0, 1.0, 1.0, 1.0],
            blend: BlendMode::Alpha,
        }
    }

    #[test]
    fn gradient_vertex_alpha_floors_the_parent_byte_product() {
        // clean-room 2026-12-20 item 23
        let mut registry = WidgetRegistry::new();
        let mut parent = Frame::new(WidgetType::Frame, None, None);
        parent.effective_alpha = 0.5;
        let parent_id = registry.register(parent);
        let mut texture = Frame::new(WidgetType::Texture, None, Some(parent_id));
        texture.gradient = Some(Gradient {
            vertical: false,
            min_color: Color::new(1.0, 1.0, 1.0, 0.2),
            max_color: Color::new(1.0, 1.0, 1.0, 0.8),
        });
        for (solid, ignored, expected) in [
            (true, false, [25, 102]),
            (false, false, [25, 102]),
            (true, true, [51, 204]),
            (false, true, [51, 204]),
        ] {
            texture.ignore_parent_alpha = ignored;
            texture.color_texture = solid.then_some(Color::new(1.0, 1.0, 1.0, 0.2));
            texture.texture = (!solid).then(|| "Interface/Buttons/WHITE8X8".to_owned());
            assert_gradient_vertex_alphas(&registry, &texture, expected);
        }
    }

    fn assert_gradient_vertex_alphas(
        registry: &WidgetRegistry,
        texture: &Frame,
        expected: [u8; 2],
    ) {
        let mut batch = QuadBatch::new();
        let bounds = Rectangle::new(Point::ORIGIN, Size::new(32.0, 32.0));
        let inherited = texture_render_alpha(texture, registry, 0.0);
        build_texture_quads(&mut batch, bounds, texture, None, inherited);
        assert_eq!(batch.vertices.len(), 4);
        for vertex in &batch.vertices {
            let edge = usize::from(vertex.position[0] > 0.0);
            let alpha = texture_alpha_from_byte(expected[edge]);
            assert!((vertex.color[3] - alpha).abs() < f32::EPSILON);
        }
    }

    #[test]
    fn texture_vertex_offsets_move_rendered_corners() {
        let env = wow_ui_sim::lua_api::WowLuaEnv::new().unwrap();
        env.exec(
            r#"
            t = UIParent:CreateTexture('OffsetRenderTexture')
            t:SetColorTexture(1, 0, 0, 1)
        "#,
        )
        .unwrap();
        for (script, expected) in [
            (
                "t:SetVertexOffset(1, 4, 6); t:SetVertexOffset(4, -8, -2)",
                [[14., 14.], [50., 20.], [42., 52.], [10., 50.]],
            ),
            (
                "t:ClearVertexOffsets(); t:SetVertexOffset(2, -3, 5)",
                [[10., 20.], [50., 20.], [50., 50.], [7., 45.]],
            ),
        ] {
            env.exec(script).unwrap();
            assert_eq!(offset_texture_corners(&env), expected);
        }
    }

    fn offset_texture_corners(env: &wow_ui_sim::lua_api::WowLuaEnv) -> Vec<[f32; 2]> {
        let state_handle = env.state();
        let state = state_handle.borrow();
        let id = state.widgets.get_id_by_name("OffsetRenderTexture").unwrap();
        let frame = state.widgets.get(id).unwrap();
        let mut batch = QuadBatch::new();
        let bounds = Rectangle::new(Point::new(10., 20.), Size::new(40., 30.));
        build_texture_quads(&mut batch, bounds, frame, None, 1.0);
        batch.vertices.iter().map(|v| v.position).collect()
    }

    #[test]
    fn clipped_vertex_offsets_preserve_deformed_edge() {
        let env = wow_ui_sim::lua_api::WowLuaEnv::new().unwrap();
        env.exec(
            r#"
            t = UIParent:CreateTexture('OffsetRenderTexture')
            t:SetColorTexture(1, 0, 0, 1)
            t:SetVertexOffset(3, 0, -10)
        "#,
        )
        .unwrap();
        for (left, edge_y) in [(20., 22.5), (30., 25.)] {
            let clip = Rectangle::new(Point::new(left, 0.), Size::new(60. - left, 100.));
            let batch = emit_clipped_offset_texture(&env, clip);
            let points: Vec<_> = batch
                .indices
                .iter()
                .map(|&i| batch.vertices[i as usize].position)
                .collect();
            assert!(points.iter().all(|p| p[0] >= left && p[0] <= 60.));
            assert!(points.contains(&[left, edge_y]));
            assert!(points.contains(&[50., 30.]));
        }
    }

    fn emit_clipped_offset_texture(
        env: &wow_ui_sim::lua_api::WowLuaEnv,
        clip: Rectangle,
    ) -> QuadBatch {
        let state_handle = env.state();
        let state = state_handle.borrow();
        let id = state.widgets.get_id_by_name("OffsetRenderTexture").unwrap();
        let mut batch = QuadBatch::new();
        super::super::emit_frame_quads(
            &mut batch,
            &mut None,
            super::super::FrameQuadEmit {
                id,
                widget: state.widgets.get(id).unwrap(),
                bounds: Rectangle::new(Point::new(10., 20.), Size::new(40., 30.)),
                clip_bounds: Some(clip),
                bar_fill: None,
                pressed_frame: None,
                hovered_frame: None,
                message_frames: None,
                tooltip_data: None,
                quest_blobs: None,
                registry: &state.widgets,
                elapsed_secs: 0.,
                eff_alpha: 1.,
            },
        );
        batch
    }

    #[test]
    fn unlisted_file_id_produces_a_texture_request() {
        let file_data_id = 999_999_999;
        assert!(wow_ui_sim::manifest_interface_data::get_texture_path(file_data_id).is_none());
        let mut frame = Frame::new(WidgetType::Texture, None, None);
        frame.texture_file_data_id = Some(i64::from(file_data_id));
        let bounds = Rectangle::new(Point::ORIGIN, Size::new(32.0, 32.0));
        let mut batch = QuadBatch::new();

        build_texture_quads(&mut batch, bounds, &frame, None, 1.0);

        if cfg!(feature = "casc") {
            assert_eq!(batch.texture_requests.len(), 1);
            assert_eq!(batch.texture_requests[0].path, r"FileDataID\999999999");
            assert_eq!(batch.vertices.len(), 4);
        } else {
            assert!(batch.texture_requests.is_empty());
            assert!(batch.vertices.is_empty());
        }
    }

    #[test]
    fn rotated_statusbar_fill_maps_visible_half_to_vertical_texture_region() {
        let mut batch = QuadBatch::new();
        let mut frame = Frame::new(WidgetType::Texture, None, None);
        frame.texture = Some(r"Interface\Buttons\WHITE8X8".into());
        frame.tex_coords_quad = Some([0.0, 1.0, 1.0, 1.0, 0.0, 0.0, 1.0, 0.0]);
        let bounds = Rectangle::new(Point::new(10.0, 20.0), Size::new(100.0, 20.0));
        let fill = crate::iced_app::statusbar::StatusBarFill {
            fraction: 0.5,
            reverse: false,
            vertical: false,
            color: None,
        };

        build_texture_quads(&mut batch, bounds, &frame, Some(&fill), 1.0);

        assert_eq!(batch.vertices.len(), 4);
        assert_eq!(batch.vertices[0].tex_coords, [0.0, 1.0]);
        assert_eq!(batch.vertices[1].tex_coords, [0.0, 0.5]);
        assert_eq!(batch.vertices[2].tex_coords, [1.0, 0.5]);
        assert_eq!(batch.vertices[3].tex_coords, [1.0, 1.0]);
        assert_eq!(batch.vertices[2].position[0], 60.0);
    }

    #[test]
    fn rotated_statusbar_atlas_uses_cropped_texture_space() {
        let mut batch = QuadBatch::new();
        let mut frame = Frame::new(WidgetType::Texture, None, None);
        frame.texture = Some(r"Interface\Buttons\WHITE8X8".into());
        frame.atlas_tex_coords = Some((0.2, 0.6, 0.3, 0.7));
        frame.tex_coords_quad = Some([0.0, 1.0, 1.0, 1.0, 0.0, 0.0, 1.0, 0.0]);
        let bounds = Rectangle::new(Point::new(10.0, 20.0), Size::new(100.0, 20.0));
        let fill = crate::iced_app::statusbar::StatusBarFill {
            fraction: 0.5,
            reverse: false,
            vertical: false,
            color: None,
        };

        build_texture_quads(&mut batch, bounds, &frame, Some(&fill), 1.0);

        for (vertex, expected) in
            batch
                .vertices
                .iter()
                .zip([[0.0, 1.0], [0.0, 0.5], [1.0, 0.5], [1.0, 1.0]])
        {
            assert!((vertex.tex_coords[0] - expected[0]).abs() < 0.0001);
            assert!((vertex.tex_coords[1] - expected[1]).abs() < 0.0001);
        }
        assert!(batch.texture_requests[0].path.contains("@crop:"));
    }

    #[test]
    fn vertical_statusbar_fill_clips_bottom_up_with_custom_uvs() {
        let mut batch = QuadBatch::new();
        let mut frame = Frame::new(WidgetType::Texture, None, None);
        frame.texture = Some(r"Interface\Buttons\WHITE8X8".into());
        frame.tex_coords = Some((0.2, 0.8, 0.1, 0.9));
        let fill = crate::iced_app::statusbar::StatusBarFill {
            fraction: 0.25,
            reverse: false,
            vertical: true,
            color: None,
        };
        build_texture_quads(
            &mut batch,
            Rectangle::new(Point::new(10.0, 20.0), Size::new(30.0, 80.0)),
            &frame,
            Some(&fill),
            1.0,
        );
        assert_eq!(
            batch
                .vertices
                .iter()
                .map(|v| v.position)
                .collect::<Vec<_>>(),
            [[10.0, 80.0], [40.0, 80.0], [40.0, 100.0], [10.0, 100.0]]
        );
        assert_eq!(batch.vertices[0].tex_coords, [0.2, 0.7]);
        assert_eq!(batch.vertices[2].tex_coords, [0.8, 0.9]);
    }

    #[test]
    fn vertical_statusbar_reverse_clips_top_down() {
        let mut batch = QuadBatch::new();
        let mut frame = Frame::new(WidgetType::Texture, None, None);
        frame.color_texture = Some(Color::new(1.0, 1.0, 1.0, 1.0));
        let fill = crate::iced_app::statusbar::StatusBarFill {
            fraction: 0.25,
            reverse: true,
            vertical: true,
            color: None,
        };
        build_texture_quads(
            &mut batch,
            Rectangle::new(Point::new(10.0, 20.0), Size::new(30.0, 80.0)),
            &frame,
            Some(&fill),
            1.0,
        );
        assert_eq!(
            batch
                .vertices
                .iter()
                .map(|v| v.position)
                .collect::<Vec<_>>(),
            [[10.0, 20.0], [40.0, 20.0], [40.0, 40.0], [10.0, 40.0]]
        );
    }

    #[test]
    fn vertical_rotated_statusbar_clips_along_vertical_quad_axis() {
        let mut batch = QuadBatch::new();
        let mut frame = Frame::new(WidgetType::Texture, None, None);
        frame.texture = Some(r"Interface\Buttons\WHITE8X8".into());
        frame.atlas_tex_coords = Some((0.2, 0.6, 0.3, 0.7));
        frame.tex_coords_quad = Some([0.0, 1.0, 1.0, 1.0, 0.0, 0.0, 1.0, 0.0]);
        let fill = crate::iced_app::statusbar::StatusBarFill {
            fraction: 0.25,
            reverse: false,
            vertical: true,
            color: None,
        };
        build_texture_quads(
            &mut batch,
            Rectangle::new(Point::new(10.0, 20.0), Size::new(30.0, 80.0)),
            &frame,
            Some(&fill),
            1.0,
        );
        assert_eq!(
            batch
                .vertices
                .iter()
                .map(|v| v.position)
                .collect::<Vec<_>>(),
            [[10.0, 80.0], [40.0, 80.0], [40.0, 100.0], [10.0, 100.0]]
        );
        for (vertex, expected) in
            batch
                .vertices
                .iter()
                .zip([[0.75, 1.0], [0.75, 0.0], [1.0, 0.0], [1.0, 1.0]])
        {
            assert!((vertex.tex_coords[0] - expected[0]).abs() < 0.0001);
            assert!((vertex.tex_coords[1] - expected[1]).abs() < 0.0001);
        }
        assert!(batch.texture_requests[0].path.contains("@crop:"));
    }

    #[test]
    fn explicit_uv_backdrop_corners_scale_without_repeating() {
        // Blizzard_SharedXML/Backdrop.lua supplies these UVs for the four
        // corners while SetTexture(edgeFile, true, true) enables wrapping.
        for (left, right) in [
            (0.5078125, 0.6171875),
            (0.6328125, 0.7421875),
            (0.7578125, 0.8671875),
            (0.8828125, 0.9921875),
        ] {
            for scale in [0.75, 1.0, 1.5] {
                let mut frame = Frame::new(WidgetType::Texture, None, None);
                frame.texture = Some(r"Interface\Tooltips\UI-Tooltip-Border".into());
                frame.width = 16.0;
                frame.height = 16.0;
                frame.horiz_tile = true;
                frame.vert_tile = true;
                frame.tex_coords = Some((left, right, 0.0625, 0.9375));
                frame.tex_coords_quad =
                    Some([left, 0.0625, left, 0.9375, right, 0.0625, right, 0.9375]);
                let mut batch = QuadBatch::new();
                let bounds = Rectangle::new(
                    Point::new(10.0, 20.0),
                    Size::new(16.0 * scale, 16.0 * scale),
                );

                build_texture_quads(&mut batch, bounds, &frame, None, 1.0);

                assert_eq!(batch.vertices.len(), 4, "one corner at scale {scale}");
                assert_eq!(batch.texture_requests.len(), 1);
                let actual: Vec<_> = batch.vertices.iter().map(|v| v.tex_coords).collect();
                assert_eq!(
                    actual,
                    [
                        [left, 0.0625],
                        [right, 0.0625],
                        [right, 0.9375],
                        [left, 0.9375]
                    ]
                );
                assert_eq!(
                    batch.vertices[2].position,
                    [bounds.x + bounds.width, bounds.y + bounds.height]
                );
            }
        }
    }

    #[test]
    fn explicit_axis_aligned_uvs_on_atlas_slot_stay_in_slot_space() {
        let mut frame = Frame::new(WidgetType::Texture, None, None);
        frame.texture = Some(r"Interface\Buttons\WHITE8X8".into());
        frame.atlas_tex_coords = Some((0.2, 0.6, 0.3, 0.7));
        frame.tex_coords = Some((0.2, 0.6, 0.3, 0.7));
        frame.tex_coords_quad = Some([0.0, 0.0, 0.0, 1.0, 1.0, 0.0, 1.0, 1.0]);
        let mut batch = QuadBatch::new();

        build_texture_quads(
            &mut batch,
            Rectangle::new(Point::ORIGIN, Size::new(24.0, 24.0)),
            &frame,
            None,
            1.0,
        );

        assert_eq!(batch.vertices.len(), 4);
        assert!(batch.texture_requests[0].path.contains("@crop:"));
        for vertex in &batch.vertices {
            for value in vertex.tex_coords {
                assert!(
                    (-0.0001..=1.0001).contains(&value),
                    "slot-space UV {value} outside [0, 1]"
                );
            }
        }
    }

    #[test]
    fn explicit_axis_aligned_uvs_preserve_horizontal_and_vertical_mirrors() {
        for raw in [
            [0.8, 0.2, 0.8, 0.9, 0.1, 0.2, 0.1, 0.9],
            [0.1, 0.9, 0.1, 0.2, 0.8, 0.9, 0.8, 0.2],
        ] {
            let mut frame = Frame::new(WidgetType::Texture, None, None);
            frame.texture = Some("Interface/Test".into());
            frame.tex_coords = Some((0.1, 0.8, 0.2, 0.9));
            frame.tex_coords_quad = Some(raw);
            let mut batch = QuadBatch::new();

            build_texture_quads(
                &mut batch,
                Rectangle::new(Point::ORIGIN, Size::new(24.0, 24.0)),
                &frame,
                None,
                1.0,
            );

            assert_eq!(batch.vertices.len(), 4);
            let actual: Vec<_> = batch.vertices.iter().map(|v| v.tex_coords).collect();
            assert_eq!(
                actual,
                [
                    [raw[0], raw[1]],
                    [raw[4], raw[5]],
                    [raw[6], raw[7]],
                    [raw[2], raw[3]]
                ]
            );
        }
    }

    #[test]
    fn explicit_backdrop_edge_repeat_still_tiles_with_rotated_uvs() {
        let mut frame = Frame::new(WidgetType::Texture, None, None);
        frame.texture = Some(r"Interface\Tooltips\UI-Tooltip-Border".into());
        frame.height = 16.0;
        frame.horiz_tile = true;
        frame.vert_tile = true;
        frame.tex_coords = Some((0.2578125, 0.3671875, 0.0625, 4.0));
        frame.tex_coords_quad = Some([
            0.2578125, 4.0, 0.3671875, 4.0, 0.2578125, 0.0625, 0.3671875, 0.0625,
        ]);
        let mut batch = QuadBatch::new();

        build_texture_quads(
            &mut batch,
            Rectangle::new(Point::ORIGIN, Size::new(64.0, 16.0)),
            &frame,
            None,
            1.0,
        );

        assert_eq!(batch.vertices.len(), 16);
        assert_eq!(batch.texture_requests.len(), 4);
        assert_eq!(batch.vertices[0].tex_coords, [0.0, 1.0]);
        assert_eq!(batch.vertices[1].tex_coords, [0.0, 0.0]);
        assert_eq!(batch.vertices[2].tex_coords, [1.0, 0.0]);
        assert_eq!(batch.vertices[13].position[0], 64.0);
    }

    #[test]
    fn natural_atlas_tiling_without_explicit_quad_is_preserved() {
        let mut frame = texture_frame_with_atlas("_128-RedButton-Center");
        frame.horiz_tile = true;
        let mut batch = QuadBatch::new();

        emit_texture_fill(
            &mut batch,
            Rectangle::new(Point::ORIGIN, Size::new(150.0, 128.0)),
            Some((0.0, 1.0, 0.0, 1.0)),
            "Interface/Test",
            &frame,
            [1.0; 4],
            1.0,
        );

        assert_eq!(batch.vertices.len(), 12);
        assert_eq!(batch.texture_requests.len(), 3);
        assert_eq!(batch.vertices[1].position[0], 64.0);
        assert_eq!(batch.vertices[5].position[0], 128.0);
        assert_eq!(batch.vertices[9].position[0], 150.0);
    }

    #[test]
    fn minimap_uses_default_mask_texture() {
        let mut batch = QuadBatch::new();
        let frame = Frame::new(WidgetType::Minimap, Some("Minimap".to_string()), None);
        let bounds = Rectangle::new(Point::new(0.0, 0.0), Size::new(140.0, 140.0));

        build_minimap_quads(&mut batch, bounds, &frame, 1.0);

        assert_eq!(batch.mask_texture_requests.len(), 1);
        assert_eq!(
            batch.mask_texture_requests[0].path,
            DEFAULT_MINIMAP_MASK_TEXTURE
        );
        assert!(
            batch
                .vertices
                .iter()
                .all(|vertex| vertex.mask_tex_index == -2)
        );
    }

    #[test]
    fn minimap_respects_set_mask_texture_state() {
        let mut batch = QuadBatch::new();
        let mut frame = Frame::new(WidgetType::Minimap, Some("Minimap".to_string()), None);
        frame.minimap_mask_texture = Some(r"Interface\CharacterFrame\TempPortraitAlphaMask".into());
        let bounds = Rectangle::new(Point::new(0.0, 0.0), Size::new(140.0, 140.0));

        build_minimap_quads(&mut batch, bounds, &frame, 1.0);

        assert_eq!(batch.mask_texture_requests.len(), 1);
        assert_eq!(
            batch.mask_texture_requests[0].path,
            r"Interface\CharacterFrame\TempPortraitAlphaMask"
        );
    }

    #[test]
    fn color_texture_gradient_tints_rgb_without_multiplying_base_alpha() {
        // clean-room 2026-12-20 item 23: only the parent byte scales endpoint alpha.
        let mut batch = QuadBatch::new();
        let mut frame = Frame::new(WidgetType::Texture, None, None);
        frame.color_texture = Some(Color::new(0.306, 0.133, 0.031, 0.5));
        frame.gradient = Some(Gradient {
            vertical: true,
            min_color: Color::new(1.0, 1.0, 1.0, 0.0),
            max_color: Color::new(1.0, 1.0, 1.0, 0.8),
        });

        build_texture_quads(
            &mut batch,
            Rectangle::new(Point::ORIGIN, Size::new(430.0, 200.0)),
            &frame,
            None,
            1.0,
        );

        assert_eq!(batch.vertices.len(), 4);
        let alpha = f32::from_bits(0x3f4c_ccce);
        assert_eq!(batch.vertices[0].color, [0.306, 0.133, 0.031, alpha]);
        assert_eq!(batch.vertices[2].color, [0.306, 0.133, 0.031, 0.0]);
    }

    #[test]
    fn remap_atlas_crop_rewrites_subregion_to_crop_key() {
        let (path, uvs) = remap_atlas_crop(
            r"Interface\Glues\CharacterSelect\Glues-AddOn-Icons",
            Some((0.25, 0.5, 0.125, 0.625)),
            Some((0.25, 0.5, 0.125, 0.625)),
        );

        assert_eq!(
            path,
            r"Interface\Glues\CharacterSelect\Glues-AddOn-Icons@crop:0.250000,0.500000,0.125000,0.625000"
        );
        assert_eq!(uvs, Some((0.0, 1.0, 0.0, 1.0)));
    }

    #[test]
    fn stretch_atlas_slices_emit_nine_quads() {
        let mut batch = QuadBatch::new();
        let frame = texture_frame_with_atlas("ui-hud-cooldownmanager-bar");

        emit_texture_fill(
            &mut batch,
            Rectangle::new(Point::ORIGIN, Size::new(160.0, 32.0)),
            Some((0.0, 1.0, 0.0, 1.0)),
            "stretch-path",
            &frame,
            [1.0, 1.0, 1.0, 1.0],
            1.0,
        );

        assert_eq!(batch.vertices.len(), 36);
        assert_eq!(batch.texture_requests.len(), 9);
    }

    #[test]
    fn tile_atlas_slices_collapse_unit_repeat_regions() {
        let mut batch = QuadBatch::new();
        let frame = texture_frame_with_atlas("questlog-frame");

        emit_texture_fill(
            &mut batch,
            Rectangle::new(Point::ORIGIN, Size::new(120.0, 120.0)),
            Some((0.0, 1.0, 0.0, 1.0)),
            "tile-path@crop:0.001953,0.210938,0.076172,0.285156",
            &frame,
            [1.0, 1.0, 1.0, 1.0],
            1.0,
        );

        assert_eq!(batch.vertices.len(), 36);
        assert_eq!(batch.texture_requests.len(), 9);
        assert!(
            batch
                .texture_requests
                .iter()
                .all(|request| request.path.matches("@crop:").count() == 1),
            "tile atlas slices should flatten crop paths, got: {:?}",
            batch.texture_requests
        );
    }

    #[test]
    fn tile_slice_render_uses_logical_dimensions_for_2x_fallback_atlas() {
        let frame = texture_frame_with_atlas("questlog-frame");
        let texture = render_texture_slice("questlog-frame");
        let render = tile_slice_render(
            &frame,
            Rectangle::new(Point::ORIGIN, Size::new(314.0, 436.0)),
            texture,
        )
        .expect("questlog-frame should use tile slice rendering");

        assert_eq!(render.atlas_width_px, 107.0);
        assert_eq!(render.atlas_height_px, 107.0);
        assert_eq!(tile_slice_center_width(render), Some((208.0, 1.0)));
        assert_eq!(tile_slice_center_height(render), Some((330.0, 1.0)));
    }

    #[test]
    fn uv_repeat_texcoords_emit_tiled_quads_without_tile_flags() {
        let mut batch = QuadBatch::new();
        let mut frame = Frame::new(WidgetType::Texture, None, None);
        // VERIFIED: an omitted wrap argument selects CLAMP, so REPEAT is explicit.
        frame.wrap_modes = [wow_ui_sim::widget::WrapMode::Repeat; 2];
        frame.texture = Some(r"Interface\AddOns\Details\images\background".to_string());
        frame.tex_coords = Some((0.0, 2.109, 0.0, 0.872));
        frame.tex_coords_quad = Some([0.0, 0.0, 0.0, 0.872, 2.109, 0.0, 2.109, 0.872]);

        build_texture_quads(
            &mut batch,
            Rectangle::new(Point::ORIGIN, Size::new(270.0, 112.0)),
            &frame,
            None,
            1.0,
        );

        assert_eq!(batch.vertices.len(), 12);
        assert_eq!(batch.texture_requests.len(), 3);
        assert!(
            batch
                .vertices
                .iter()
                .all(|vertex| vertex.local_uv[0] <= 1.0 && vertex.local_uv[1] <= 1.0),
            "UV-repeat quads must not sample beyond their atlas slot: {:?}",
            batch.vertices
        );
        assert_eq!(batch.vertices[1].position[0], 128.02277);
        assert_eq!(batch.vertices[5].position[0], 256.04553);
        assert_eq!(batch.vertices[9].position[0], 270.0);
    }

    #[test]
    fn stretch_slice_render_uses_logical_dimensions_for_2x_fallback_atlas() {
        let frame = texture_frame_with_atlas("ui-hud-cooldownmanager-bar");
        let texture = render_texture_slice("ui-hud-cooldownmanager-bar");
        let render = stretch_slice_render(
            &frame,
            Rectangle::new(Point::ORIGIN, Size::new(160.0, 32.0)),
            texture,
        )
        .expect("ui-hud-cooldownmanager-bar should use stretch slice rendering");

        assert_eq!(render.atlas_width_px, 124.0);
        assert_eq!(render.atlas_height_px, 10.0);
    }
}
