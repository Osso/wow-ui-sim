//! Line widget quad rendering — rotated quads between two anchor points.

use wow_ui_sim::render::{BlendMode, QuadBatch};

fn is_talent_arrow_line(f: &wow_ui_sim::widget::Frame) -> bool {
    f.atlas
        .as_deref()
        .is_some_and(|atlas| atlas.starts_with("talents-arrow-line"))
}

/// Resolve a line anchor to screen-space pixel coordinates.
fn resolve_line_endpoint(
    anchor: &wow_ui_sim::widget::LineAnchor,
    registry: &wow_ui_sim::widget::WidgetRegistry,
    line: &wow_ui_sim::widget::Frame,
) -> Option<(f32, f32)> {
    let target = registry.get(anchor.target_id?)?.layout_rect?;
    let (x, y) = wow_ui_sim::layout::line_endpoint(registry, line, anchor, target);
    let ui_scale = wow_ui_sim::render::texture::UI_SCALE;
    Some((x * ui_scale, y * ui_scale))
}

/// Screen-space ends and thickness of a line as drawn: `LineTranslation` and
/// `Translation` move both ends, `LineScale` changes the stroke in its own axes.
/// Scroll offsets and plain `Scale` are not included.
pub(super) fn drawn_line_ends(
    f: &wow_ui_sim::widget::Frame,
    registry: &wow_ui_sim::widget::WidgetRegistry,
) -> Option<DrawnLine> {
    let (start, end) = set_line_ends(f, registry)?;
    let shift = line_movement(f, registry, (start, end));
    let (start, end, thickness) = scale_line((start, end, set_thickness(f)), &f.line_presentation);
    Some((moved(start, shift), moved(end, shift), thickness))
}

pub(super) fn set_line_ends(
    f: &wow_ui_sim::widget::Frame,
    registry: &wow_ui_sim::widget::WidgetRegistry,
) -> Option<((f32, f32), (f32, f32))> {
    let start = resolve_line_endpoint(f.line_start.as_ref()?, registry, f)?;
    let end = resolve_line_endpoint(f.line_end.as_ref()?, registry, f)?;
    Some((start, end))
}

pub(super) fn set_thickness(f: &wow_ui_sim::widget::Frame) -> f32 {
    f.line_thickness * f.effective_scale * wow_ui_sim::render::texture::UI_SCALE
}

/// `LineTranslation` moves along the line's slope, plain `Translation` in screen
/// axes (VERIFIED, clean-room 132).
fn line_movement(
    f: &wow_ui_sim::widget::Frame,
    registry: &wow_ui_sim::widget::WidgetRegistry,
    ends: ((f32, f32), (f32, f32)),
) -> (f32, f32) {
    let ui_scale = wow_ui_sim::render::texture::UI_SCALE;
    let scale = f.effective_scale * ui_scale;
    let along_slope = line_translation_shift(ends, f.line_presentation.offset, scale);
    let (x, y) = wow_ui_sim::layout::translation_shift(registry, f);
    moved(along_slope, (x * ui_scale, y * ui_scale))
}

/// Apply a plain `Scale` to the corners of the drawn stroke.
///
/// VERIFIED (clean-room 132): it scales the quad in screen x and y. INFERRED:
/// the origin is a point of the set line's rect, moved with the line, and its
/// offset uses the effective scale of the line.
fn scale_on_screen(
    positions: [[f32; 2]; 4],
    f: &wow_ui_sim::widget::Frame,
    registry: &wow_ui_sim::widget::WidgetRegistry,
) -> Option<[[f32; 2]; 4]> {
    let line = f.line_presentation;
    if line.screen_scale == [1.0; 2] {
        return Some(positions);
    }
    let origin = screen_scale_origin(f, registry)?;
    Some(positions.map(|point| {
        std::array::from_fn(|axis| {
            origin[axis] + (point[axis] - origin[axis]) * line.screen_scale[axis]
        })
    }))
}

