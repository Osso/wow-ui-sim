use super::{HeadlessRenderContext, render_to_image};
use crate::render::QuadBatch;
use crate::render::shader::{FLAG_BORDER_SHIFT, FLAG_NEAREST, GpuTextureData, WowUiPrimitive};
use iced::{Point, Rectangle, Size};
use std::sync::Arc;

#[test]
fn modulate_and_disable_render_distinct_pixels_in_draw_order() {
    let mut batch = QuadBatch::new();
    let bounds = |x, width| Rectangle::new(Point::new(x, 0.), Size::new(width, 16.));
    batch.push_solid(bounds(0., 32.), [1., 0., 1., 1.]);
    for (x, mode) in [(0., "MOD"), (16., "DISABLE")] {
        batch.push_quad(
            bounds(x, 16.),
            bounds(0., 1.),
            [0., 1., 1., 0.25],
            -1,
            blend_from_lua(mode),
        );
    }
    batch.push_solid(bounds(12., 8.), [1., 0., 0., 1.]);
    let mut primitive =
        WowUiPrimitive::new_merged_with_textures(Arc::new(batch), Vec::new(), Vec::new());
    let image = HeadlessRenderContext::new(32, 16)
        .expect("headless GPU")
        .render(&mut primitive)
        .expect("read back");
    assert_eq!(image.get_pixel(5, 8).0, [0, 0, 255, 255]);
    assert_eq!(image.get_pixel(25, 8).0, [0, 255, 255, 255]);
    assert_eq!(image.get_pixel(14, 8).0, [255, 0, 0, 255]);
}

#[test]
fn missing_texture_stays_invisible_in_alpha_independent_modes() {
    let mut batch = QuadBatch::new();
    let bounds = |x, width| Rectangle::new(Point::new(x, 0.), Size::new(width, 16.));
    batch.push_solid(bounds(0., 32.), [1., 0., 1., 1.]);
    for (x, mode) in [(0., "MOD"), (16., "DISABLE")] {
        batch.push_textured_path(
            bounds(x, 16.),
            "missing-blend-texture",
            [0., 1., 1., 1.],
            blend_from_lua(mode),
        );
    }
    let mut primitive =
        WowUiPrimitive::new_merged_with_textures(Arc::new(batch), Vec::new(), Vec::new());
    let image = HeadlessRenderContext::new(32, 16)
        .expect("headless GPU")
        .render(&mut primitive)
        .expect("read back");
    for x in [5, 25] {
        assert_eq!(image.get_pixel(x, 8).0, [255, 0, 255, 255]);
    }
}

fn blend_from_lua(mode: &str) -> crate::BlendMode {
    let env = crate::lua_api::WowLuaEnv::new().unwrap();
    env.exec(&format!(
        "local t = UIParent:CreateTexture('BlendProbe'); t:SetBlendMode('{mode}')"
    ))
    .unwrap();
    let handle = env.state();
    let state = handle.borrow();
    state
        .widgets
        .get(state.widgets.get_id_by_name("BlendProbe").unwrap())
        .unwrap()
        .blend_mode
}

#[test]
fn magnified_texture_interpolates_both_colour_transitions() {
    let image = render_checker();
    for y in [3, 12] {
        assert_checker_row(&image, y);
    }
}

fn render_checker() -> image::RgbaImage {
    let path = "sampler-checker";
    let mut batch = QuadBatch::default();
    batch.push_textured_path(
        Rectangle::new(Point::ORIGIN, Size::new(32.0, 16.0)),
        path,
        [1.0; 4],
        crate::BlendMode::Alpha,
    );
    let pixels = [
        [0u8, 0, 0, 255],
        [255, 255, 255, 255],
        [255, 255, 255, 255],
        [0, 0, 0, 255],
    ]
    .concat();
    let texture = GpuTextureData {
        path: path.into(),
        width: 2,
        height: 2,
        rgba: pixels.into(),
    };
    let mut primitive =
        WowUiPrimitive::new_merged_with_textures(Arc::new(batch), vec![texture], Vec::new());
    HeadlessRenderContext::new(32, 16)
        .expect("headless GPU")
        .render(&mut primitive)
        .expect("read back")
}

