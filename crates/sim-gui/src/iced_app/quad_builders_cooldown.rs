//! Cooldown widget quad emitters.

#[cfg(all(test, feature = "retail-12-0-5"))]
#[path = "quad_builders_cooldown/countdown_formatter_tests.rs"]
mod countdown_formatter_tests;

use iced::{Point, Rectangle, Size};

use crate::render::{BlendMode, QuadBatch, QuadVertex};
use wow_ui_sim::widget::{CooldownPart, CooldownSource, Frame, texture_alpha_byte};

use super::{
    FrameQuadEmit, WidgetTextLayout, WidgetTextRenderer, clip_deformed_texture, color_with_alpha,
    emit_widget_text_quads,
};

/// Emit the quads a Cooldown draws at its own key: swipe and bling.
pub(super) fn emit_cooldown_quads(batch: &mut QuadBatch, frame: &FrameQuadEmit<'_>) {
    build_cooldown_quads(
        batch,
        frame.bounds,
        frame.widget,
        frame.elapsed_secs,
        frame.eff_alpha,
    );
    emit_cooldown_bling_overlay(batch, frame);
}

/// Emit the part of `cooldown` that the region `frame` draws, in the rect of
/// the Cooldown.
pub(super) fn emit_cooldown_part(
    batch: &mut QuadBatch,
    text_ctx: &mut Option<(
        &mut wow_ui_sim::render::font::WowFontSystem,
        &mut crate::render::glyph::GlyphAtlas,
    )>,
    frame: &FrameQuadEmit<'_>,
    (cooldown, part): (&Frame, CooldownPart),
) {
    let owner = FrameQuadEmit {
        id: cooldown.id,
        widget: cooldown,
        ..*frame
    };
    match part {
        CooldownPart::Edge => emit_cooldown_edge_overlay(batch, &owner),
        CooldownPart::Countdown => emit_cooldown_countdown_text(batch, text_ctx, &owner),
    }
}

/// Build a cooldown swipe overlay quad.
pub(super) fn build_cooldown_quads(
    batch: &mut QuadBatch,
    bounds: Rectangle,
    f: &wow_ui_sim::widget::Frame,
    elapsed_secs: f64,
    alpha: f32,
) {
    if !f.cooldown_draw_swipe {
        return;
    }
    let Some(progress) = running_progress(f, elapsed_secs) else {
        return;
    };
    let sweep = swipe_sweep(f, progress);
    let color = color_with_alpha(&f.cooldown_swipe.color, alpha);
    match &f.cooldown_swipe.source {
        Some(CooldownSource::File(path)) => {
            batch.push_cooldown_swipe_path(bounds, sweep, path, color, f.cooldown_tex_coord_range);
        }
        Some(CooldownSource::Color) => batch.push_cooldown_swipe(bounds, sweep, color),
        None => {}
    }
}

/// The elapsed part of a running cooldown, 0 to 1.
fn running_progress(f: &Frame, elapsed_secs: f64) -> Option<f32> {
    if f.cooldown_duration <= 0.0 {
        return None;
    }
    let elapsed = cooldown_elapsed_since_start(f, elapsed_secs) / f.cooldown_duration;
    (elapsed < 1.0).then(|| elapsed.max(0.0) as f32)
}

/// The open part of the swipe: its length and its clockwise start, in turns from 12 o'clock.
/// A reversed swipe covers the elapsed part instead, also clockwise: `Blizzard_UIWidgetTemplateBase.lua`
/// draws `SingleFillClockwise` with `SetReverse(true)` and the plain percentage.
/// INFERRED: a positive rotation moves the start clockwise. The swipe texture does not turn.
fn swipe_sweep(f: &wow_ui_sim::widget::Frame, progress: f32) -> [f32; 2] {
    let start = f.rotation / std::f32::consts::TAU;
    if f.cooldown_reverse {
        [1.0 - progress, start + progress]
    } else {
        [progress, start]
    }
}

