use super::{
    GLYPH_ATLAS_SIZE, GlyphAtlas, PreparedBufferTextRequest, SwashContent, TextShapeRequest,
    build_glyph_entry, emit_prepared_buffer_text_quads, emit_text_quads, glyph_atlas_pixel_offset,
    shape_text_to_runs, subpixel_mask_alpha, write_glyph_pixels,
};
use crate::render::inline_markup::WindowShape;
use crate::render::shader::QuadBatch;
use iced::{Point, Rectangle, Size};
use wow_ui_sim::font::{LineRule, TextFace, WowFontSystem};
use wow_ui_sim::widget::{TextJustify, TextOutline};

/// Nothing but the steps of the letters follows whole pixels.
const SMOOTH: LineRule = LineRule::Smooth {
    px_per_unit: 1.0,
    face_ratio: 1.0,
    drawn: true,
};

#[test]
fn subpixel_mask_alpha_averages_rgb_channels() {
    assert_eq!(subpixel_mask_alpha(0, 0, 0), 0);
    assert_eq!(subpixel_mask_alpha(255, 255, 255), 255);
    assert_eq!(subpixel_mask_alpha(255, 0, 0), 85);
    assert_eq!(subpixel_mask_alpha(0, 255, 128), 127);
}

#[test]
fn glyph_entry_keeps_left_and_top_placement_offsets() {
    let entry = build_glyph_entry(8, 16, 20, 30, 4, 7);
    assert_eq!(entry.left, 4);
    assert_eq!(entry.top, 7);
}

#[test]
fn write_mask_glyph_pixels_writes_white_with_source_alpha() {
    let mut pixels = blank_atlas_pixels();
    write_glyph_pixels(&mut pixels, 2, 3, 2, 1, &[12, 240], SwashContent::Mask);

    assert_eq!(rgba_at(&pixels, 2, 3), [255, 255, 255, 12]);
    assert_eq!(rgba_at(&pixels, 3, 3), [255, 255, 255, 240]);
}

#[test]
fn write_color_glyph_pixels_copies_source_rgba() {
    let mut pixels = blank_atlas_pixels();
    write_glyph_pixels(
        &mut pixels,
        4,
        5,
        1,
        2,
        &[10, 20, 30, 40, 50, 60, 70, 80],
        SwashContent::Color,
    );

    assert_eq!(rgba_at(&pixels, 4, 5), [10, 20, 30, 40]);
    assert_eq!(rgba_at(&pixels, 4, 6), [50, 60, 70, 80]);
}

#[test]
fn write_subpixel_glyph_pixels_writes_white_with_averaged_alpha() {
    let mut pixels = blank_atlas_pixels();
    write_glyph_pixels(
        &mut pixels,
        6,
        7,
        1,
        2,
        &[255, 0, 0, 0, 255, 128],
        SwashContent::SubpixelMask,
    );

    assert_eq!(rgba_at(&pixels, 6, 7), [255, 255, 255, 85]);
    assert_eq!(rgba_at(&pixels, 6, 8), [255, 255, 255, 127]);
}

#[test]
fn zero_font_size_emits_no_text_quads() {
    let mut batch = QuadBatch::new();
    let mut fonts = WowFontSystem::new();
    let mut glyphs = GlyphAtlas::new();

    emit_text_quads(
        &mut batch,
        &mut fonts,
        &mut glyphs,
        crate::render::glyph::StyledTextRequest {
            shape: crate::render::glyph::TextLayoutCacheRequest {
                text: "Collections",
                bounds: Rectangle::new(Point::ORIGIN, Size::new(120.0, 20.0)),
                font_path: None,
                font_size: 0.0,
                word_wrap: false,
                max_lines: 0,
                spacing: 0.0,
                rule: SMOOTH,
                indent: 0.0,
            },
            style: crate::render::glyph::TextStyle {
                color: [1.0, 1.0, 1.0, 1.0],
                justify_h: TextJustify::Left,
                justify_v: TextJustify::Center,
                shadow: None,
                shadow_offset: (0.0, 0.0),
                outline: TextOutline::None,
                alpha_gradient: None,
            },
            pre_stripped: None,
        },
        0,
    );

    assert_eq!(batch.quad_count(), 0);
}