fn screen_scale_origin(
    f: &wow_ui_sim::widget::Frame,
    registry: &wow_ui_sim::widget::WidgetRegistry,
) -> Option<[f32; 2]> {
    let (start, end) = set_line_ends(f, registry)?;
    let (min, max) = corner_bounds(&line_quad_positions(start, end, set_thickness(f))?);
    let line = f.line_presentation;
    let scale = f.effective_scale * wow_ui_sim::render::texture::UI_SCALE;
    let [x, y] = line.screen_origin_offset;
    let shift = line_movement(f, registry, (start, end));
    let at = |axis: usize| min[axis] + (max[axis] - min[axis]) * line.screen_origin[axis];
    Some([at(0) + x * scale + shift.0, at(1) - y * scale + shift.1])
}

/// Smallest and largest x and y of the four corners.
fn corner_bounds(corners: &[[f32; 2]; 4]) -> ([f32; 2], [f32; 2]) {
    let edge = |axis: usize, pick: fn(f32, f32) -> f32| {
        corners.iter().map(|c| c[axis]).fold(corners[0][axis], pick)
    };
    (
        [edge(0, f32::min), edge(1, f32::min)],
        [edge(0, f32::max), edge(1, f32::max)],
    )
}

fn moved(point: (f32, f32), by: (f32, f32)) -> (f32, f32) {
    (point.0 + by.0, point.1 + by.1)
}

/// Screen movement of a `LineTranslation` on the line between these ends.
///
/// VERIFIED (clean-room 132): the offsets use the effective scale of the line, and
/// positive y moves a horizontal line down. INFERRED from the native arithmetic:
/// with slope `s` (y up) the movement (y up) is `(x + s*y, s*x - y) / sqrt(1 +
/// s*s)`, and a vertical line does not move.
fn line_translation_shift(
    (start, end): ((f32, f32), (f32, f32)),
    [x, y]: [f32; 2],
    scale: f32,
) -> (f32, f32) {
    let dx = end.0 - start.0;
    if dx.abs() < 0.001 {
        return (0.0, 0.0);
    }
    let slope = (start.1 - end.1) / dx;
    let factor = scale / (1.0 + slope * slope).sqrt();
    ((x + slope * y) * factor, -(slope * x - y) * factor)
}

pub(super) type DrawnLine = ((f32, f32), (f32, f32), f32);

/// VERIFIED (clean-room 132): the stroke is rotated to the axes of the line,
/// scaled (x its length, y its thickness) about the origin, and rotated back.
/// Origin offsets act along those axes without a scale.
fn scale_line(
    (start, end, thickness): DrawnLine,
    line: &wow_ui_sim::widget::LinePresentation,
) -> DrawnLine {
    let (dx, dy) = (end.0 - start.0, end.1 - start.1);
    let length = (dx * dx + dy * dy).sqrt();
    if length < 0.001 {
        return (start, end, thickness);
    }
    let axis = (dx / length, dy / length);
    let top = (axis.1, -axis.0);
    let scale = wow_ui_sim::render::texture::UI_SCALE;
    let along = line.pivot[0] * length + line.pivot_offset[0] * scale;
    let across = line.pivot[1] * thickness + line.pivot_offset[1] * scale;
    let [length_factor, thickness_factor] = line.scale;
    let first = along * (1.0 - length_factor);
    let shift = across * (1.0 - thickness_factor);
    let at = |distance: f32| {
        (
            start.0 + axis.0 * distance + top.0 * shift,
            start.1 + axis.1 * distance + top.1 * shift,
        )
    };
    (
        at(first),
        at(first + length * length_factor),
        thickness * thickness_factor,
    )
}