/// The edge stands at the moving side of the swipe, the same with and without `reverse`. The frame
/// cuts the scaled picture: it shows the middle 70.7 % of a plain edge and all of a circular edge.
pub(super) fn emit_cooldown_edge_overlay(batch: &mut QuadBatch, frame: &FrameQuadEmit<'_>) {
    let f = frame.widget;
    if !f.cooldown_draw_edge {
        return;
    }
    let Some(progress) = running_progress(f, frame.elapsed_secs) else {
        return;
    };
    let start = batch.vertices.len();
    let color = color_with_alpha(&f.cooldown_edge.color, frame.eff_alpha);
    match &f.cooldown_edge.source {
        Some(CooldownSource::File(path)) => {
            batch.push_textured_path(frame.bounds, path, color, BlendMode::Alpha);
        }
        Some(CooldownSource::Color) => batch.push_solid(frame.bounds, color),
        None => return,
    }
    let angle = f.rotation + progress * std::f32::consts::TAU;
    turn_about_center(
        &mut batch.vertices[start..],
        frame.bounds,
        frame.bounds.size(),
        angle,
        f.cooldown_edge_scale as f32,
    );
    clip_deformed_texture(batch, start, frame.bounds);
}

/// Scale the vertices of a quad on `bounds` and turn them clockwise about its center.
/// `unit` is the size that counts as 1 on each axis: the size of `bounds` turns a stretched picture.
fn turn_about_center(
    vertices: &mut [QuadVertex],
    bounds: Rectangle,
    unit: Size,
    angle: f32,
    scale: f32,
) {
    let (sin, cos) = angle.sin_cos();
    let center = bounds.center();
    for vertex in vertices {
        let x = (vertex.position[0] - center.x) / unit.width * scale;
        let y = (vertex.position[1] - center.y) / unit.height * scale;
        vertex.position = [
            center.x + (x * cos - y * sin) * unit.width,
            center.y + (x * sin + y * cos) * unit.height,
        ];
    }
}

/// Alpha factor, scale of the texture coordinates and angle in radians, at each sixth of the bling
/// (clean-room answer 521).
const BLING_STEPS: [[f32; 3]; 7] = [
    [0.0, 1.0, 0.0],
    [0.5, 0.699301, -0.130376],
    [1.0, 0.540541, -0.259181],
    [0.75, 0.628931, -0.392699],
    [0.5, 0.751880, -0.518363],
    [0.25, 0.625, -0.651881],
    [0.0, 0.869565, -0.785398],
];

/// The row of `BLING_STEPS` at `time`, 0 to 1000.
fn bling_look(time: f32) -> [f32; 3] {
    let index = ((time * 0.006) as usize).min(5);
    let part = (time - index as f32 * 1000.0 / 6.0) * 0.006;
    let (from, to) = (BLING_STEPS[index], BLING_STEPS[index + 1]);
    std::array::from_fn(|column| from[column] + part * (to[column] - from[column]))
}

/// The elapsed part of a running bling, 0 to 999.
fn bling_time(f: &Frame, elapsed_secs: f64) -> Option<f32> {
    let remaining = (f.cooldown_bling_end? - elapsed_secs) * 1000.0 / f.cooldown_mod_rate;
    let time = (1000.0 - remaining).round().max(0.0);
    (time < 1000.0).then_some(time as f32)
}

pub(super) fn emit_cooldown_bling_overlay(batch: &mut QuadBatch, frame: &FrameQuadEmit<'_>) {
    let f = frame.widget;
    if !f.cooldown_draw_bling {
        return;
    }
    let (Some(time), Some(source)) = (bling_time(f, frame.elapsed_secs), &f.cooldown_bling.source)
    else {
        return;
    };
    let [alpha, uv_scale, angle] = bling_look(time);
    let mut color = color_with_alpha(&f.cooldown_bling.color, frame.eff_alpha);
    let alpha_byte = (f32::from(texture_alpha_byte(f.cooldown_bling.color.a)) * alpha).trunc();
    color[3] = alpha_byte / 255.0 * frame.eff_alpha;
    if cfg!(modern_retail_api) {
        push_turned_bling(batch, frame.bounds, source, color, (uv_scale, angle));
    } else {
        push_bling_with_turned_texture(batch, frame.bounds, source, color, (uv_scale, angle));
    }
}

