//! Pixel tests for the texture and text claims of issue #89.
#![cfg(feature = "gui")]

use super::quad_builders::build_texture_quads;
use super::{RegistryQuadBatchParams, build_quad_batch_for_registry};
use iced::{Point, Rectangle, Size};
use image::{Rgba, RgbaImage};
use std::cell::RefCell;
use std::rc::Rc;
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::render::{GlyphAtlas, QuadBatch, WowFontSystem, headless::render_to_image};
use wow_ui_sim::texture::TextureManager;

struct Fixture {
    env: WowLuaEnv,
    textures: TextureManager,
    _directory: tempfile::TempDir,
}

impl Fixture {
    fn new() -> Self {
        let directory = tempfile::tempdir().unwrap();
        let addon = directory.path().join("Issue89");
        std::fs::create_dir(&addon).unwrap();

        let mut sliced = RgbaImage::from_pixel(12, 12, Rgba([0, 255, 0, 255]));
        for y in 0..3 {
            for x in 0..2 {
                sliced.put_pixel(x, y, Rgba([255, 0, 0, 255]));
            }
        }
        sliced.save(addon.join("sliced.png")).unwrap();

        let env = WowLuaEnv::new().unwrap();
        env.state().borrow_mut().addon_base_paths = vec![directory.path().to_path_buf()];
        Self {
            env,
            textures: TextureManager::new().with_addons_path(directory.path()),
            _directory: directory,
        }
    }

    fn append(&self, batch: &mut QuadBatch, script: &str, bounds: Rectangle) {
        self.env
            .exec("Issue89Texture = UIParent:CreateTexture('Issue89Texture')")
            .unwrap();
        self.env.exec(script).unwrap();
        let state = self.env.state().borrow();
        let id = state.widgets.get_id_by_name("Issue89Texture").unwrap();
        let frame = state.widgets.get(id).unwrap();
        build_texture_quads(batch, bounds, &frame, None, 1.0);
    }

    fn image(&mut self, batch: &QuadBatch, width: u32, height: u32) -> RgbaImage {
        let image = render_to_image(batch, &mut self.textures, width, height, None);
        let path = self._directory.path().join("screenshot.png");
        image.save(&path).unwrap();
        image::open(path).unwrap().into_rgba8()
    }
}

fn bounds(x: f32, y: f32, width: f32, height: f32) -> Rectangle {
    Rectangle::new(Point::new(x, y), Size::new(width, height))
}

fn assert_pixel(image: &RgbaImage, x: u32, y: u32, expected: [u8; 4], tolerance: u8) {
    let actual = image.get_pixel(x, y).0;
    assert!(
        actual
            .iter()
            .zip(expected)
            .all(|(a, e)| a.abs_diff(e) <= tolerance),
        "pixel ({x},{y}): actual={actual:?}, expected={expected:?} +/- {tolerance}"
    );
}

fn differs_from(image: &RgbaImage, x: u32, y: u32, background: [u8; 4]) -> bool {
    let actual = image.get_pixel(x, y).0;
    actual
        .iter()
        .zip(background)
        .any(|(a, b)| a.abs_diff(b) > 12)
}

const SLICED: &str = "Issue89Texture:SetTexture('Interface/AddOns/Issue89/sliced.png')";
const MARGINS: &str = "Issue89Texture:SetTextureSliceMargins(2,3,4,1)";
const RED: [u8; 4] = [255, 0, 0, 255];
const GREEN: [u8; 4] = [0, 255, 0, 255];

fn sliced_image(steps: &[&str]) -> RgbaImage {
    let mut fixture = Fixture::new();
    let mut batch = QuadBatch::new();
    let script = steps.join(";");
    fixture.append(&mut batch, &script, bounds(0.0, 0.0, 48.0, 48.0));
    fixture.image(&batch, 48, 48)
}

/// VERIFIED native state: SetTexCoord keeps margins and mode, in both call orders.
#[test]
fn issue89_full_range_tex_coord_keeps_slice_corners() {
    for coords in [
        "Issue89Texture:SetTexCoord(0,1,0,1)",
        "Issue89Texture:SetTexCoord(0,0,0,1,1,0,1,1)",
    ] {
        for steps in [[SLICED, coords, MARGINS], [SLICED, MARGINS, coords]] {
            for mode in [0, 1] {
                let mode = format!("Issue89Texture:SetTextureSliceMode({mode})");
                let image = sliced_image(&[steps[0], steps[1], steps[2], &mode]);
                assert_pixel(&image, 0, 0, RED, 0);
                assert_pixel(&image, 1, 2, RED, 0);
                assert_pixel(&image, 2, 0, GREEN, 0);
                assert_pixel(&image, 0, 3, GREEN, 0);
            }
        }
    }
}