fn assert_checker_row(image: &image::RgbaImage, y: u32) {
    let expected = |x: u32| {
        let u = (x as f32 + 0.5) / 32.0;
        let v = (y as f32 + 0.5) / 16.0;
        let linear = u * (1.0 - v) + (1.0 - u) * v;
        ((1.055 * linear.powf(1.0 / 2.4) - 0.055) * 255.0).round() as u8
    };
    let endpoints = [expected(7), expected(24)];
    let row: Vec<u8> = (7..=24).map(|x| image.get_pixel(x, y).0[0]).collect();
    assert!(row[0].abs_diff(endpoints[0]) <= 2, "row {y}: {row:?}");
    assert!(row[17].abs_diff(endpoints[1]) <= 2, "row {y}: {row:?}");
    assert!(
        row.iter().filter(|&&v| v > 24 && v < 231).count() >= 3,
        "row {y}: {row:?}"
    );
    assert!(
        row.windows(2).all(|pair| {
            if endpoints[0] < endpoints[1] {
                pair[0] <= pair[1]
            } else {
                pair[0] >= pair[1]
            }
        }),
        "row {y}: {row:?}"
    );
}

#[test]
fn minified_thin_lines_stay_continuous_with_mipmaps() {
    let image = render_minified_cross();
    let background = image.get_pixel(16, 16);
    assert_eq!(image.get_pixel(0, 0), background, "transparent corner");
    assert_cross_row_is_visible(&image, background.0[0]);
}

fn render_minified_cross() -> image::RgbaImage {
    let path = "minified-cross-128";
    let mut batch = QuadBatch::default();
    batch.push_textured_path(
        Rectangle::new(Point::ORIGIN, Size::new(16.0, 16.0)),
        path,
        [1.0; 4],
        crate::BlendMode::Alpha,
    );
    let texture = GpuTextureData {
        path: path.into(),
        width: 128,
        height: 128,
        rgba: minified_cross_pixels().into(),
    };
    let mut primitive =
        WowUiPrimitive::new_merged_with_textures(Arc::new(batch), vec![texture], Vec::new());
    HeadlessRenderContext::new(17, 17)
        .expect("headless GPU")
        .render(&mut primitive)
        .expect("read back")
}

fn minified_cross_pixels() -> Vec<u8> {
    let mut pixels = vec![0u8; 128 * 128 * 4];
    for i in 16..112 {
        for band in [63, 64] {
            for offset in [(band * 128 + i) * 4, (i * 128 + band) * 4] {
                pixels[offset..offset + 4].copy_from_slice(&[255, 255, 255, 255]);
            }
        }
    }
    pixels
}

fn assert_cross_row_is_visible(image: &image::RgbaImage, background: u8) {
    for x in 3..13 {
        let peak = image.get_pixel(x, 7).0[0].max(image.get_pixel(x, 8).0[0]);
        assert!(
            peak.saturating_sub(background) >= 20,
            "minified 2px line at x={x}: peak red={peak}, background red={background}"
        );
    }
}