/// The modern clients turn the quad: its corners can leave the frame.
/// INFERRED: the negative angle turns it clockwise.
fn push_turned_bling(
    batch: &mut QuadBatch,
    bounds: Rectangle,
    source: &CooldownSource,
    color: [f32; 4],
    (uv_scale, angle): (f32, f32),
) {
    let start = batch.vertices.len();
    let low = (1.0 - uv_scale) / 2.0;
    let uvs = Rectangle::new(Point::new(low, low), Size::new(uv_scale, uv_scale));
    match source {
        CooldownSource::File(path) => {
            batch.push_textured_path_uv(bounds, uvs, path, color, BlendMode::Additive);
        }
        CooldownSource::Color => batch.push_quad(bounds, uvs, color, -1, BlendMode::Additive),
    }
    let pixel = Size::new(1.0, 1.0);
    turn_about_center(&mut batch.vertices[start..], bounds, pixel, -angle, 1.0);
}

/// The older clients turn the texture coordinates in a fixed quad. The whole texture turned the
/// other way and cut at the frame is the same picture and reads nothing beside the texture.
fn push_bling_with_turned_texture(
    batch: &mut QuadBatch,
    bounds: Rectangle,
    source: &CooldownSource,
    color: [f32; 4],
    (uv_scale, angle): (f32, f32),
) {
    let start = batch.vertices.len();
    match source {
        CooldownSource::File(path) => {
            batch.push_textured_path(bounds, path, color, BlendMode::Additive);
            let vertices = &mut batch.vertices[start..];
            turn_about_center(vertices, bounds, bounds.size(), -angle, 1.0 / uv_scale);
            clip_deformed_texture(batch, start, bounds);
        }
        CooldownSource::Color => {
            let whole = Rectangle::new(Point::ORIGIN, Size::new(1.0, 1.0));
            batch.push_quad(bounds, whole, color, -1, BlendMode::Additive);
        }
    }
}

pub(super) fn emit_cooldown_countdown_text(
    batch: &mut QuadBatch,
    text_ctx: &mut Option<(
        &mut wow_ui_sim::render::font::WowFontSystem,
        &mut crate::render::glyph::GlyphAtlas,
    )>,
    frame: &FrameQuadEmit<'_>,
) {
    let f = frame.widget;
    let Some(remaining) = cooldown_remaining_seconds(f, frame.elapsed_secs) else {
        return;
    };
    let Some((font_sys, glyph_atlas)) = text_ctx.as_mut() else {
        return;
    };
    let Some(text) = cooldown_countdown_text(f, remaining) else {
        return;
    };
    let Some(countdown_id) = f.cooldown_countdown_font_string_id else {
        return;
    };
    let Some(countdown_frame) = frame.registry.get(countdown_id) else {
        return;
    };
    let mut text_renderer = WidgetTextRenderer {
        batch,
        font_sys,
        glyph_atlas,
    };
    emit_widget_text_quads(
        &mut text_renderer,
        countdown_frame,
        WidgetTextLayout {
            text: &text,
            bounds: frame.bounds,
            justify_h: countdown_frame.justify_h,
            justify_v: countdown_frame.justify_v,
            word_wrap: false,
            max_lines: 1,
            alpha: frame.eff_alpha,
        },
    );
}

fn cooldown_remaining_seconds(f: &wow_ui_sim::widget::Frame, elapsed_secs: f64) -> Option<f64> {
    f.cooldown_remaining_seconds(elapsed_secs)
}

fn cooldown_elapsed_since_start(f: &wow_ui_sim::widget::Frame, elapsed_secs: f64) -> f64 {
    f.cooldown_elapsed_since_start(elapsed_secs)
}

