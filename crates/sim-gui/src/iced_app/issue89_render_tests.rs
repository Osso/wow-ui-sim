//! Pixel tests for the texture and text claims of issue #89.
#![cfg(feature = "gui")]

use super::quad_builders::build_texture_quads;
use super::tooltip::{collect_tooltip_data, prepare_tooltip_layout};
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

        // Left half red, right half blue.
        let strip = RgbaImage::from_fn(64, 16, |x, _| Rgba(if x < 32 { RED } else { BLUE }));
        strip.save(addon.join("strip.png")).unwrap();

        // 64x64 images fill their atlas cell, so a UV outside 0..1 meets a neighbour.
        let quadrants = RgbaImage::from_fn(64, 64, |x, y| {
            Rgba(match (x < 32, y < 32) {
                (true, true) => RED,
                (false, true) => BLUE,
                (true, false) => YELLOW,
                (false, false) => CYAN,
            })
        });
        quadrants.save(addon.join("quadrants.png")).unwrap();
        let neighbour = RgbaImage::from_pixel(64, 64, Rgba([255, 0, 255, 255]));
        for index in 0..4 {
            neighbour
                .save(addon.join(format!("neighbour{index}.png")))
                .unwrap();
        }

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
            .exec("Issue89Texture = nil; Issue89Texture = UIParent:CreateTexture('Issue89Texture')")
            .unwrap();
        self.env.exec(script).unwrap();
        let state = self.env.state().borrow();
        let id = state.widgets.get_id_by_name("Issue89Texture").unwrap();
        let frame = state.widgets.get(id).unwrap();
        build_texture_quads(batch, bounds, &frame, 1.0);
    }

    fn image(&mut self, batch: &QuadBatch, width: u32, height: u32) -> RgbaImage {
        let image = render_to_image(batch, &mut self.textures, width, height, None)
            .expect("headless render");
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
const BLUE: [u8; 4] = [0, 0, 255, 255];
const YELLOW: [u8; 4] = [255, 255, 0, 255];
const CYAN: [u8; 4] = [0, 255, 255, 255];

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
                assert_pixel(&image, 3, 0, GREEN, 0);
                assert_pixel(&image, 0, 6, GREEN, 0);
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
        assert_pixel(&image, 47, 6, GREEN, 0);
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
    assert_pixel(&image, 24, 0, GREEN, 0);
    assert_pixel(&image, 0, 6, GREEN, 0);
}

fn rotated_strip(rotation: &str) -> RgbaImage {
    let mut fixture = Fixture::new();
    let mut batch = QuadBatch::new();
    let script =
        format!("Issue89Texture:SetTexture('Interface/AddOns/Issue89/strip.png') {rotation}");
    fixture.append(&mut batch, &script, bounds(32.0, 56.0, 64.0, 16.0));
    fixture.image(&batch, 128, 128)
}

/// VERIFIED native formula: the vertices turn counter-clockwise about the centre.
#[test]
fn issue89_rotation_turns_the_drawn_box() {
    let image = rotated_strip("Issue89Texture:SetRotation(math.rad(90))");
    let background = image.get_pixel(4, 4).0;
    assert_pixel(&image, 64, 90, RED, 0);
    assert_pixel(&image, 64, 38, BLUE, 0);
    assert_pixel(&image, 40, 64, background, 0);

    let image = rotated_strip("Issue89Texture:SetRotation(math.rad(35))");
    assert_pixel(&image, 41, 80, RED, 0);
    assert_pixel(&image, 87, 48, BLUE, 0);
    assert_pixel(&image, 36, 60, background, 0);
    assert_pixel(&image, 87, 80, background, 0);
}

/// VERIFIED native formula: the pivot is normalized, with y up from the bottom edge.
#[test]
fn issue89_rotation_uses_the_normalized_pivot() {
    let image = rotated_strip("Issue89Texture:SetRotation(math.rad(90), { x = 0, y = 0 })");
    let background = image.get_pixel(4, 4).0;
    assert_pixel(&image, 24, 60, RED, 0);
    assert_pixel(&image, 24, 20, BLUE, 0);
    assert_pixel(&image, 64, 64, background, 0);
}