#[test]
fn glyph_raster_scale_uses_native_texels_without_resizing_layout() {
    let mut fonts = WowFontSystem::new();
    let rule = LineRule::Pixel { px_per_unit: 1.0 };
    let bounds = Rectangle::new(Point::new(10.25, 20.25), Size::new(120.0, 40.0));
    let (shaped, expected_height) = shape_text_to_runs(
        &mut fonts,
        TextShapeRequest {
            text: "M",
            face: TextFace {
                path: None,
                size: 16.0,
                outline: TextOutline::None,
                shadow_room: 0,
                rule,
                window: WindowShape::STANDARD,
            },
            bounds_width: bounds.width,
            bounds_height: bounds.height,
            word_wrap: false,
            max_lines: 0,
            spacing: 0.0,
            indent: 0.0,
        },
    );
    let logical_run = shaped.head.layout_runs().next().unwrap();
    let baseline = fonts.line_baseline(&shaped.head, rule).unwrap();
    let line_y = logical_run.line_top + baseline;

    let [base_span, native_span] = [1.0, 2.75].map(|scale| {
        let mut glyphs = GlyphAtlas::with_raster_scale(scale);
        let mut batch = QuadBatch::new();
        emit_text_quads(
            &mut batch,
            &mut fonts,
            &mut glyphs,
            crate::render::glyph::StyledTextRequest {
                shape: crate::render::glyph::TextLayoutCacheRequest {
                    text: "M",
                    bounds,
                    font_path: None,
                    font_size: 16.0,
                    word_wrap: false,
                    max_lines: 0,
                    spacing: 0.0,
                    rule,
                    indent: 0.0,
                },
                style: crate::render::glyph::TextStyle {
                    color: [1.0; 4],
                    justify_h: TextJustify::Left,
                    justify_v: TextJustify::Left,
                    shadow: None,
                    shadow_offset: (0.0, 0.0),
                    outline: TextOutline::None,
                    alpha_gradient: None,
                },
                pre_stripped: None,
            },
            0,
        );

        let layout = glyphs.shape_cache.values().next().unwrap();
        assert_eq!(layout.total_height, expected_height);
        assert_eq!(layout.runs[0].line_y, line_y);
        assert_eq!(layout.runs[0].line_w, logical_run.line_w);
        let (key, glyph) = glyphs.entries.iter().next().unwrap();
        assert_eq!(f32::from_bits(key.font_size_bits), 16.0 * scale);
        assert_eq!(batch.quad_count(), 1);

        let top_left = batch.vertices[0];
        let bottom_right = batch.vertices[2];
        let raster_span = [glyph.width as f32, glyph.height as f32];
        for (axis, texels) in raster_span.into_iter().enumerate() {
            let uv_span = bottom_right.tex_coords[axis] - top_left.tex_coords[axis];
            assert_eq!(uv_span * GLYPH_ATLAS_SIZE as f32, texels);
            let layout_span = bottom_right.position[axis] - top_left.position[axis];
            assert!((layout_span * scale - texels).abs() < 0.001);
            let start = top_left.position[axis] * scale;
            assert!((start - start.round()).abs() < 0.001);
        }

        let mut prepared = QuadBatch::new();
        emit_prepared_buffer_text_quads(
            &mut prepared,
            &mut fonts,
            &mut glyphs,
            PreparedBufferTextRequest {
                buffer: &shaped.head,
                marked_text: "",
                bounds,
                spacing: 0.0,
                rule,
                justify_h: TextJustify::Left,
                justify_v: TextJustify::Left,
                color: [1.0; 4],
                glyph_tex_index: 0,
                shadow_color: None,
                shadow_offset: (0.0, 0.0),
                outline: TextOutline::None,
            },
        );
        assert_eq!(prepared.quad_count(), batch.quad_count());
        for (prepared, cached) in prepared.vertices.iter().zip(batch.vertices) {
            assert_eq!(prepared.position, cached.position);
            assert_eq!(prepared.tex_coords, cached.tex_coords);
        }
        raster_span
    });
    assert!(native_span[0] > base_span[0] * 2.0);
    assert!(native_span[1] > base_span[1] * 2.0);

    let glyph = &logical_run.glyphs[0];
    let oversized_scale = (GLYPH_ATLAS_SIZE * 2) as f32 / glyph.font_size;
    let oversized_key = glyph.physical((0.0, 0.0), oversized_scale).cache_key;
    let mut oversized_atlas = GlyphAtlas::with_raster_scale(oversized_scale);
    assert!(
        oversized_atlas
            .ensure_glyph(&mut fonts, oversized_key)
            .is_none()
    );
    assert!(!fonts.swash_cache.image_cache.contains_key(&oversized_key));
}