fn adjust_talent_arrow_line_caps(
    f: &wow_ui_sim::widget::Frame,
    start: (f32, f32),
    end: (f32, f32),
    thickness: f32,
) -> ((f32, f32), (f32, f32)) {
    if !is_talent_arrow_line(f) {
        return (start, end);
    }
    let dx = end.0 - start.0;
    let dy = end.1 - start.1;
    let len = (dx * dx + dy * dy).sqrt();
    if len < 0.001 {
        return (start, end);
    }
    let ux = dx / len;
    let uy = dy / len;
    let start_overlap = (thickness * 0.5).clamp(1.0, 2.0);
    let end_overlap = (thickness * 1.25).clamp(2.0, 5.0);
    (
        (start.0 - ux * start_overlap, start.1 - uy * start_overlap),
        (end.0 + ux * end_overlap, end.1 + uy * end_overlap),
    )
}

/// Compute the 4 corner positions of a rotated line quad from endpoints and thickness.
fn line_quad_positions(
    start: (f32, f32),
    end: (f32, f32),
    thickness: f32,
) -> Option<[[f32; 2]; 4]> {
    let dx = end.0 - start.0;
    let dy = end.1 - start.1;
    let len = (dx * dx + dy * dy).sqrt();
    if len < 0.001 {
        return None;
    }
    let half_t = thickness / 2.0;
    let px = -dy / len * half_t;
    let py = dx / len * half_t;
    Some([
        [start.0 + px, start.1 + py],
        [start.0 - px, start.1 - py],
        [end.0 - px, end.1 - py],
        [end.0 + px, end.1 + py],
    ])
}

/// Build quads for a Line widget — a rotated quad between two anchor points.
pub(super) fn build_line_quads(
    batch: &mut QuadBatch,
    f: &wow_ui_sim::widget::Frame,
    registry: &wow_ui_sim::widget::WidgetRegistry,
    alpha: f32,
) {
    let Some(positions) = line_screen_corners(f, registry) else {
        return;
    };
    let (uvs, tint) = (line_uvs(f), line_tint(f, alpha));
    emit_resolved_line_quad(batch, f, alpha, &positions, &uvs, tint);
}

/// The layout-space bounds of everything the line draws: its thickness, arrow
/// caps, `Scale` and scroll offsets included.
pub(super) fn drawn_line_bounds(
    f: &wow_ui_sim::widget::Frame,
    registry: &wow_ui_sim::widget::WidgetRegistry,
) -> Option<wow_ui_sim::LayoutRect> {
    let (min, max) = corner_bounds(&line_screen_corners(f, registry)?);
    let scale = wow_ui_sim::render::texture::UI_SCALE;
    Some(wow_ui_sim::LayoutRect {
        x: min[0] / scale,
        y: min[1] / scale,
        width: (max[0] - min[0]) / scale,
        height: (max[1] - min[1]) / scale,
    })
}

/// The four corners the line is drawn with, in screen pixels.
fn line_screen_corners(
    f: &wow_ui_sim::widget::Frame,
    registry: &wow_ui_sim::widget::WidgetRegistry,
) -> Option<[[f32; 2]; 4]> {
    let (sp, ep, thickness) = drawn_line_ends(f, registry)?;
    // Endpoints anchor to logical geometry, but the line moves with its own subtree.
    let offset = wow_ui_sim::layout::apply_scroll_offsets(
        registry,
        f.id,
        wow_ui_sim::LayoutRect {
            x: 0.0,
            y: 0.0,
            width: 0.0,
            height: 0.0,
        },
    );
    let scale = wow_ui_sim::render::texture::UI_SCALE;
    let (sp, ep) = adjust_talent_arrow_line_caps(f, sp, ep, thickness);
    let positions = scale_on_screen(line_quad_positions(sp, ep, thickness)?, f, registry)?;
    Some(positions.map(|[x, y]| [x + offset.x * scale, y + offset.y * scale]))
}

fn line_uvs(f: &wow_ui_sim::widget::Frame) -> [[f32; 2]; 4] {
    if let Some((left, right, top, bottom)) = f.tex_coords {
        [[left, top], [left, bottom], [right, bottom], [right, top]]
    } else {
        [[0.0, 0.0], [0.0, 1.0], [1.0, 1.0], [1.0, 0.0]]
    }
}