/// INFERRED: a mirrored range maps the slice grid through the UV quad, so the
/// 4 px right margin samples the four left source columns.
#[test]
fn issue89_mirrored_tex_coord_maps_the_slice_grid() {
    for mode in [0, 1] {
        let mode = format!("Issue89Texture:SetTextureSliceMode({mode})");
        let coords = "Issue89Texture:SetTexCoord(1,0,0,1)";
        let image = sliced_image(&[SLICED, MARGINS, &mode, coords]);
        assert_pixel(&image, 47, 0, RED, 0);
        assert_pixel(&image, 45, 0, GREEN, 0);
        assert_pixel(&image, 47, 3, GREEN, 0);
        assert_pixel(&image, 0, 0, GREEN, 0);
    }
}

/// INFERRED: a partial range keeps the on-screen margins and crops the source.
#[test]
fn issue89_partial_tex_coord_crops_inside_the_slice_grid() {
    let image = sliced_image(&[SLICED, MARGINS, "Issue89Texture:SetTexCoord(0.5,1,0,1)"]);
    assert_pixel(&image, 0, 0, GREEN, 0);
    // The left 2 px margin holds one source column: red, then the stretched centre.
    let image = sliced_image(&[SLICED, MARGINS, "Issue89Texture:SetTexCoord(0,0.5,0,1)"]);
    assert_pixel(&image, 0, 0, RED, 0);
    assert_pixel(&image, 12, 0, GREEN, 0);
    assert_pixel(&image, 0, 3, GREEN, 0);
}

/// VERIFIED: explicit FontString justification survives SetFontObject.
#[test]
fn issue89_set_font_object_preserves_explicit_justify_h() {
    let env = WowLuaEnv::new().unwrap();
    let fonts = Rc::new(RefCell::new(WowFontSystem::new_without_casc()));
    env.set_font_system(Rc::clone(&fonts));
    let width = 320;
    let height = 180;
    env.set_screen_size(width as f32, height as f32);
    env.exec(
        r#"
        local root = CreateFrame("Frame", "Issue89Root", UIParent)
        root:SetAllPoints(UIParent)
        root:SetFrameStrata("MEDIUM")
        root:SetFrameLevel(100)
        local background = root:CreateTexture(nil, "BACKGROUND")
        background:SetAllPoints()
        background:SetColorTexture(0.05, 0.05, 0.05, 1)
        Issue89Text = root:CreateFontString("Issue89Text", "OVERLAY")
        Issue89Text:SetSize(200, 40)
        Issue89Text:SetPoint("TOPLEFT", root, "TOPLEFT", 10, -10)
        Issue89Text:SetFont("Fonts\\FRIZQT__.TTF", 24, "")
        Issue89Text:SetJustifyH("RIGHT")
        local font = CreateFont("Issue89Font")
        font:SetFont("Fonts\\FRIZQT__.TTF", 24, "")
        Issue89Text:SetFontObject(font)
        Issue89Text:SetText("RIGHT")
        Issue89Text:SetTextColor(1, 1, 1, 1)
        "#,
    )
    .unwrap();
    let rendered = render_registry(&env, &fonts, "Issue89Root", width, height);
    let background = rendered.get_pixel(4, 4).0;
    let mut min_x = width;
    let mut max_x = 0;
    for y in 10..50 {
        for x in 0..width {
            if differs_from(&rendered, x, y, background) {
                min_x = min_x.min(x);
                max_x = max_x.max(x);
            }
        }
    }
    assert!(max_x > min_x, "text must render");
    assert!(
        min_x >= 150,
        "SetJustifyH('RIGHT') must remain right-aligned after SetFontObject (ink x={min_x}..{max_x})"
    );
    let justify: String = env.eval("return Issue89Text:GetJustifyH()").unwrap();
    assert_eq!(justify, "RIGHT");
}

fn render_registry(
    env: &WowLuaEnv,
    fonts: &Rc<RefCell<WowFontSystem>>,
    root_name: &str,
    width: u32,
    height: u32,
) -> RgbaImage {
    let mut glyphs = GlyphAtlas::new();
    let buckets = {
        let mut state = env.state().borrow_mut();
        state.ensure_layout_rects();
        let _ = state.get_strata_buckets();
        state.strata_buckets.as_ref().unwrap().clone()
    };
    let batch = {
        let state = env.state().borrow();
        let mut fonts = fonts.borrow_mut();
        build_quad_batch_for_registry(
            RegistryQuadBatchParams::new(&state.widgets, (width as f32, height as f32), &buckets)
                .root_name(Some(root_name))
                .text_ctx(Some((&mut fonts, &mut glyphs))),
        )
    };
    let (pixels, size, _) = glyphs.texture_data();
    render_to_image(
        &batch,
        &mut TextureManager::new(),
        width,
        height,
        Some((pixels, size)),
    )
}
