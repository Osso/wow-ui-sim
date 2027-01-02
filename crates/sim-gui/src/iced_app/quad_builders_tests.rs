use super::*;
use crate::render::glyph::GlyphAtlas;
use wow_ui_sim::render::font::LineRule;
use wow_ui_sim::widget::{Frame, TextOutline, TextSegment, WidgetRegistry, WidgetType};

fn has_glyph_color(batch: &QuadBatch, color: [f32; 4]) -> bool {
    batch
        .vertices
        .iter()
        .any(|vertex| vertex.tex_index == GLYPH_ATLAS_TEX_INDEX && vertex.color == color)
}

fn max_glyph_x(batch: &QuadBatch) -> f32 {
    batch
        .vertices
        .iter()
        .filter(|vertex| vertex.tex_index == GLYPH_ATLAS_TEX_INDEX && vertex.color[3] > 0.0)
        .map(|vertex| vertex.position[0])
        .fold(0.0, f32::max)
}

fn button_highlight_frame(
    registry: &WidgetRegistry,
    hovered_frame: Option<u64>,
) -> FrameQuadEmit<'_> {
    let widget = registry
        .get(2)
        .expect("highlight texture should be registered");
    FrameQuadEmit {
        hovered_frame,
        ..button_highlight_frame_with(registry, widget)
    }
}

/// `widget` in a 100x20 rectangle, neither pressed nor hovered.
fn button_highlight_frame_with<'a>(
    registry: &'a WidgetRegistry,
    widget: &'a Frame,
) -> FrameQuadEmit<'a> {
    FrameQuadEmit {
        id: widget.id,
        widget,
        bounds: Rectangle::new(iced::Point::ORIGIN, iced::Size::new(100.0, 20.0)),
        clip_bounds: None,
        hovered_frame: None,
        message_frames: None,
        tooltip_data: None,
        quest_blobs: None,
        unit_pins: None,
        registry,
        elapsed_secs: 0.0,
        eff_alpha: 1.0,
    }
}

fn registry_with_button_highlight(locked: bool) -> WidgetRegistry {
    let mut registry = WidgetRegistry::new();
    let mut button = Frame::new(WidgetType::Button, None, None);
    button.id = 1;
    button.highlight_locked = locked;
    let mut highlight = Frame::new(WidgetType::Texture, None, Some(1));
    highlight.id = 2;
    highlight.parent_key = Some("HighlightTexture".to_string());
    highlight.is_slot_texture = true;
    button
        .children_keys
        .insert("HighlightTexture".to_string(), highlight.id);
    registry.register(button);
    registry.register(highlight);
    registry
}

/// The body of a new mail lies on a parchment: the box itself has no ground and no border.
#[test]
fn a_bare_edit_box_draws_no_box_with_and_without_focus() {
    let mut registry = WidgetRegistry::new();
    let mut edit_box = Frame::new(WidgetType::EditBox, None, None);
    edit_box.id = 1;
    registry.register(edit_box);
    for focused in [false, true] {
        registry.get_mut_visual(1).unwrap().editbox_focused = focused;
        let widget = registry.get(1).unwrap();
        let mut batch = QuadBatch::new();
        emit_frame_quads(
            &mut batch,
            &mut None,
            button_highlight_frame_with(&registry, widget),
        );
        assert!(batch.vertices.is_empty());
    }
}

#[test]
fn button_highlight_texture_is_inactive_when_parent_not_hovered() {
    let registry = registry_with_button_highlight(false);
    let frame = button_highlight_frame(&registry, None);

    assert!(is_inactive_button_highlight_texture(&frame));
}

/// A layer texture with the key `HighlightTexture` is drawn when it is shown.
#[test]
fn a_layer_texture_with_the_highlight_key_renders_without_hover() {
    let mut registry = registry_with_button_highlight(false);
    registry.get_mut(2).unwrap().is_slot_texture = false;
    let frame = button_highlight_frame(&registry, None);

    assert!(!is_inactive_button_highlight_texture(&frame));
    let skips = |hovered| {
        crate::iced_app::button_vis::should_skip_frame(
            frame.widget,
            2,
            1.0,
            &None,
            &registry,
            hovered,
        )
    };
    assert!(!skips(None) && !skips(Some(1)));
}