/// VERIFIED: rotation and texture coordinates do not cancel each other.
#[test]
fn issue89_rotation_and_tex_coord_are_independent() {
    for script in [
        "Issue89Texture:SetTexCoord(1,0,0,1) Issue89Texture:SetRotation(math.rad(90))",
        "Issue89Texture:SetRotation(math.rad(90)) Issue89Texture:SetTexCoord(1,0,0,1)",
    ] {
        let image = rotated_strip(script);
        assert_pixel(&image, 64, 90, BLUE, 0);
        assert_pixel(&image, 64, 38, RED, 0);
    }
}

/// A quarter-turned strip whose upper half stays visible through `limit`.
fn limited_rotated_strip(limit: &str) -> RgbaImage {
    let mut fixture = Fixture::new();
    fixture.env.set_screen_size(128.0, 128.0);
    let script = format!(
        r#"
        local root = CreateFrame("Frame", "Issue89Root", UIParent)
        root:SetSize(128, 64)
        root:SetPoint("TOPLEFT", UIParent, "TOPLEFT")
        local strip = root:CreateTexture()
        strip:SetTexture("Interface/AddOns/Issue89/strip.png")
        strip:SetSize(64, 16)
        strip:SetPoint("CENTER", root, "TOPLEFT", 64, -64)
        strip:SetRotation(math.rad(90))
        {limit}
        "#
    );
    fixture.env.exec(&script).unwrap();
    let fonts = Rc::new(RefCell::new(WowFontSystem::new_without_casc()));
    let (env, textures) = (&fixture.env, &mut fixture.textures);
    render_registry(env, &fonts, "Issue89Root", 128, 128, textures)
}

/// INFERRED: masks and clipping parents cut the rotated shape, not the unrotated rect.
#[test]
fn issue89_rotated_texture_is_cut_by_mask_and_clipping_parent() {
    // The window background can be a marble texture, so compare each point with itself.
    let without_strip = limited_rotated_strip("strip:Hide()");
    for limit in [
        "root:SetClipsChildren(true)",
        r#"local mask = root:CreateMaskTexture()
        mask:SetTexture("Interface/AddOns/Issue89/strip.png")
        mask:SetAllPoints(root)
        strip:AddMaskTexture(mask)"#,
    ] {
        let image = limited_rotated_strip(limit);
        assert_pixel(&image, 64, 38, BLUE, 0);
        for (x, y) in [(64, 90), (40, 60)] {
            assert_pixel(&image, x, y, without_strip.get_pixel(x, y).0, 0);
        }
    }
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
    let rendered = render_registry(
        &env,
        &fonts,
        "Issue89Root",
        width,
        height,
        &mut TextureManager::new(),
    );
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
        (200..=211).contains(&max_x),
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
    textures: &mut TextureManager,
) -> RgbaImage {
    let mut glyphs = GlyphAtlas::new();
    let buckets = {
        let mut state = env.state().borrow_mut();
        prepare_tooltip_layout(&mut state, &mut fonts.borrow_mut());
        let _ = state.get_strata_buckets();
        state.strata_buckets.as_ref().unwrap().clone()
    };
    let batch = {
        let state = env.state().borrow();
        let tooltips = collect_tooltip_data(&state);
        let mut fonts = fonts.borrow_mut();
        build_quad_batch_for_registry(
            RegistryQuadBatchParams::new(&state.widgets, (width as f32, height as f32), &buckets)
                .root_name(Some(root_name))
                .tooltip_data(Some(&tooltips))
                .text_ctx(Some((&mut fonts, &mut glyphs))),
        )
    };
    let (pixels, size, _) = glyphs.texture_data();
    render_to_image(&batch, textures, width, height, Some((pixels, size))).expect("headless render")
}

/// VERIFIED: the last glyph's overhang widens the FontString, so its ink stays visible.
#[test]
fn issue89_last_glyph_overhang_stays_visible() {
    let env = WowLuaEnv::new().unwrap();
    env.set_screen_size(100.0, 60.0);
    let mut fonts = WowFontSystem::new_without_casc();
    let font = include_bytes!("../../../../tests/fixtures/overhang_font/overhang.ttf");
    assert!(fonts.register_font("Fonts\\Overhang.ttf", font.to_vec()));
    let fonts = Rc::new(RefCell::new(fonts));
    env.set_font_system(Rc::clone(&fonts));
    for (index, justify) in ["LEFT", "CENTER", "RIGHT"].iter().enumerate() {
        env.exec(&format!(
            r#"
            local root = CreateFrame("Frame", "Issue89Root{index}", UIParent)
            root:SetAllPoints(UIParent)
            local text = root:CreateFontString()
            text:SetFont("Fonts\\Overhang.ttf", 20, "")
            text:SetJustifyH("{justify}")
            text:SetPoint("TOPLEFT", root, "TOPLEFT", 20, -20)
            text:SetText("f")
            "#
        ))
        .unwrap();
        let root = format!("Issue89Root{index}");
        let image = render_registry(&env, &fonts, &root, 100, 60, &mut TextureManager::new());
        let background = image.get_pixel(4, 4).0;
        let ink: Vec<u32> = (0..100)
            .filter(|&x| (0..60).any(|y| differs_from(&image, x, y, background)))
            .collect();
        // Box ink of `f` at 20 px: 2..18 from the origin at x = 20.
        assert_eq!((ink[0], ink[ink.len() - 1]), (22, 37), "{justify}");
    }
}