#[test]
fn downscaled_white_stroke_does_not_darken_white_background() {
    let path = "white-stroke-on-transparent";
    let mut batch = QuadBatch::default();
    for (x, background) in [(0.0, 1.0), (24.0, 0.0)] {
        let bounds = Rectangle::new(Point::new(x, 0.0), Size::new(24.0, 8.0));
        batch.push_solid(bounds, [background, background, background, 1.0]);
        batch.push_textured_path(bounds, path, [1.0; 4], crate::BlendMode::Alpha);
    }
    let row = [[0u8; 4]; 24]
        .into_iter()
        .chain([[255; 4]; 4])
        .chain([[0; 4]; 36])
        .flatten()
        .collect::<Vec<_>>();
    let texture = GpuTextureData {
        path: path.into(),
        width: 64,
        height: 64,
        rgba: row.repeat(64).into(),
    };
    let mut primitive =
        WowUiPrimitive::new_merged_with_textures(Arc::new(batch), vec![texture], Vec::new());
    let image = HeadlessRenderContext::new(48, 8)
        .expect("headless GPU")
        .render(&mut primitive)
        .expect("read back");

    // Confirm a partially covered stroke over black, not just a white background.
    let stroke = image.get_pixel(34, 4).0[0];
    assert!((80..200).contains(&stroke), "stroke on black: {stroke}");
    for x in 0..24 {
        let pixel = image.get_pixel(x, 4).0;
        assert!(pixel[0] >= 252, "white on white at x={x}: {pixel:?}");
    }
}

#[test]
fn minified_adjacent_atlas_slots_never_bleed_across_cell_edges() {
    let image = render_adjacent_slots();
    assert_green_slot_without_bleed(&image);
}

fn render_adjacent_slots() -> image::RgbaImage {
    let target_path = "minified-slot-green";
    let mut batch = QuadBatch::default();
    batch.push_textured_path(
        Rectangle::new(Point::ORIGIN, Size::new(7.0, 7.0)),
        target_path,
        [1.0; 4],
        crate::BlendMode::Alpha,
    );
    let textures = vec![
        solid_texture("minified-slot-red", [255, 0, 0, 255]),
        solid_texture(target_path, [0, 255, 0, 255]),
    ];
    let mut primitive =
        WowUiPrimitive::new_merged_with_textures(Arc::new(batch), textures, Vec::new());
    HeadlessRenderContext::new(7, 7)
        .expect("headless GPU")
        .render(&mut primitive)
        .expect("read back")
}

fn solid_texture(path: &str, rgba: [u8; 4]) -> GpuTextureData {
    GpuTextureData {
        path: path.into(),
        width: 64,
        height: 64,
        rgba: rgba.repeat(64 * 64).into(),
    }
}

fn assert_green_slot_without_bleed(image: &image::RgbaImage) {
    for y in 0..7 {
        for x in 0..7 {
            let px = image.get_pixel(x, y).0;
            assert!(
                px[0] <= 2 && px[2] <= 2 && px[1] >= 253,
                "minified green slot at ({x}, {y}) bled from red neighbor: {px:?}"
            );
        }
    }
}

#[test]
fn nearest_magnification_draws_only_texel_colours() {
    let path = "sampler-nearest-checker";
    let mut batch = QuadBatch::new();
    batch.push_textured_path(
        Rectangle::new(Point::ORIGIN, Size::new(32.0, 16.0)),
        path,
        [1.0; 4],
        crate::BlendMode::Alpha,
    );
    batch.set_extra_flags(4, FLAG_NEAREST);
    let black = [0u8, 0, 0, 255];
    let white = [255u8, 255, 255, 255];
    let texture = GpuTextureData {
        path: path.into(),
        width: 2,
        height: 2,
        rgba: [black, white, white, black].concat().into(),
    };

    let image = render_with(batch, texture);

    assert!(image.pixels().all(|px| px.0[0] == 0 || px.0[0] == 255));
    assert_eq!(image.get_pixel(15, 3).0, black);
    assert_eq!(image.get_pixel(16, 3).0, white);
    assert_eq!(image.get_pixel(15, 12).0, white);
    assert_eq!(image.get_pixel(16, 12).0, black);
}

/// A red texture whose left half lies one file width outside the file.
fn render_half_outside(border: u32) -> image::RgbaImage {
    let path = "sampler-border-red";
    let mut batch = QuadBatch::new();
    batch.push_textured_path(
        Rectangle::new(Point::ORIGIN, Size::new(32.0, 4.0)),
        path,
        [1.0; 4],
        crate::BlendMode::Alpha,
    );
    batch.set_extra_flags(4, border << FLAG_BORDER_SHIFT);
    for vertex in &mut batch.vertices {
        let right = vertex.position[0] > 0.0;
        vertex.local_uv = [if right { 0.5 } else { -0.5 }, 1.0e6];
    }
    render_with(batch, solid_texture(path, [255, 0, 0, 255]))
}