#[test]
fn locked_button_highlight_texture_renders_without_hover() {
    let registry = registry_with_button_highlight(true);
    let frame = button_highlight_frame(&registry, None);

    assert!(!is_inactive_button_highlight_texture(&frame));
}

#[test]
fn hovered_button_highlight_texture_stays_out_of_generic_pass() {
    let registry = registry_with_button_highlight(false);
    let frame = button_highlight_frame(&registry, Some(1));

    assert!(is_inactive_button_highlight_texture(&frame));
}

#[test]
fn text_auto_width_disables_render_wrapping() {
    let mut frame = Frame::new(wow_ui_sim::widget::WidgetType::FontString, None, None);
    frame.word_wrap = true;
    frame.width_is_text_auto = true;

    assert!(!effective_word_wrap(&frame, true));
}

#[test]
fn explicit_text_width_keeps_render_wrapping() {
    let mut frame = Frame::new(wow_ui_sim::widget::WidgetType::FontString, None, None);
    frame.word_wrap = true;
    frame.width = 40.0;
    frame.width_is_text_auto = false;

    assert!(effective_word_wrap(&frame, true));
}

#[test]
fn fixed_width_fontstring_clips_no_wrap_text_to_bounds() {
    let mut frame = Frame::new(wow_ui_sim::widget::WidgetType::FontString, None, None);
    frame.width = 60.0;
    frame.height = 20.0;
    frame.width_is_text_auto = false;
    frame.word_wrap = false;

    let mut batch = QuadBatch::new();
    let mut font_sys = WowFontSystem::new();
    let mut glyph_atlas = GlyphAtlas::new();
    let mut text_renderer = WidgetTextRenderer {
        batch: &mut batch,
        font_sys: &mut font_sys,
        glyph_atlas: &mut glyph_atlas,
    };
    let bounds = Rectangle::new(iced::Point::ORIGIN, iced::Size::new(60.0, 20.0));

    emit_widget_text_quads(
        &mut text_renderer,
        &frame,
        WidgetTextLayout {
            text: "Open quest gossip with completed incomplete reward quests",
            bounds,
            justify_h: TextJustify::Left,
            justify_v: TextJustify::Center,
            word_wrap: frame.word_wrap,
            max_lines: 0,
            alpha: 1.0,
        },
    );

    assert!(
        max_glyph_x(&batch) <= bounds.x + bounds.width + 0.5,
        "glyph vertices should be clipped to the FontString right edge"
    );
}

/// The width of the glyphs of "HHHHHHHH" drawn at `text_scale`.
fn drawn_text_width(text_scale: f64) -> f32 {
    let mut frame = Frame::new(WidgetType::FontString, None, None);
    frame.text_scale = text_scale;
    let mut batch = QuadBatch::new();
    let mut font_sys = WowFontSystem::new();
    let mut glyph_atlas = GlyphAtlas::new();
    let mut text_renderer = WidgetTextRenderer {
        batch: &mut batch,
        font_sys: &mut font_sys,
        glyph_atlas: &mut glyph_atlas,
    };
    emit_widget_text_quads(
        &mut text_renderer,
        &frame,
        WidgetTextLayout {
            text: "HHHHHHHH",
            bounds: Rectangle::new(iced::Point::ORIGIN, iced::Size::new(600.0, 100.0)),
            justify_h: TextJustify::Left,
            justify_v: TextJustify::Center,
            word_wrap: false,
            max_lines: 0,
            alpha: 1.0,
        },
    );
    max_glyph_x(&batch)
}

#[test]
fn text_scale_scales_the_drawn_glyphs() {
    let (plain, scaled) = (drawn_text_width(1.0), drawn_text_width(2.0));
    assert!(plain > 0.0 && scaled > plain * 1.8, "{plain} {scaled}");
}