fn line_tint(f: &wow_ui_sim::widget::Frame, alpha: f32) -> [f32; 4] {
    let vc = f.vertex_color.map(|color| color.tint());
    [
        vc.map_or(1.0, |c| c.r),
        vc.map_or(1.0, |c| c.g),
        vc.map_or(1.0, |c| c.b),
        vc.map_or(1.0, |c| c.a) * alpha,
    ]
}

fn emit_resolved_line_quad(
    batch: &mut QuadBatch,
    f: &wow_ui_sim::widget::Frame,
    alpha: f32,
    positions: &[[f32; 2]; 4],
    uvs: &[[f32; 2]; 4],
    tint: [f32; 4],
) {
    if let Some(color) = f.color_texture {
        let color_tint = [
            color.r * tint[0],
            color.g * tint[1],
            color.b * tint[2],
            color.a * alpha,
        ];
        emit_line_vertices(batch, positions, uvs, color_tint, -1, f.blend_mode);
        return;
    }
    if let Some(ref tex_path) = f.texture {
        let vertex_start = batch.vertices.len() as u32;
        emit_line_vertices(batch, positions, uvs, tint, -2, f.blend_mode);
        batch
            .texture_requests
            .push(wow_ui_sim::render::shader::TextureRequest::new(
                tex_path.clone(),
                vertex_start,
                4,
            ));
        return;
    }
    emit_line_vertices(batch, positions, uvs, tint, -1, f.blend_mode);
}

/// Push 4 vertices and 6 indices for a line quad with arbitrary positions.
fn emit_line_vertices(
    batch: &mut QuadBatch,
    positions: &[[f32; 2]; 4],
    uvs: &[[f32; 2]; 4],
    color: [f32; 4],
    tex_index: i32,
    blend_mode: BlendMode,
) {
    use wow_ui_sim::render::shader::QuadVertex;

    let base = batch.vertices.len() as u32;
    let flags = blend_mode as u32;
    for i in 0..4 {
        batch.vertices.push(QuadVertex {
            position: positions[i],
            tex_coords: uvs[i],
            color,
            tex_index,
            flags,
            local_uv: uvs[i],
            mask_tex_index: -1,
            mask_tex_coords: [0.0, 0.0],
        });
    }
    // TL(0)-BL(1)-BR(2) and TL(0)-BR(2)-TR(3)
    batch
        .indices
        .extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
}

#[cfg(test)]
mod tests {
    use super::*;
    use wow_ui_sim::widget::{Color, Frame};

    #[test]
    fn line_uvs_uses_tex_coords_when_present() {
        let mut frame = Frame::default();
        frame.tex_coords = Some((0.1, 0.9, 0.2, 0.8));

        assert_eq!(
            line_uvs(&frame),
            [[0.1, 0.2], [0.1, 0.8], [0.9, 0.8], [0.9, 0.2]]
        );
    }

    #[test]
    fn line_tint_uses_vertex_color_and_alpha() {
        let mut frame = Frame::default();
        frame.vertex_color = Some(wow_ui_sim::widget::VertexColor::Raw(Color::new(
            0.2, 0.4, 0.6, 0.5,
        )));

        assert_eq!(line_tint(&frame, 0.8), [0.2, 0.4, 0.6, 0.4]);
    }

    #[test]
    fn talent_arrow_line_caps_extend_beyond_anchors() {
        let mut frame = Frame::default();
        frame.atlas = Some("talents-arrow-line-gray".to_string());
        let start = (10.0, 20.0);
        let end = (110.0, 20.0);

        let (extended_start, extended_end) = adjust_talent_arrow_line_caps(&frame, start, end, 4.0);

        assert!(
            extended_start.0 < start.0,
            "start cap should extend backward"
        );
        assert!(extended_end.0 > end.0, "end cap should extend forward");
        assert_eq!(extended_start.1, start.1);
        assert_eq!(extended_end.1, end.1);
    }
}