pub(super) fn cooldown_countdown_text(
    f: &wow_ui_sim::widget::Frame,
    remaining: f64,
) -> Option<String> {
    if f.cooldown_has_countdown_formatter {
        return f.cooldown_formatted_countdown_text.clone();
    }
    let exact = f.cooldown_use_aura_display_time;
    let has_decimal = remaining < f.cooldown_countdown_milliseconds_threshold_seconds;
    let seconds = if exact || has_decimal {
        remaining
    } else {
        remaining.ceil()
    };
    let threshold = f.cooldown_countdown_abbrev_threshold_seconds;
    if threshold < 3600.0 && (60.0..threshold).contains(&seconds) {
        let seconds = seconds as i64;
        let text = duration_text("MIN_SEC", "%d", &(seconds / 60).to_string())?;
        return Some(text.replacen("%02d", &format!("{:02}", seconds % 60), 1));
    }
    if has_decimal {
        return duration_text("TEN_SEC", "%.1f", &format!("{remaining:.1}"));
    }
    largest_unit_text(seconds, !exact)
}

/// The global string `COOLDOWN_DURATION_` + `unit` of the client with a value.
fn duration_text(unit: &str, placeholder: &str, value: &str) -> Option<String> {
    let pattern =
        wow_ui_sim::global_strings::get_global_string(&format!("COOLDOWN_DURATION_{unit}"))?;
    Some(pattern.replacen(placeholder, value, 1))
}

/// Rounding up goes from unit to unit, so 3541 seconds are 60 minutes and thus one hour.
fn largest_unit_text(seconds: f64, round_up: bool) -> Option<String> {
    let mut count = seconds as i64;
    let mut unit = "SEC";
    for (size, next) in [(60, "MIN"), (60, "HOURS"), (24, "DAYS")] {
        if count < size {
            break;
        }
        count = if round_up {
            (count + size - 1) / size
        } else {
            count / size
        };
        unit = next;
    }
    duration_text(unit, "%d", &count.to_string())
}

#[cfg(test)]
mod tests {
    use super::{
        bling_look, build_cooldown_quads, cooldown_countdown_text, cooldown_remaining_seconds,
        emit_cooldown_bling_overlay, emit_cooldown_edge_overlay,
    };
    use crate::iced_app::quad_builders::FrameQuadEmit;
    use crate::render::{BlendMode, QuadBatch, QuadVertex};
    use iced::{Point, Rectangle, Size};
    use wow_ui_sim::widget::{
        Color, CooldownLayer, CooldownSource, Frame, WidgetRegistry, WidgetType,
    };

    fn file_layer(path: &str) -> CooldownLayer {
        CooldownLayer {
            source: Some(CooldownSource::File(path.to_string())),
            color: Color::rgb(1.0, 1.0, 1.0),
        }
    }

    #[test]
    fn cooldown_swipe_uses_normalized_local_uvs_and_configured_sample_uvs() {
        let mut batch = QuadBatch::new();
        let mut cooldown = Frame::new(WidgetType::Cooldown, None, None);
        cooldown.cooldown_duration = 10.0;
        cooldown.cooldown_start = 0.0;
        cooldown.cooldown_tex_coord_range = Some((0.2, 0.3, 0.8, 0.9));
        cooldown.cooldown_swipe = file_layer("Interface/CooldownSwipe");

        build_cooldown_quads(
            &mut batch,
            Rectangle::new(Point::new(10.0, 20.0), Size::new(40.0, 50.0)),
            &cooldown,
            2.5,
            1.0,
        );

        assert_eq!(
            batch.vertices.len(),
            4,
            "cooldown should emit one swipe quad"
        );
        assert_eq!(batch.vertices[0].local_uv, [0.0, 0.0]);
        assert_eq!(batch.vertices[1].local_uv, [1.0, 0.0]);
        assert_eq!(batch.vertices[2].local_uv, [1.0, 1.0]);
        assert_eq!(batch.vertices[3].local_uv, [0.0, 1.0]);
        assert_eq!(batch.vertices[0].tex_coords, [0.2, 0.3]);
        assert_eq!(batch.vertices[1].tex_coords, [0.8, 0.3]);
        assert_eq!(batch.vertices[2].tex_coords, [0.8, 0.9]);
        assert_eq!(batch.vertices[3].tex_coords, [0.2, 0.9]);
        assert_eq!(batch.texture_requests.len(), 1);
        assert_eq!(batch.texture_requests[0].path, "Interface/CooldownSwipe");
    }