/// A backdrop is drawn from its files; its color tints them.
#[test]
fn enabled_backdrop_emits_its_background_file() {
    let mut frame = Frame::new(wow_ui_sim::widget::WidgetType::Frame, None, None);
    frame.backdrop.enabled = true;
    frame.backdrop.bg_file = Some("Interface/Test/Background".to_string());
    frame.backdrop.bg_color = Some(wow_ui_sim::widget::Color {
        r: 0.1,
        g: 0.2,
        b: 0.3,
        a: 1.0,
    });
    let mut batch = QuadBatch::default();
    backdrop::emit_backdrop_quads(
        &mut batch,
        Rectangle::new(iced::Point::new(0.0, 0.0), iced::Size::new(100.0, 50.0)),
        &frame,
        1.0,
    );
    assert_eq!(batch.texture_requests.len(), 1);
    assert_eq!(batch.vertices[0].color, [0.1, 0.2, 0.3, 1.0]);
}

#[test]
fn emit_widget_text_quads_uses_text_segment_colors() {
    let mut frame = Frame::new(wow_ui_sim::widget::WidgetType::FontString, None, None);
    frame.text = Some("AB".to_string());
    frame.text_segments = vec![
        TextSegment {
            text: "A".to_string(),
            color: Some(wow_ui_sim::widget::Color::new(1.0, 0.0, 0.0, 1.0)),
        },
        TextSegment {
            text: "B".to_string(),
            color: Some(wow_ui_sim::widget::Color::new(0.0, 1.0, 0.0, 1.0)),
        },
    ];

    let mut batch = QuadBatch::new();
    let mut font_sys = WowFontSystem::new();
    let mut glyph_atlas = GlyphAtlas::new();
    let mut text_renderer = WidgetTextRenderer {
        batch: &mut batch,
        font_sys: &mut font_sys,
        glyph_atlas: &mut glyph_atlas,
    };

    emit_widget_text_quads(
        &mut text_renderer,
        &frame,
        WidgetTextLayout {
            text: "AB",
            bounds: Rectangle::new(iced::Point::new(0.0, 0.0), iced::Size::new(80.0, 24.0)),
            justify_h: TextJustify::Left,
            justify_v: TextJustify::Center,
            word_wrap: false,
            max_lines: 0,
            alpha: 1.0,
        },
    );

    assert!(has_glyph_color(&batch, [1.0, 0.0, 0.0, 1.0]));
    assert!(has_glyph_color(&batch, [0.0, 1.0, 0.0, 1.0]));
}

fn render_fontstring_spacing(frame: &Frame, text: &str, width: f32) -> QuadBatch {
    let mut font_sys = WowFontSystem::new_without_casc();
    let mut glyph_atlas = GlyphAtlas::new();
    render_fontstring_spacing_with(frame, text, width, &mut font_sys, &mut glyph_atlas)
}

fn render_fontstring_spacing_with(
    frame: &Frame,
    text: &str,
    width: f32,
    font_sys: &mut WowFontSystem,
    glyph_atlas: &mut GlyphAtlas,
) -> QuadBatch {
    let mut batch = QuadBatch::new();
    let mut renderer = WidgetTextRenderer {
        batch: &mut batch,
        font_sys,
        glyph_atlas,
    };
    emit_widget_text_quads(
        &mut renderer,
        frame,
        WidgetTextLayout {
            text,
            bounds: Rectangle::new(iced::Point::ORIGIN, iced::Size::new(width, 160.0)),
            justify_h: TextJustify::Left,
            justify_v: TextJustify::Left,
            word_wrap: frame.word_wrap,
            max_lines: 0,
            alpha: 1.0,
        },
    );
    batch
}

fn glyph_quad_tops(batch: &QuadBatch) -> Vec<f32> {
    batch
        .vertices
        .chunks_exact(4)
        .filter(|quad| quad[0].tex_index == GLYPH_ATLAS_TEX_INDEX)
        .map(|quad| quad[0].position[1])
        .collect()
}