fn blank_atlas_pixels() -> Vec<u8> {
    vec![0; (GLYPH_ATLAS_SIZE * GLYPH_ATLAS_SIZE * 4) as usize]
}

fn rgba_at(pixels: &[u8], x: u32, y: u32) -> [u8; 4] {
    let offset = glyph_atlas_pixel_offset(x, y);
    pixels[offset..offset + 4].try_into().expect("rgba pixel")
}

const BOUNDS_WIDTH: f32 = 90.0;

/// The quads `emit_text_quads` draws for `text`.
fn emitted_text(
    text: &str,
    justify_h: TextJustify,
    indent: f32,
    outline: TextOutline,
) -> QuadBatch {
    let style = crate::render::glyph::TextStyle {
        color: [1.0; 4],
        justify_h,
        justify_v: TextJustify::Left,
        shadow: None,
        shadow_offset: (0.0, 0.0),
        outline,
        alpha_gradient: None,
    };
    emitted_styled_text(text, indent, style)
}

fn emitted_styled_text(
    text: &str,
    indent: f32,
    style: crate::render::glyph::TextStyle,
) -> QuadBatch {
    let mut fonts = WowFontSystem::new();
    let mut glyphs = GlyphAtlas::new();
    let mut batch = QuadBatch::new();
    emit_text_quads(
        &mut batch,
        &mut fonts,
        &mut glyphs,
        crate::render::glyph::StyledTextRequest {
            shape: crate::render::glyph::TextLayoutCacheRequest {
                text,
                bounds: Rectangle::new(Point::ORIGIN, Size::new(BOUNDS_WIDTH, 80.0)),
                font_path: None,
                font_size: 16.0,
                word_wrap: true,
                max_lines: 0,
                spacing: 0.0,
                rule: SMOOTH,
                indent,
            },
            style,
            pre_stripped: None,
        },
        0,
    );
    batch
}

/// Left and right edge of each line `emit_text_quads` draws, top line first.
/// `text` holds only `M`, so the quads of one line share their top edge.
fn line_edges(text: &str, justify_h: TextJustify, indent: f32) -> Vec<(f32, f32)> {
    let batch = emitted_text(text, justify_h, indent, TextOutline::None);
    let mut lines: Vec<(f32, f32, f32)> = Vec::new();
    for quad in batch.vertices.chunks(4) {
        let [left, top] = quad[0].position;
        let right = quad[2].position[0];
        match lines.iter_mut().find(|line| line.0 == top) {
            Some(line) => *line = (top, line.1.min(left), line.2.max(right)),
            None => lines.push((top, left, right)),
        }
    }
    lines.sort_by(|a, b| a.0.total_cmp(&b.0));
    lines.into_iter().map(|(_, l, r)| (l, r)).collect()
}

/// The first line stays; the second moves by `shift` from where it is without
/// the indent.
fn assert_second_line_shift(text: &str, justify_h: TextJustify, shift: f32) {
    let plain = line_edges(text, justify_h, 0.0);
    let indented = line_edges(text, justify_h, 15.0);
    assert_eq!(
        (plain.len(), indented.len()),
        (2, 2),
        "{plain:?} {indented:?}"
    );
    assert_eq!(indented[0], plain[0]);
    assert!(
        (indented[1].0 - plain[1].0 - shift).abs() < 0.01,
        "{plain:?} {indented:?}"
    );
    assert!(
        (indented[1].1 - plain[1].1 - shift).abs() < 0.01,
        "{plain:?} {indented:?}"
    );
}