/// The quadrant image with `wrap` arguments and `coords`, at 40 px per repeat.
fn wrapped_quadrants(wrap: &str, coords: &str) -> RgbaImage {
    let mut fixture = Fixture::new();
    let mut batch = QuadBatch::new();
    let neighbours = |batch: &mut QuadBatch, range: std::ops::Range<u32>| {
        for index in range {
            batch.push_textured_path(
                bounds(125.0 + 8.0 * index as f32, 0.0, 6.0, 6.0),
                &format!("Interface/AddOns/Issue89/neighbour{index}.png"),
                [1.0; 4],
                wow_ui_sim::BlendMode::Alpha,
            );
        }
    };
    neighbours(&mut batch, 0..2);
    let script = format!(
        "Issue89Texture:SetTexture('Interface/AddOns/Issue89/quadrants.png'{wrap}) Issue89Texture:SetTexCoord({coords})"
    );
    fixture.append(&mut batch, &script, bounds(0.0, 0.0, 120.0, 120.0));
    neighbours(&mut batch, 2..4);
    fixture.image(&batch, 160, 120)
}

const THREE_REPEATS: [&str; 2] = ["0,3,0,3", "0,0,0,3,3,0,3,3"];

/// INFERRED pixels, VERIFIED arguments: REPEAT and `true` tile the texture's own pixels.
#[test]
fn issue89_repeat_wrap_tiles_the_texture() {
    for wrap in [",'REPEAT','REPEAT'", ",true,true"] {
        for coords in THREE_REPEATS {
            let image = wrapped_quadrants(wrap, coords);
            for (column, row) in [(0, 0), (1, 1), (2, 0), (0, 2), (2, 2)] {
                let (x, y) = (column * 40, row * 40);
                assert_pixel(&image, x + 10, y + 10, RED, 0);
                assert_pixel(&image, x + 30, y + 10, BLUE, 0);
                assert_pixel(&image, x + 10, y + 30, YELLOW, 0);
                assert_pixel(&image, x + 30, y + 30, CYAN, 0);
            }
        }
    }
}

/// INFERRED pixels, VERIFIED default: without wrap arguments the edge pixels continue.
#[test]
fn issue89_clamp_wrap_holds_the_edge_pixels() {
    for wrap in ["", ",'CLAMP','CLAMP'", ",false,false"] {
        for coords in THREE_REPEATS {
            let image = wrapped_quadrants(wrap, coords);
            assert_pixel(&image, 10, 10, RED, 0);
            assert_pixel(&image, 110, 10, BLUE, 0);
            assert_pixel(&image, 10, 110, YELLOW, 0);
            assert_pixel(&image, 110, 110, CYAN, 0);
        }
    }
}

/// INFERRED: each axis has its own mode, and MIRROR reverses every second repeat.
#[test]
fn issue89_wrap_modes_apply_per_axis() {
    let image = wrapped_quadrants(",'MIRROR','CLAMP'", "-1,2,0,3");
    assert_pixel(&image, 10, 10, BLUE, 0);
    assert_pixel(&image, 30, 10, RED, 0);
    assert_pixel(&image, 50, 10, RED, 0);
    assert_pixel(&image, 70, 10, BLUE, 0);
    assert_pixel(&image, 90, 10, BLUE, 0);
    assert_pixel(&image, 50, 110, YELLOW, 0);
}