#[test]
fn fontstring_spacing_moves_second_rendered_line_without_moving_first() {
    let mut frame = Frame::new(WidgetType::FontString, None, None);
    frame.font_size = 16.0;
    let mut font_sys = WowFontSystem::new_without_casc();
    let mut glyph_atlas = GlyphAtlas::new();
    let zero =
        render_fontstring_spacing_with(&frame, "H\nH", 200.0, &mut font_sys, &mut glyph_atlas);
    frame.text_line_spacing = 6.0;
    let spaced =
        render_fontstring_spacing_with(&frame, "H\nH", 200.0, &mut font_sys, &mut glyph_atlas);
    let zero_tops = glyph_quad_tops(&zero);
    let spaced_tops = glyph_quad_tops(&spaced);
    assert_eq!(zero_tops.len(), 2, "both lines must rasterize glyph quads");
    assert_eq!(
        spaced_tops.len(),
        2,
        "both spaced lines must rasterize glyph quads"
    );
    assert_eq!(spaced_tops[0], zero_tops[0]);
    assert!((spaced_tops[1] - zero_tops[1] - 6.0).abs() < 0.01);
}

#[test]
fn segmented_fontstring_spacing_moves_colored_second_line() {
    let mut frame = Frame::new(WidgetType::FontString, None, None);
    frame.font_size = 16.0;
    frame.text_segments = vec![
        TextSegment {
            text: "H ".to_string(),
            color: Some(wow_ui_sim::widget::Color::new(1.0, 0.0, 0.0, 1.0)),
        },
        TextSegment {
            text: "H".to_string(),
            color: Some(wow_ui_sim::widget::Color::new(0.0, 1.0, 0.0, 1.0)),
        },
    ];
    let face = TextFace {
        path: None,
        size: 16.0,
        outline: TextOutline::None,
        shadow_room: 0,
        rule: LineRule::Pixel { px_per_unit: 1.0 },
        window: wow_ui_sim::render::inline_markup::WindowShape::STANDARD,
    };
    let width = WowFontSystem::new_without_casc().measure_text_width("H ", &face) + 1.0;
    // Only a constrained FontString wraps (f244c4223e).
    frame.width = width;
    frame.width_is_text_auto = false;
    let zero = render_fontstring_spacing(&frame, "H H", width);
    frame.text_line_spacing = 6.0;
    let spaced = render_fontstring_spacing(&frame, "H H", width);
    let red_top = |batch: &QuadBatch| {
        batch
            .vertices
            .iter()
            .find(|v| v.color == [1.0, 0.0, 0.0, 1.0])
            .expect("red glyph")
            .position[1]
    };
    let green_top = |batch: &QuadBatch| {
        batch
            .vertices
            .iter()
            .find(|v| v.color == [0.0, 1.0, 0.0, 1.0])
            .expect("green glyph")
            .position[1]
    };
    assert_eq!(red_top(&zero), red_top(&spaced));
    assert!((green_top(&spaced) - green_top(&zero) - 6.0).abs() < 0.01);
}

fn red_segments_frame(segments: [&str; 2]) -> Frame {
    let mut frame = Frame::new(WidgetType::FontString, None, None);
    frame.font_size = 16.0;
    frame.width_is_text_auto = false;
    frame.text_segments = segments
        .map(|text| TextSegment {
            text: text.to_string(),
            color: Some(wow_ui_sim::widget::Color::new(1.0, 0.0, 0.0, 1.0)),
        })
        .into();
    frame
}

/// The lines of `line_height` that hold the middle of a drawn letter.
fn drawn_line_count(batch: &QuadBatch, line_height: f32) -> usize {
    let glyphs = batch.vertices.chunks_exact(4);
    let lines: std::collections::BTreeSet<i32> = glyphs
        .map(|glyph| {
            let ys = glyph.iter().map(|vertex| vertex.position[1]);
            (ys.sum::<f32>() / 4.0 / line_height).floor() as i32
        })
        .collect();
    lines.len()
}