    #[test]
    fn cooldown_swipe_progress_does_not_depend_on_the_mod_rate() {
        let bounds = Rectangle::new(Point::new(10.0, 20.0), Size::new(40.0, 50.0));
        let mut cooldown = Frame::new(WidgetType::Cooldown, None, None);
        cooldown.cooldown_swipe.source = Some(CooldownSource::Color);
        // A cooldown of 10 s; the widget stores the duration divided by the rate.
        for (mod_rate, stored) in [(1.0, 10.0), (2.0, 5.0), (0.5, 20.0)] {
            cooldown.cooldown_mod_rate = mod_rate;
            cooldown.cooldown_duration = stored;
            for (reverse, sweep) in [(false, [0.25, 0.0]), (true, [0.75, 0.25])] {
                cooldown.cooldown_reverse = reverse;
                let mut batch = QuadBatch::new();
                build_cooldown_quads(&mut batch, bounds, &cooldown, 2.5, 1.0);
                assert_eq!(
                    batch.vertices[0].mask_tex_coords, sweep,
                    "rate {mod_rate}, reverse {reverse}: 2.5 s of 10 s"
                );
            }
        }
    }

    #[test]
    fn a_layer_without_a_source_draws_nothing() {
        let mut cooldown = Frame::new(WidgetType::Cooldown, None, None);
        cooldown.cooldown_duration = 10.0;
        cooldown.cooldown_swipe.source = None;
        let mut batch = QuadBatch::new();
        let bounds = Rectangle::new(Point::ORIGIN, Size::new(40.0, 40.0));
        build_cooldown_quads(&mut batch, bounds, &cooldown, 2.5, 1.0);
        assert!(batch.vertices.is_empty());
        cooldown.cooldown_swipe.source = Some(CooldownSource::Color);
        cooldown.cooldown_swipe.color = Color::new(0.0, 0.0, 0.0, 0.8);
        build_cooldown_quads(&mut batch, bounds, &cooldown, 2.5, 0.5);
        assert_eq!(batch.vertices.len(), 4);
        assert_eq!(batch.vertices[0].color, [0.0, 0.0, 0.0, 0.4]);
    }

    /// The form of the renown and honor rings: a quarter from the bottom covers the lower left.
    #[test]
    fn a_rotated_reversed_swipe_starts_at_the_rotation() {
        let mut cooldown = Frame::new(WidgetType::Cooldown, None, None);
        cooldown.cooldown_duration = 10.0;
        cooldown.cooldown_reverse = true;
        cooldown.rotation = std::f32::consts::PI;
        cooldown.cooldown_swipe.source = Some(CooldownSource::Color);
        let mut batch = QuadBatch::new();
        let bounds = Rectangle::new(Point::ORIGIN, Size::new(40.0, 40.0));
        build_cooldown_quads(&mut batch, bounds, &cooldown, 2.5, 1.0);
        assert_eq!(batch.vertices[0].mask_tex_coords, [0.75, 0.75]);
    }

    #[test]
    fn cooldown_bling_draws_after_the_cooldown_ended() {
        let mut batch = QuadBatch::new();
        let mut cooldown = Frame::new(WidgetType::Cooldown, None, None);
        cooldown.cooldown_bling_end = Some(6.0);
        cooldown.cooldown_draw_bling = true;
        cooldown.cooldown_bling = file_layer("Interface/CooldownBling");

        let registry = WidgetRegistry::default();
        let frame = FrameQuadEmit {
            id: cooldown.id,
            widget: &cooldown,
            bounds: Rectangle::new(Point::new(10.0, 20.0), Size::new(40.0, 40.0)),
            clip_bounds: None,
            hovered_frame: None,
            message_frames: None,
            tooltip_data: None,
            quest_blobs: None,
            unit_pins: None,
            registry: &registry,
            elapsed_secs: 5.0,
            eff_alpha: 1.0,
        };

        emit_cooldown_bling_overlay(&mut batch, &frame);

        assert_eq!(batch.texture_requests[0].path, "Interface/CooldownBling");
    }

