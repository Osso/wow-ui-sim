//! Drawn pixels of BC textures whose mip levels have different colours.

use super::HeadlessRenderContext;
use crate::render::QuadBatch;
use crate::render::shader::{
    BcFormat, FLAG_NEAREST, FLAG_TRILINEAR, GpuBcTextureData, WowUiPrimitive,
};
use iced::{Point, Rectangle, Size};
use std::sync::Arc;

const RED: u16 = 0xf800;
const GREEN: u16 = 0x07e0;
const WHITE: u16 = 0xffff;

fn bc1_block(colour: u16) -> Vec<u8> {
    let [low, high] = colour.to_le_bytes();
    vec![low, high, low, high, 0, 0, 0, 0]
}

fn bc3_block(colour: u16, alpha: u8) -> Vec<u8> {
    let alpha_block = vec![alpha, alpha, 0, 0, 0, 0, 0, 0];
    [alpha_block, bc1_block(colour)].concat()
}

/// A square file with every block of one level equal to `block(level)`.
fn texture(path: &str, size: u32, block: impl Fn(u32) -> Vec<u8>) -> GpuBcTextureData {
    let levels = (0..sim_texture::bc_level_count(size, size)).map(|level| {
        let (wide, high) = sim_texture::bc_level_blocks(size, size, level);
        block(level).repeat((wide * high) as usize)
    });
    let bc_format = if block(0).len() == 8 {
        BcFormat::Bc1
    } else {
        BcFormat::Bc3
    };
    GpuBcTextureData {
        path: path.into(),
        width: size,
        height: size,
        bc_data: levels.collect::<Vec<_>>().concat().into(),
        bc_format,
    }
}

/// The last texture on white, `drawn` pixels wide and high. `None` on a device
/// that takes no BC data.
fn render(textures: Vec<GpuBcTextureData>, drawn: u32, flags: u32) -> Option<image::RgbaImage> {
    let mut context = HeadlessRenderContext::new(drawn, drawn).expect("headless GPU");
    if !crate::render::shader::atlas_bc::is_bc_supported() {
        return None;
    }
    let bounds = Rectangle::new(Point::ORIGIN, Size::new(drawn as f32, drawn as f32));
    let mut batch = QuadBatch::new();
    batch.push_solid(bounds, [1.0; 4]);
    let path = textures.last().unwrap().path.clone();
    batch.push_textured_path(bounds, &path, [1.0; 4], crate::BlendMode::Alpha);
    batch.set_extra_flags(4, flags);
    let mut primitive =
        WowUiPrimitive::new_merged_with_textures(Arc::new(batch), Vec::new(), textures);
    Some(context.render(&mut primitive).expect("read back"))
}

fn assert_all_pixels(image: &image::RgbaImage, colour: [u8; 4], case: &str) {
    for (x, y, pixel) in image.enumerate_pixels() {
        assert_eq!(pixel.0, colour, "{case} at ({x}, {y})");
    }
}

/// Level 0 is red, the smaller levels are green.
fn red_then_green(path: &str) -> GpuBcTextureData {
    texture(path, 64, |level| {
        bc1_block(if level == 0 { RED } else { GREEN })
    })
}

#[test]
fn a_smaller_bc_picture_draws_the_smaller_levels_of_the_file() {
    for (drawn, colour) in [(64, [255, 0, 0, 255]), (16, [0, 255, 0, 255])] {
        let Some(image) = render(vec![red_then_green("bc-levels")], drawn, 0) else {
            return;
        };
        assert_all_pixels(&image, colour, &format!("{drawn} pixels"));
    }
}

#[test]
fn nearest_draws_the_first_level_of_a_bc_file() {
    let Some(image) = render(vec![red_then_green("bc-nearest")], 16, FLAG_NEAREST) else {
        return;
    };
    assert_all_pixels(&image, [255, 0, 0, 255], "nearest");
}

/// 48 and 40 pixels are 0.42 and 0.68 of a level below the 64 texels of the file.
#[test]
fn linear_draws_the_nearest_level_and_trilinear_mixes_two() {
    for (drawn, colour) in [(48, [255, 0, 0, 255]), (40, [0, 255, 0, 255])] {
        let Some(linear) = render(vec![red_then_green("bc-linear")], drawn, 0) else {
            return;
        };
        assert_all_pixels(&linear, colour, &format!("linear, {drawn} pixels"));
        let mixed = render(vec![red_then_green("bc-mixed")], drawn, FLAG_TRILINEAR).unwrap();
        let [red, green, ..] = mixed.get_pixel(drawn / 2, drawn / 2).0;
        assert!(red > 100 && green > 100, "{drawn} pixels: {red}, {green}");
    }
}

#[test]
fn a_small_bc_picture_has_no_colour_of_the_next_cell() {
    // Both files fill their cell, so the red one touches the green one.
    let red = texture("bc-red-cell", 256, |_| bc1_block(RED));
    let green = texture("bc-green-cell", 256, |_| bc1_block(GREEN));
    let Some(image) = render(vec![red, green], 7, 0) else {
        return;
    };
    assert_all_pixels(&image, [0, 255, 0, 255], "green cell");
}

#[test]
fn a_transparent_bc_level_does_not_darken_the_next_level() {
    // Between the two levels the black of the transparent level has no weight.
    let stroke = texture("bc-white-stroke", 64, |level| match level {
        0 => bc3_block(0, 0),
        _ => bc3_block(WHITE, 255),
    });
    let Some(image) = render(vec![stroke], 45, FLAG_TRILINEAR) else {
        return;
    };
    for (x, y, pixel) in image.enumerate_pixels() {
        assert!(pixel.0[0] >= 252, "white on white at ({x}, {y}): {pixel:?}");
    }
}