/// A tooltip row that Lua gives to another parent keeps its color segments and is drawn here.
#[test]
fn a_segmented_fontstring_is_drawn_in_the_lines_that_were_measured() {
    let segments = ["Charlie Delta Echo ", "Golf Hotel India Juliet Kilo Lima"];
    let text = segments.concat();
    let mut frame = red_segments_frame(segments);
    let mut font_sys = WowFontSystem::new_without_casc();
    let mut glyph_atlas = GlyphAtlas::new();
    let face = TextFace {
        path: None,
        size: 16.0,
        outline: TextOutline::None,
        shadow_room: 0,
        rule: frame.drawn_line_rule(glyph_atlas.line_px_per_unit()),
        window: glyph_atlas.window_shape(),
    };
    let line_height = line_height(16.0, face.rule).unwrap();
    for width in 80..=200 {
        let width = width as f32;
        frame.width = width;
        let height = font_sys.measure_text_height(&text, &face, Some(width), 0.0);
        let batch =
            render_fontstring_spacing_with(&frame, &text, width, &mut font_sys, &mut glyph_atlas);
        let measured = (height / line_height).round() as usize;
        assert_eq!(
            drawn_line_count(&batch, line_height),
            measured,
            "width {width}"
        );
    }
}

/// `SetSmoothScaling` values and whether the measured line height is then
/// exact: the first `true` turns its rounding off for good. The drawn lines are
/// exact with `true` only (answer 289).
#[cfg(feature = "retail-12-0-5")]
const SMOOTH_FLIPS: [(bool, bool); 4] = [(false, false), (true, true), (false, true), (true, true)];

#[test]
#[cfg(feature = "retail-12-0-5")]
fn smooth_scaling_render_measure_and_cache_flips() {
    let env = wow_ui_sim::lua_api::WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        fs = CreateFrame('Frame'):CreateFontString('SmoothRender')
        fs:SetFont('Fonts\\FRIZQT__.TTF', 12)
        fs:SetScale(1.1)
        fs:SetText('H\nH')
        fs:SetSmoothScaling(false)
    "#,
    )
    .unwrap();
    let mut font_sys = WowFontSystem::new_without_casc();
    env.set_font_system(std::rc::Rc::new(std::cell::RefCell::new(
        WowFontSystem::new_without_casc(),
    )));
    let mut atlas = GlyphAtlas::new();
    let mut tops = Vec::new();
    for (smooth, exact) in SMOOTH_FLIPS {
        env.exec(&format!("fs:SetSmoothScaling({smooth})")).unwrap();
        let batch = {
            let mut state = env.state().borrow_mut();
            let id = state.widgets.get_id_by_name("SmoothRender").unwrap();
            let frame = state.widgets.get_mut(id).unwrap();
            frame.effective_scale = 1.1;
            render_fontstring_spacing_with(frame, "H\nH", 200.0, &mut font_sys, &mut atlas)
        };
        let positions = glyph_quad_tops(&batch);
        assert_eq!(positions.len(), 2);
        let separation = positions[1] - positions[0];
        assert!((separation - if smooth { 13.2 } else { 13.0 }).abs() < 0.01);
        if exact {
            let height: f64 = env
                .eval("fs:SetText('H'); return fs:GetStringHeight()")
                .unwrap();
            assert!((height as f32 * 1.1 - 13.2).abs() < 0.01);
            env.exec("fs:SetText('H\\nH')").unwrap();
        }
        tops.push(positions);
    }
    assert_ne!(tops[0], tops[1]);
    assert_eq!(tops[0], tops[2]);
    assert_eq!(tops[1], tops[3]);
}