#[test]
fn indented_wrap_moves_the_wrapped_line_by_justification() {
    for text in ["MMMM MMMM", "MMMM\nMMMM"] {
        assert_second_line_shift(text, TextJustify::Left, 15.0);
        assert_second_line_shift(text, TextJustify::Right, -15.0);
        assert_second_line_shift(text, TextJustify::Center, 0.0);
    }
}

/// The place of the first line is the one it has before a newline, within the pixel
/// that an end width differs from a step; the space at the break does not move it
/// (answer 291), also before a word that is itself broken.
#[test]
fn a_space_at_a_break_does_not_move_a_drawn_line() {
    for justify_h in [TextJustify::Center, TextJustify::Right] {
        let alone = line_edges("MMMM\nMMMM", justify_h, 0.0)[0];
        for text in ["MMMM MMMM", "MMMM MMMMMMMMMMMM"] {
            let first = line_edges(text, justify_h, 0.0)[0];
            let moved = (first.0 - alone.0).abs();
            assert!(moved <= 1.0, "{text}, {justify_h:?}: {first:?} {alone:?}");
        }
    }
}

/// How far each black copy of one glyph lies from the glyph, as (x, y), sorted.
fn outline_copies(outline: TextOutline) -> Vec<(i32, i32)> {
    let batch = emitted_text("M", TextJustify::Left, 0.0, outline);
    let quads: Vec<_> = batch.vertices.chunks(4).map(|quad| quad[0]).collect();
    let (glyph, copies) = quads.split_last().expect("the glyph");
    assert_ne!(glyph.color[..3], [0.0; 3], "the glyph itself is drawn last");
    let mut copies: Vec<(i32, i32)> = copies
        .iter()
        .map(|copy| {
            assert_eq!(copy.color[..3], [0.0; 3]);
            let [x, y] = [0, 1].map(|axis| copy.position[axis] - glyph.position[axis]);
            (x.round() as i32, y.round() as i32)
        })
        .collect();
    copies.sort_unstable();
    copies
}

/// The eight points at `distance` in the straight and diagonal directions.
fn ring(distance: i32) -> Vec<(i32, i32)> {
    let steps = [-distance, 0, distance];
    steps
        .iter()
        .flat_map(|x| steps.iter().map(move |y| (*x, *y)))
        .filter(|point| *point != (0, 0))
        .collect()
}

/// The shadow lies under the outline, and the outline under the fill (answer 725).
#[test]
fn the_shadow_is_drawn_before_the_outline_and_the_fill() {
    const RED: [f32; 4] = [1.0, 0.0, 0.0, 1.0];
    let style = crate::render::glyph::TextStyle {
        color: [1.0; 4],
        justify_h: TextJustify::Left,
        justify_v: TextJustify::Left,
        shadow: Some(RED),
        shadow_offset: (1.0, -1.0),
        outline: TextOutline::Outline,
        alpha_gradient: None,
    };
    let batch = emitted_styled_text("M", 0.0, style);
    let colors: Vec<_> = batch.vertices.chunks(4).map(|quad| quad[0].color).collect();
    let mut expected = vec![[0.0, 0.0, 0.0, 1.0]; 10];
    expected[0] = RED;
    expected[9] = [1.0; 4];
    assert_eq!(colors, expected);
}

#[test]
fn a_thick_outline_has_no_gap_beside_the_glyph() {
    assert!(outline_copies(TextOutline::None).is_empty());
    assert_eq!(outline_copies(TextOutline::Outline), ring(1));
    let mut both = [ring(1), ring(2)].concat();
    both.sort_unstable();
    assert_eq!(outline_copies(TextOutline::ThickOutline), both);
}