    #[test]
    fn cooldown_countdown_remaining_is_divided_by_the_mod_rate() {
        let mut cooldown = Frame::new(WidgetType::Cooldown, None, None);
        // 10 s at rate 2.
        cooldown.cooldown_duration = 5.0;
        cooldown.cooldown_mod_rate = 2.0;

        assert_eq!(cooldown_remaining_seconds(&cooldown, 2.0), Some(4.0));
        assert_eq!(cooldown_remaining_seconds(&cooldown, 10.0), None);
    }

    fn edge_cooldown() -> Frame {
        let mut cooldown = Frame::new(WidgetType::Cooldown, None, None);
        cooldown.cooldown_duration = 10.0;
        cooldown.cooldown_draw_edge = true;
        cooldown.cooldown_edge = file_layer("Interface/CooldownEdge");
        cooldown
    }

    /// The drawn corners of the edge of a square frame of 40 at the origin.
    fn drawn_edge(cooldown: &Frame, elapsed_secs: f64) -> (QuadBatch, Vec<QuadVertex>) {
        let registry = WidgetRegistry::default();
        let mut batch = QuadBatch::new();
        emit_cooldown_edge_overlay(&mut batch, &emit_of(cooldown, &registry, elapsed_secs));
        let drawn = batch.indices.iter();
        let drawn = drawn.map(|&index| batch.vertices[index as usize]).collect();
        (batch, drawn)
    }