#[test]
fn border_wrap_modes_draw_their_colour_outside_the_file() {
    for (border, colour) in [(1, [0, 0, 0, 255]), (3, [255, 255, 255, 255])] {
        let image = render_half_outside(border);

        assert_eq!(image.get_pixel(14, 2).0, colour, "border {border}");
        assert_eq!(
            image.get_pixel(17, 2).0,
            [255, 0, 0, 255],
            "border {border}"
        );
    }
}

fn render_with(batch: QuadBatch, texture: GpuTextureData) -> image::RgbaImage {
    let (width, height) = batch.vertices.iter().fold((0.0f32, 0.0f32), |(w, h), v| {
        (w.max(v.position[0]), h.max(v.position[1]))
    });
    let mut primitive =
        WowUiPrimitive::new_merged_with_textures(Arc::new(batch), vec![texture], Vec::new());
    HeadlessRenderContext::new(width as u32, height as u32)
        .expect("headless GPU")
        .render(&mut primitive)
        .expect("read back")
}

/// A 64x64 DXT1 file: of each four block columns one is white, the others are black.
fn write_dxt1_columns(path: &std::path::Path) {
    const DATA_START: usize = 1172;
    const DATA_SIZE: usize = 16 * 16 * 8;
    let mut bytes = vec![0u8; DATA_START];
    bytes[..12].copy_from_slice(b"BLP2\x01\0\0\0\x02\0\0\x01");
    for (offset, value) in [(12, 64), (16, 64), (20, DATA_START), (84, DATA_SIZE)] {
        bytes[offset..offset + 4].copy_from_slice(&(value as u32).to_le_bytes());
    }
    for block in 0..16 * 16 {
        let colour = if block % 4 == 3 { 0xff } else { 0 };
        bytes.extend([colour, colour, 0, 0, 0, 0, 0, 0]);
    }
    std::fs::write(path, bytes).unwrap();
}

/// Minified, a BC upload samples level 0 and an RGBA upload its mip levels, so
/// the two formats give other pixels.
fn assert_first_picture_equals_the_next() {
    let directory = tempfile::tempdir().unwrap();
    let addon = directory.path().join("FirstPicture");
    std::fs::create_dir(&addon).unwrap();
    write_dxt1_columns(&addon.join("columns.blp"));
    let mut batch = QuadBatch::new();
    batch.push_textured_path(
        Rectangle::new(Point::ORIGIN, Size::new(4.0, 4.0)),
        "Interface/AddOns/FirstPicture/columns.blp",
        [1.0; 4],
        crate::BlendMode::Alpha,
    );
    let picture = || {
        let mut textures = crate::texture::TextureManager::new().with_addons_path(directory.path());
        render_to_image(&batch, &mut textures, 4, 4, None).expect("headless render")
    };

    let first = picture();

    assert_eq!(first.get_pixel(1, 1).0[3], 255, "the file is drawn");
    assert_eq!(first, picture());
}

/// Runs in a new process, where no device exists yet.
#[test]
fn the_first_picture_of_a_process_has_the_texture_format_of_the_next() {
    const CHILD: &str = "WOW_SIM_FIRST_PICTURE_TEST_CHILD";
    if std::env::var_os(CHILD).is_some() {
        assert_first_picture_equals_the_next();
        return;
    }
    let (_, module) = module_path!().split_once("::").unwrap();
    let test = "the_first_picture_of_a_process_has_the_texture_format_of_the_next";
    let output = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", &format!("{module}::{test}"), "--nocapture"])
        .env(CHILD, "1")
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        output.status.success() && stdout.contains("1 passed"),
        "{stdout}{}",
        String::from_utf8_lossy(&output.stderr)
    );
}
