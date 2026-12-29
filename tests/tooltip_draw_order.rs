//! The stock tooltips draw the center of their NineSlice, then their textures, then their texts.
//! Wrath has no NineSlice tooltip.
#![cfg(all(feature = "gui", not(feature = "client-wrath")))]

mod tooltip_full_env_helpers;

use sim_gui::iced_app::tooltip::{collect_tooltip_data, prepare_tooltip_layout};
use sim_gui::iced_app::{
    RegistryQuadBatchParams, build_quad_batch_for_registry, compute_frame_rect,
};
use std::cell::RefCell;
use std::rc::Rc;
use tooltip_full_env_helpers::setup_full_env;
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::render::headless::render_to_image;
use wow_ui_sim::render::{GlyphAtlas, WowFontSystem};
use wow_ui_sim::texture::TextureManager;

const WIDTH: u32 = 1024;
const HEIGHT: u32 = 768;

fn env_with_fonts() -> (WowLuaEnv, Rc<RefCell<WowFontSystem>>) {
    let env = setup_full_env();
    let fonts = Rc::new(RefCell::new(WowFontSystem::new()));
    env.set_font_system(Rc::clone(&fonts));
    (env, fonts)
}

/// The pixels of the tooltip `name`, without its border.
fn draw_tooltip(name: &str) -> Vec<[u8; 4]> {
    let (env, fonts) = env_with_fonts();
    // The colors do not need the game files.
    env.exec(&format!(
        r#"
        local tip = {name}
        tip:SetOwner(UIParent, "ANCHOR_NONE")
        tip:SetPoint("CENTER")
        tip:AddLine("HHHHHHHHHHHHHHHHHHHH", 1, 1, 1)
        tip.NineSlice.Center:SetColorTexture(0, 0, 0.5, 0.8)
        -- Above the center, which has sublevel 0. At a tie a toplevel frame draws first.
        local texture = tip:CreateTexture(nil, "BACKGROUND", nil, 1)
        texture:SetColorTexture(1, 0, 0, 1)
        texture:SetPoint("TOPLEFT")
        texture:SetPoint("BOTTOMRIGHT", tip, "BOTTOM")
        tip:Show()
        assert(tip:IsVisible())
        "#
    ))
    .unwrap();
    let mut state = env.state().borrow_mut();
    state.ensure_layout_rects();
    prepare_tooltip_layout(&mut state, &mut fonts.borrow_mut());
    let buckets = state.get_strata_buckets().unwrap().clone();
    let tooltips = collect_tooltip_data(&state);
    let mut glyphs = GlyphAtlas::new();
    let screen = (WIDTH as f32, HEIGHT as f32);
    let batch = build_quad_batch_for_registry(
        RegistryQuadBatchParams::new(&state.widgets, screen, &buckets)
            .root_name(Some(name))
            .tooltip_data(Some(&tooltips))
            .text_ctx(Some((&mut fonts.borrow_mut(), &mut glyphs))),
    );
    let (pixels, size, _) = glyphs.texture_data();
    let mut textures = TextureManager::new();
    let image = render_to_image(&batch, &mut textures, WIDTH, HEIGHT, Some((pixels, size)))
        .expect("headless render");
    let id = state.widgets.get_id_by_name(name).unwrap();
    let rect = compute_frame_rect(&state.widgets, id, screen.0, screen.1);
    let inside = |start: f32, length: f32| (start as u32 + 8)..((start + length) as u32 - 8);
    inside(rect.y, rect.height)
        .flat_map(|y| inside(rect.x, rect.width).map(move |x| (x, y)))
        .map(|(x, y)| image.get_pixel(x, y).0)
        .collect()
}

fn assert_draw_order(name: &str) {
    if crate::common::try_create_gpu_device().is_none() {
        eprintln!("Skipping tooltip image test: no GPU adapter available");
        return;
    }
    let pixels = draw_tooltip(name);
    let count = |wanted: fn(&[u8; 4]) -> bool| pixels.iter().filter(|pixel| wanted(pixel)).count();
    let texture = count(|&[r, g, b, _]| r > 250 && g < 5 && b < 5);
    let center = count(|&[r, g, b, _]| r < 100 && b > r && b > g);
    let text = count(|&[r, g, b, _]| r > 240 && g > 240 && b > 240);
    let total = pixels.len();
    assert!(texture > total / 5, "{name}: texture {texture} of {total}");
    assert!(center > total / 5, "{name}: center {center} of {total}");
    assert!(
        text > 20,
        "{name}: text with its full color {text} of {total}"
    );
}

#[test]
fn a_game_tooltip_draws_its_texture_above_the_center_and_its_text_above_both() {
    assert_draw_order("GameTooltip");
}

/// `ItemRefTooltip` is toplevel, so its show raises it.
#[test]
fn an_item_link_tooltip_draws_its_texture_above_the_center_and_its_text_above_both() {
    assert_draw_order("ItemRefTooltip");
}