/// A border wrap with both axes reversed mirrors the file inside its border.
#[test]
fn reversed_tex_coords_with_a_border_mirror_the_file() {
    let mut fixture = Fixture::new();
    let mut batch = QuadBatch::new();
    let script = "Issue89Texture:SetTexture('Interface/AddOns/Issue89/quadrants.png', \
                  'CLAMPTOWHITE', 'CLAMPTOWHITE'); \
                  Issue89Texture:SetTexCoord(1.5, -0.5, 1.5, -0.5)";
    fixture.append(&mut batch, script, bounds(0.0, 0.0, 128.0, 128.0));

    let image = fixture.image(&batch, 128, 128);

    // The file covers 32..96 px on each axis, its right and bottom half first.
    for (x, y, colour) in [
        (48, 48, CYAN),
        (80, 48, YELLOW),
        (48, 80, BLUE),
        (80, 80, RED),
        (16, 64, [255; 4]),
        (112, 64, [255; 4]),
        (64, 16, [255; 4]),
        (64, 112, [255; 4]),
    ] {
        assert_pixel(&image, x, y, colour, 2);
    }
}

const COLORED_TEXT_ROWS: &str = r#"
    local root = CreateFrame("Frame", "ColorRoot", UIParent)
    root:SetAllPoints(UIParent)
    local label = root:CreateFontString(nil, "ARTWORK")
    local button = CreateFrame("Button", nil, root)
    button:SetText("H")
    local edit = CreateFrame("EditBox", nil, root)
    edit:SetAutoFocus(false)
    ColorRows = { label, button, edit }
    for index, row in ipairs(ColorRows) do
        row:SetSize(180, 40)
        row:SetPoint("TOPLEFT", root, "TOPLEFT", 10, 40 - index * 40)
        local text = row == button and button:GetFontString() or row
        text:SetFont("Fonts\\FRIZQT__.TTF", 30, "")
        text:SetShadowOffset(0, 0)
        text:SetTextColor(0, 0, 1)
        row:SetText("|cffff0000H|r H")
    end
"#;

/// The columns of the pixels that `matches` in row `row` of `COLORED_TEXT_ROWS`.
fn columns(image: &RgbaImage, row: u32, matches: fn([u8; 4]) -> bool) -> Vec<u32> {
    (0..image.width())
        .filter(|&x| (row * 40..row * 40 + 40).any(|y| matches(image.get_pixel(x, y).0)))
        .collect()
}