    fn emit_of<'a>(
        cooldown: &'a Frame,
        registry: &'a WidgetRegistry,
        elapsed_secs: f64,
    ) -> FrameQuadEmit<'a> {
        FrameQuadEmit {
            id: cooldown.id,
            widget: cooldown,
            bounds: Rectangle::new(Point::ORIGIN, Size::new(40.0, 40.0)),
            clip_bounds: None,
            hovered_frame: None,
            message_frames: None,
            tooltip_data: None,
            quest_blobs: None,
            unit_pins: None,
            registry,
            elapsed_secs,
            eff_alpha: 1.0,
        }
    }

    /// The texture coordinates that the edge shows at a point: from the corner drawn there.
    fn shown_at(drawn: &[QuadVertex], point: [f32; 2]) -> [f32; 2] {
        let near = |a: f32, b: f32| (a - b).abs() < 0.01;
        let corner = drawn
            .iter()
            .find(|v| near(v.position[0], point[0]) && near(v.position[1], point[1]));
        corner.expect("a corner at the point").tex_coords
    }

    #[test]
    fn the_edge_turns_with_the_progress_and_the_rotation() {
        let near = |a: [f32; 2], b: [f32; 2]| (a[0] - b[0]).abs().max((a[1] - b[1]).abs()) < 0.01;
        let mut cooldown = edge_cooldown();
        cooldown.cooldown_edge_scale = 1.0;
        for (reverse, rotation, elapsed, top_left) in [
            (false, 0.0, 0.0, [0.0, 0.0]),
            (false, 0.0, 2.5, [0.0, 1.0]),
            (true, 0.0, 2.5, [0.0, 1.0]),
            (false, std::f32::consts::FRAC_PI_2, 2.5, [1.0, 1.0]),
        ] {
            cooldown.cooldown_reverse = reverse;
            cooldown.rotation = rotation;
            let shown = shown_at(&drawn_edge(&cooldown, elapsed).1, [0.0, 0.0]);
            assert!(
                near(shown, top_left),
                "{reverse} {rotation} {elapsed}: {shown:?}"
            );
        }
        assert!(drawn_edge(&cooldown, 10.0).1.is_empty(), "finished");
    }

    /// The first scale is the one of a plain edge. The edge stays in the frame at each angle.
    #[test]
    fn a_larger_edge_scale_shows_a_smaller_part_of_the_texture() {
        let mut cooldown = edge_cooldown();
        for (scale, first) in [(std::f64::consts::SQRT_2, 0.1464), (1.0, 0.0), (2.0, 0.25)] {
            cooldown.cooldown_edge_scale = scale;
            let shown = shown_at(&drawn_edge(&cooldown, 0.0).1, [0.0, 0.0]);
            assert!((shown[0] - first).abs() < 0.001 && (shown[1] - first).abs() < 0.001);
            let turned = drawn_edge(&cooldown, 1.25).1;
            let mut places = turned.iter().flat_map(|vertex| vertex.position);
            assert!(places.all(|place| (-0.01..=40.01).contains(&place)));
        }
    }

    #[test]
    fn cooldown_edge_and_bling_overlays_emit_textured_quads() {
        let mut cooldown = edge_cooldown();
        cooldown.cooldown_draw_bling = true;
        cooldown.cooldown_bling = file_layer("Interface/CooldownBling");
        cooldown.cooldown_bling_end = Some(11.0);
        let registry = WidgetRegistry::default();
        let (mut batch, _) = drawn_edge(&cooldown, 2.5);
        let edges = batch.texture_requests.len();
        emit_cooldown_bling_overlay(&mut batch, &emit_of(&cooldown, &registry, 10.0));

        let (edge, bling) = batch.texture_requests.split_at(edges);
        assert!(!edge.is_empty());
        assert!(
            edge.iter()
                .all(|request| request.path == "Interface/CooldownEdge")
        );
        assert_eq!(bling[0].path, "Interface/CooldownBling");
    }

    fn drawn_bling(elapsed_secs: f64) -> Vec<QuadVertex> {
        let mut cooldown = Frame::new(WidgetType::Cooldown, None, None);
        cooldown.cooldown_bling = file_layer("Interface/CooldownBling");
        cooldown.cooldown_bling.color = Color::new(0.3, 0.6, 1.0, 0.64);
        // The rate 2 makes a run of 2 s: it starts at 10.
        cooldown.cooldown_mod_rate = 2.0;
        cooldown.cooldown_bling_end = Some(12.0);
        let registry = WidgetRegistry::default();
        let mut batch = QuadBatch::new();
        emit_cooldown_bling_overlay(&mut batch, &emit_of(&cooldown, &registry, elapsed_secs));
        let drawn = batch.indices.iter();
        drawn.map(|&index| batch.vertices[index as usize]).collect()
    }

    /// Clean-room answer 521.
    #[test]
    fn the_bling_changes_its_alpha_crop_and_angle_during_the_run() {
        for (time, expected) in [
            (0.0, [0.0, 1.0, 0.0]),
            (250.0, [0.75, 0.619921, -0.194779]),
            (333.0, [0.999, 0.540859, -0.258923]),
            (1000.0, [0.0, 0.869565, -0.785398]),
        ] {
            let look = bling_look(time);
            for (value, wanted) in look.into_iter().zip(expected) {
                assert!((value - wanted).abs() < 1e-4, "{time}: {look:?}");
            }
        }
        let peak = drawn_bling(10.666)[0];
        assert_eq!(
            peak.color,
            [0.3, 0.6, 1.0, 162.0 / 255.0],
            "163 x 0.999, truncated"
        );
        assert_eq!(peak.flags, BlendMode::Additive as u32);
        assert!(drawn_bling(12.0).is_empty(), "the run ended");
    }

    #[test]
    fn the_bling_turns_its_quad_on_modern_clients_and_its_texture_on_older_ones() {
        let drawn = drawn_bling(11.0);
        if cfg!(modern_retail_api) {
            let [u, v] = shown_at(&drawn, [9.176, -6.131]);
            assert!(
                (u - 0.185535).abs() < 1e-3 && (v - 0.185535).abs() < 1e-3,
                "{u} {v}"
            );
            return;
        }
        let [u, v] = shown_at(&drawn, [0.0, 0.0]);
        assert!(
            (u - 0.089131).abs() < 1e-3 && (v - 0.329812).abs() < 1e-3,
            "{u} {v}"
        );
        let inside = |value: f32| (-0.01..=40.01).contains(&value);
        assert!(
            drawn
                .iter()
                .all(|vertex| vertex.position.into_iter().all(inside))
        );
    }

    #[test]
    fn cooldown_decimal_threshold_changes_rendered_text_at_exact_boundary() {
        let env = wow_ui_sim::lua_api::WowLuaEnv::new().expect("Lua environment");
        env.exec(
            r#"
                local cooldown = CreateFrame("Cooldown", "DecimalThresholdCooldown")
                cooldown:SetCountdownMillisecondsThreshold(20)
            "#,
        )
        .expect("configure threshold through Lua API");
        let sim = env.state().borrow();
        let id = sim
            .widgets
            .get_id_by_name("DecimalThresholdCooldown")
            .unwrap();
        let cooldown = sim.widgets.get(id).unwrap();
        for (remaining, expected) in [(19.9, "19.9"), (20.0, "20"), (20.1, "21")] {
            assert_eq!(
                cooldown_countdown_text(cooldown, remaining).as_deref(),
                Some(expected),
                "remaining={remaining}"
            );
        }
    }

    #[test]
    fn cooldown_decimal_threshold_zero_and_updates_control_fractional_text() {
        let env = wow_ui_sim::lua_api::WowLuaEnv::new().expect("Lua environment");
        env.exec("decimalCooldown = CreateFrame('Cooldown', 'UpdatedDecimalCooldown')")
            .expect("create cooldown");
        for (threshold, expected) in [(0.0, "3"), (5.0, "2.4"), (2.0, "3"), (0.0, "3")] {
            env.exec(&format!(
                "decimalCooldown:SetCountdownMillisecondsThreshold({threshold})"
            ))
            .expect("update threshold through Lua API");
            let sim = env.state().borrow();
            let id = sim
                .widgets
                .get_id_by_name("UpdatedDecimalCooldown")
                .unwrap();
            let cooldown = sim.widgets.get(id).unwrap();
            assert_eq!(
                cooldown_countdown_text(cooldown, 2.4).as_deref(),
                Some(expected),
                "threshold={threshold}"
            );
        }
    }

    #[test]
    fn cooldown_countdown_text_uses_aura_and_abbrev_modes() {
        let mut cooldown = Frame::new(WidgetType::Cooldown, None, None);
        cooldown.cooldown_countdown_abbrev_threshold_seconds = 5.0;
        cooldown.cooldown_countdown_milliseconds_threshold_seconds = 10.0;

        assert_eq!(
            cooldown_countdown_text(&cooldown, 8.2).as_deref(),
            Some("8.2")
        );
        assert_eq!(
            cooldown_countdown_text(&cooldown, 2.4).as_deref(),
            Some("2.4")
        );

        cooldown.cooldown_use_aura_display_time = true;
        cooldown.cooldown_countdown_milliseconds_threshold_seconds = 0.0;
        assert_eq!(
            cooldown_countdown_text(&cooldown, 8.2).as_deref(),
            Some("8")
        );

        cooldown.cooldown_has_countdown_formatter = true;
        cooldown.cooldown_formatted_countdown_text = Some("custom".to_string());
        assert_eq!(
            cooldown_countdown_text(&cooldown, 8.2).as_deref(),
            Some("custom")
        );
    }

    /// The table of clean-room answer 650 with the default thresholds.
    #[test]
    fn countdown_text_changes_its_unit_and_its_rounding_with_the_time() {
        let mut cooldown = Frame::new(WidgetType::Cooldown, None, None);
        for (exact, remaining, expected) in [
            (false, 45.0, "45"),
            (false, 59.5, "1:00"),
            (false, 90.0, "1:30"),
            (false, 119.0, "1:59"),
            (false, 119.5, "2m"),
            (false, 121.0, "3m"),
            (false, 3541.0, "1h"),
            (false, 90000.0, "2d"),
            (true, 0.9, "0"),
            (true, 90.5, "1:30"),
            (true, 119.9, "1:59"),
            (true, 150.0, "2m"),
            (true, 90000.0, "1d"),
        ] {
            cooldown.cooldown_use_aura_display_time = exact;
            assert_eq!(
                cooldown_countdown_text(&cooldown, remaining).as_deref(),
                Some(expected),
                "aura mode {exact}, {remaining} s"
            );
        }
    }
}