#[test]
#[cfg(feature = "retail-12-0-5")]
fn smooth_scaling_wrapped_render_and_cached_measurement_agree() {
    let env = wow_ui_sim::lua_api::WowLuaEnv::new().unwrap();
    env.set_font_system(std::rc::Rc::new(std::cell::RefCell::new(
        WowFontSystem::new_without_casc(),
    )));
    env.exec(
        r#"
        fs = CreateFrame('Frame'):CreateFontString('SmoothWrappedRender')
        fs:SetFont('Fonts\\FRIZQT__.TTF', 12 * 1.1)
        fs:SetWidth(24)
        fs:SetText('H H H H')
    "#,
    )
    .unwrap();
    let mut fonts = WowFontSystem::new_without_casc();
    let mut atlas = GlyphAtlas::new();
    let mut heights = Vec::new();
    for (smooth, exact) in SMOOTH_FLIPS {
        env.exec(&format!("fs:SetSmoothScaling({smooth})")).unwrap();
        let batch = {
            let state = env.state().borrow();
            let id = state.widgets.get_id_by_name("SmoothWrappedRender").unwrap();
            render_fontstring_spacing_with(
                state.widgets.get(id).unwrap(),
                "H H H H",
                24.0,
                &mut fonts,
                &mut atlas,
            )
        };
        let tops = glyph_quad_tops(&batch);
        assert_eq!(tops.len(), 4, "four real H glyphs");
        let first = tops.iter().copied().reduce(f32::min).unwrap();
        let last = tops.iter().copied().reduce(f32::max).unwrap();
        assert!(last > first, "fixture must actually wrap");
        let line_height = if smooth { 13.2 } else { 13.0 };
        let rendered_height = last - first + line_height;
        let px_per_unit = atlas.line_px_per_unit();
        let rule = if smooth {
            LineRule::Smooth {
                px_per_unit,
                face_ratio: 1.0,
                drawn: true,
            }
        } else {
            LineRule::Pixel { px_per_unit }
        };
        let shape = crate::render::glyph::TextLayoutCacheRequest {
            text: "H H H H",
            bounds: Rectangle::new(iced::Point::ORIGIN, iced::Size::new(24.0, 0.0)),
            font_path: Some("Fonts\\FRIZQT__.TTF"),
            font_size: 12.0 * 1.1,
            word_wrap: true,
            max_lines: 0,
            spacing: 0.0,
            rule,
            indent: 0.0,
        };
        let look = (TextOutline::None, (0.0, 0.0));
        let cached_height =
            crate::render::glyph::measure_text_height(&mut fonts, &mut atlas, (shape, look));
        assert!((cached_height - rendered_height).abs() < 0.01);
        if exact {
            let measured: f64 = env.eval("return fs:GetStringHeight()").unwrap();
            let lines = (rendered_height / line_height).round();
            assert!((measured as f32 - lines * 13.2).abs() < 0.01);
            // Without smooth scaling the drawn lines have whole pixels (answer 289).
            if smooth {
                assert!((measured as f32 - rendered_height).abs() < 0.01);
            }
        }
        heights.push(cached_height);
    }
    assert!(heights[1] > heights[0]);
    assert_eq!(heights[0], heights[2]);
    assert_eq!(heights[1], heights[3]);
}

// Answer 289: the measured line is exact after a changed `SetTextHeight`, the
// drawn one a whole number of pixels.
#[test]
fn set_text_height_draws_lines_on_whole_pixels() {
    let env = wow_ui_sim::lua_api::WowLuaEnv::new().unwrap();
    env.set_font_system(std::rc::Rc::new(std::cell::RefCell::new(
        WowFontSystem::new_without_casc(),
    )));
    env.exec(
        r#"
        fs = CreateFrame('Frame'):CreateFontString('HeightRender')
        fs:SetFont('Fonts\\FRIZQT__.TTF', 12)
        fs:SetText('H\nH')
        fs:SetTextHeight(13.2)
    "#,
    )
    .unwrap();
    let measured: f64 = env.eval("return fs:GetStringHeight()").unwrap();
    assert!((measured - 26.4).abs() < 0.01, "{measured}");
    let state = env.state().borrow();
    let id = state.widgets.get_id_by_name("HeightRender").unwrap();
    let frame = state.widgets.get(id).unwrap();
    let mut fonts = WowFontSystem::new_without_casc();
    let batch =
        render_fontstring_spacing_with(frame, "H\nH", 200.0, &mut fonts, &mut GlyphAtlas::new());
    let tops = glyph_quad_tops(&batch);
    assert_eq!(tops.len(), 2);
    assert_eq!(tops[1] - tops[0], 13.0);
}