#[test]
fn a_leading_color_escape_paints_only_its_own_letters() {
    let env = WowLuaEnv::new().unwrap();
    env.set_screen_size(200.0, 120.0);
    let fonts = Rc::new(RefCell::new(WowFontSystem::new_without_casc()));
    env.set_font_system(Rc::clone(&fonts));
    env.exec(COLORED_TEXT_ROWS).unwrap();
    let render = || {
        env.fire_on_update(0.016).unwrap();
        let mut textures = TextureManager::new();
        render_registry(&env, &fonts, "ColorRoot", 200, 120, &mut textures)
    };
    let red = |[r, _, b, _]: [u8; 4]| r > 128 && b < 64;
    let blue = |[r, _, b, _]: [u8; 4]| b > 128 && r < 64;
    let image = render();
    for row in 0..3 {
        let (red, blue) = (columns(&image, row, red), columns(&image, row, blue));
        assert!(
            !red.is_empty() && !blue.is_empty(),
            "row {row}: {red:?} {blue:?}"
        );
        assert!(red[red.len() - 1] < blue[0], "row {row}: {red:?} {blue:?}");
    }
    env.exec(r#"for _, row in ipairs(ColorRows) do row:SetText("H H") end"#)
        .unwrap();
    let image = render();
    for row in 0..3 {
        assert!(columns(&image, row, red).is_empty(), "row {row}");
        assert!(!columns(&image, row, blue).is_empty(), "row {row}");
    }
}

/// The selection is a gray rectangle behind the letters, also without the focus
/// (answer 495).
#[test]
fn a_selection_is_drawn_behind_the_letters_of_an_edit_box() {
    let env = WowLuaEnv::new().unwrap();
    env.set_screen_size(200.0, 60.0);
    let fonts = Rc::new(RefCell::new(WowFontSystem::new_without_casc()));
    env.set_font_system(Rc::clone(&fonts));
    env.exec(
        r#"
        local root = CreateFrame("Frame", "SelectionRoot", UIParent)
        root:SetAllPoints(UIParent)
        SelectionBox = CreateFrame("EditBox", nil, root)
        SelectionBox:SetAutoFocus(false)
        SelectionBox:SetPoint("TOPLEFT")
        SelectionBox:SetSize(200, 40)
        SelectionBox:SetFont("Fonts\\FRIZQT__.TTF", 24, "")
        SelectionBox:SetTextColor(1, 1, 1)
        SelectionBox:SetText("HHHH")
        "#,
    )
    .unwrap();
    let count = |script: &str, wanted: [u8; 3]| {
        env.exec(script).unwrap();
        env.fire_on_update(0.016).unwrap();
        let mut textures = TextureManager::new();
        let image = render_registry(&env, &fonts, "SelectionRoot", 200, 60, &mut textures);
        image
            .pixels()
            .filter(|pixel| pixel.0[..3] == wanted)
            .count()
    };
    let (white, gray, red) = ([255; 3], [96; 3], [255, 0, 0]);
    let letters = count("", white);
    assert!(letters > 0);
    // Edge pixels of the letters can have this gray too.
    let edges = count("", gray);
    let half = count("SelectionBox:HighlightText(0, 2)", gray);
    let whole = count("SelectionBox:HighlightText()", gray);
    assert!(edges < half && half < whole, "{edges} {half} {whole}");
    assert_eq!(count("", white), letters, "the letters keep their color");
    assert!(count("SelectionBox:SetHighlightColor(1, 0, 0)", red) > 0);
    assert_eq!(count("SelectionBox:ClearHighlightText()", red), 0);
}

struct RowFixture {
    env: WowLuaEnv,
    fonts: Rc<RefCell<WowFontSystem>>,
}

impl RowFixture {
    /// A shown tooltip with the row that `add_row` adds.
    fn new(add_row: &str) -> Self {
        let env = WowLuaEnv::new().unwrap();
        env.set_screen_size(300.0, 60.0);
        let fonts = Rc::new(RefCell::new(WowFontSystem::new_without_casc()));
        env.set_font_system(Rc::clone(&fonts));
        env.exec(&format!(
            r#"
            local tip = CreateFrame("GameTooltip", "RowTip", UIParent)
            tip:SetOwner(UIParent, "ANCHOR_NONE")
            tip:SetPoint("TOPLEFT")
            tip:{add_row}
            tip:Show()
            "#
        ))
        .unwrap();
        Self { env, fonts }
    }

    /// The columns of the red, green and blue pixels after `script`.
    fn columns_after(&self, script: &str) -> [Vec<u32>; 3] {
        self.env.exec(script).unwrap();
        self.env.fire_on_update(0.016).unwrap();
        let mut textures = TextureManager::new();
        let image = render_registry(&self.env, &self.fonts, "RowTip", 300, 60, &mut textures);
        [0, 1, 2].map(|channel| {
            let strong =
                |pixel: [u8; 4]| (0..3).all(|other| (pixel[other] > 128) == (other == channel));
            (0..image.width())
                .filter(|&x| (0..image.height()).any(|y| strong(image.get_pixel(x, y).0)))
                .collect()
        })
    }
}

#[test]
fn set_text_color_on_a_tooltip_row_colors_its_letters() {
    let tip = RowFixture::new(r#"AddLine("HH", 1, 0, 0)"#);
    let [red, _, blue] = tip.columns_after("");
    assert!(!red.is_empty() && blue.is_empty(), "{red:?} {blue:?}");
    let [red, _, blue] = tip.columns_after("RowTipTextLeft1:SetTextColor(0, 0, 1)");
    assert!(red.is_empty() && !blue.is_empty(), "{red:?} {blue:?}");
}

#[test]
fn set_vertex_color_on_a_font_string_colors_its_letters() {
    let tip = RowFixture::new(r#"AddLine("HH", 1, 0, 0)"#);
    let [red, _, blue] = tip.columns_after("RowTipTextLeft1:SetVertexColor(0, 0, 1)");
    assert!(red.is_empty() && !blue.is_empty(), "{red:?} {blue:?}");
    let [red, _, blue] = tip.columns_after("RowTipTextLeft1:SetTextColor(1, 0, 0)");
    assert!(!red.is_empty() && blue.is_empty(), "{red:?} {blue:?}");
}

#[test]
fn set_text_color_on_a_tooltip_row_keeps_the_color_of_an_escape() {
    let tip = RowFixture::new(r#"AddLine("|cff00ff00H|r H", 1, 0, 0)"#);
    let [red, green, blue] = tip.columns_after("RowTipTextLeft1:SetTextColor(0, 0, 1)");
    assert!(red.is_empty(), "{red:?}");
    assert!(!green.is_empty() && !blue.is_empty(), "{green:?} {blue:?}");
    assert!(green[green.len() - 1] < blue[0], "{green:?} {blue:?}");
}

#[test]
fn set_text_on_a_tooltip_row_changes_its_letters() {
    let tip = RowFixture::new(r#"AddLine("HHHHHH", 1, 0, 0)"#);
    let [long, ..] = tip.columns_after("");
    let [short, ..] = tip.columns_after(r#"RowTipTextLeft1:SetText("H")"#);
    assert!(!short.is_empty(), "the row keeps its color");
    assert!(short[short.len() - 1] < long[long.len() - 1]);
}

#[test]
fn the_right_column_of_a_tooltip_shows_the_text_and_color_of_its_font_string() {
    let tip = RowFixture::new(r#"AddDoubleLine("HH", "HHHH", 1, 0, 0, 1, 0, 0)"#);
    let [red, _, long] = tip.columns_after("RowTipTextRight1:SetTextColor(0, 0, 1)");
    assert!(!red.is_empty() && !long.is_empty(), "{red:?} {long:?}");
    assert!(red[red.len() - 1] < long[0], "{red:?} {long:?}");
    let [_, _, short] = tip.columns_after(r#"RowTipTextRight1:SetText("H")"#);
    assert!(!short.is_empty() && short.len() < long.len());
}

/// The Wrath padding is empty space beside the rows.
#[cfg(feature = "client-wrath")]
#[test]
fn the_right_column_of_a_tooltip_stays_at_its_place_with_padding() {
    let tip = RowFixture::new(r#"AddDoubleLine("HH", "HH", 1, 0, 0, 0, 0, 1)"#);
    let [_, _, blue] = tip.columns_after("");
    assert!(!blue.is_empty());
    let [_, _, padded] = tip.columns_after("RowTip:SetPadding(40) RowTip:Show()");
    assert_eq!(padded, blue);
}

#[test]
fn a_tooltip_row_that_lua_hides_has_no_letters() {
    let tip = RowFixture::new(r#"AddDoubleLine("HH", "HH", 1, 0, 0, 0, 0, 1)"#);
    // A hidden left text counts neither for the width nor for the height of the tooltip. The
    // minimum keeps the right text at its place, the padding keeps the background behind it.
    let [red, _, blue] =
        tip.columns_after("RowTip:SetMinimumWidth(100) RowTip:SetPadding(0, 40) RowTip:Show()");
    assert!(!red.is_empty() && !blue.is_empty(), "{red:?} {blue:?}");
    let [red, _, alone] = tip.columns_after("RowTipTextLeft1:Hide()");
    assert!(red.is_empty(), "{red:?}");
    assert_eq!(alone, blue, "the right text is not cut");
    let [_, _, blue] = tip.columns_after("RowTipTextRight1:Hide()");
    assert!(blue.is_empty(), "{blue:?}");
}

/// VERIFIED (clean room answer 334, item 5): an icon takes the alpha of the text color, not its RGB.
#[test]
fn an_icon_in_text_takes_only_the_alpha_of_the_text_color() {
    let mut fixture = Fixture::new();
    fixture.env.set_screen_size(100.0, 60.0);
    let fonts = Rc::new(RefCell::new(WowFontSystem::new_without_casc()));
    fixture.env.set_font_system(Rc::clone(&fonts));
    fixture
        .env
        .exec(
            r#"
            local root = CreateFrame("Frame", "IconRoot", UIParent)
            root:SetAllPoints(UIParent)
            IconText = root:CreateFontString()
            IconText:SetFont("Fonts\\FRIZQT__.TTF", 20, "")
            IconText:SetPoint("TOPLEFT")
            IconText:SetText("|cff00ff00|TInterface/AddOns/Issue89/neighbour0.png:32|t|r")
            "#,
        )
        .unwrap();
    for (color, shown) in [("0, 0, 1, 1", true), ("1, 1, 1, 0", false)] {
        let script = format!("IconText:SetTextColor({color})");
        fixture.env.exec(&script).unwrap();
        let image = render_registry(
            &fixture.env,
            &fonts,
            "IconRoot",
            100,
            60,
            &mut fixture.textures,
        );
        let magenta = |pixel: &Rgba<u8>| pixel.0[0] > 200 && pixel.0[1] < 50 && pixel.0[2] > 200;
        assert_eq!(image.pixels().any(magenta), shown, "{color}");
    }
}