#[test]
fn tooltip_line_fontstrings_do_not_render_as_generic_fontstrings() {
    let mut registry = WidgetRegistry::new();
    let mut tooltip = Frame::new(
        WidgetType::GameTooltip,
        Some("GameTooltip".to_string()),
        None,
    );
    tooltip.id = 1;
    let mut line = Frame::new(
        WidgetType::FontString,
        Some("GameTooltipTextLeft1".to_string()),
        Some(1),
    );
    line.id = 2;
    line.parent_key = Some("TextLeft1".to_string());
    line.text = Some("Tooltip line backing text must not render twice".to_string());
    registry.register(tooltip);
    registry.register(line);

    let widget = registry
        .get(2)
        .expect("tooltip line fontstring should be registered");
    let frame = FrameQuadEmit {
        id: 2,
        widget,
        bounds: Rectangle::new(iced::Point::ORIGIN, iced::Size::new(0.0, 0.0)),
        clip_bounds: None,
        hovered_frame: None,
        message_frames: None,
        tooltip_data: None,
        quest_blobs: None,
        unit_pins: None,
        registry: &registry,
        elapsed_secs: 0.0,
        eff_alpha: 1.0,
    };

    let mut batch = QuadBatch::new();
    let mut font_sys = WowFontSystem::new();
    let mut glyph_atlas = GlyphAtlas::new();
    let mut text_ctx = Some((&mut font_sys, &mut glyph_atlas));

    emit_frame_quads(&mut batch, &mut text_ctx, frame);

    assert!(
        batch
            .vertices
            .iter()
            .all(|vertex| vertex.tex_index != GLYPH_ATLAS_TEX_INDEX),
        "tooltip line backing FontStrings should not emit their own glyphs"
    );
}

/// A CheckButton with the label "AB" and, after `SetText`, a Text FontString
/// with the same text.
fn registry_with_check_button_label() -> WidgetRegistry {
    let mut registry = WidgetRegistry::new();
    let mut button = Frame::new(WidgetType::CheckButton, None, None);
    button.id = 1;
    button.text = Some("AB".to_string());
    button.children_keys.insert("Text".to_string(), 2);
    let mut label = Frame::new(WidgetType::FontString, None, Some(1));
    label.id = 2;
    label.text = button.text.clone();
    registry.register(button);
    registry.register(label);
    registry
}

fn check_button_part(registry: &WidgetRegistry, id: u64) -> FrameQuadEmit<'_> {
    let widget = registry.get(id).expect("part should be registered");
    button_highlight_frame_with(registry, widget)
}

#[test]
fn check_button_with_a_text_child_draws_its_label_once() {
    let registry = registry_with_check_button_label();
    let mut font_sys = WowFontSystem::new_without_casc();
    let mut glyph_atlas = GlyphAtlas::new();
    let mut text_ctx = Some((&mut font_sys, &mut glyph_atlas));
    let mut batch = QuadBatch::new();

    let button_part = check_button_part(&registry, 1);
    button::emit_checkbutton_quads(&mut batch, &mut text_ctx, &button_part);
    emit_fontstring_quads(&mut batch, &mut text_ctx, &check_button_part(&registry, 2));

    let glyph_vertices = batch
        .vertices
        .iter()
        .filter(|vertex| vertex.tex_index == GLYPH_ATLAS_TEX_INDEX)
        .count();
    assert_eq!(glyph_vertices, 2 * 4, "one quad for each of the two glyphs");
}
