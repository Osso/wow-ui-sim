//! Pixels of files whose level 0 is red and whose smaller levels are green, drawn
//! with each filter.

use super::render_to_image;
use crate::render::QuadBatch;
use crate::render::shader::FLAG_NEAREST;
use iced::{Point, Rectangle, Size};
use wow_ui_sim::texture::{LEVELS_SUFFIX, TextureManager};

const RED: [u8; 4] = [255, 0, 0, 255];
const GREEN: [u8; 4] = [0, 255, 0, 255];

#[derive(Clone, Copy, Debug)]
enum Format {
    Bc1,
    Bc3,
    Uncompressed,
}

const FORMATS: [Format; 3] = [Format::Bc1, Format::Bc3, Format::Uncompressed];

impl Format {
    /// Compression, alpha bits and alpha type of a BLP2 header.
    fn header(self) -> [u8; 3] {
        match self {
            Self::Bc1 => [2, 0, 0],
            Self::Bc3 => [2, 8, 7],
            Self::Uncompressed => [3, 8, 0],
        }
    }

    /// One mip level with one opaque colour, red or green.
    fn level(self, size: u32, red: bool) -> Vec<u8> {
        let colour: u16 = if red { 0xf800 } else { 0x07e0 };
        let [low, high] = colour.to_le_bytes();
        let block = [low, high, low, high, 0, 0, 0, 0];
        let blocks = size.div_ceil(4).pow(2) as usize;
        match self {
            Self::Bc1 => block.repeat(blocks),
            Self::Bc3 => [[255, 255, 0, 0, 0, 0, 0, 0], block]
                .concat()
                .repeat(blocks),
            Self::Uncompressed => {
                let bgra = if red {
                    [0, 0, 255, 255]
                } else {
                    [0, 255, 0, 255]
                };
                bgra.repeat((size * size) as usize)
            }
        }
    }
}

/// A square BLP2 file with `levels` mip levels.
fn blp(format: Format, size: u32, levels: usize) -> Vec<u8> {
    const DATA_START: usize = 148 + 1024;
    let mut bytes = vec![0u8; DATA_START];
    bytes[..8].copy_from_slice(b"BLP2\x01\0\0\0");
    bytes[8..11].copy_from_slice(&format.header());
    bytes[11] = u8::from(levels > 1);
    let write = |bytes: &mut Vec<u8>, at: usize, value: u32| {
        bytes[at..at + 4].copy_from_slice(&value.to_le_bytes());
    };
    write(&mut bytes, 12, size);
    write(&mut bytes, 16, size);
    for level in 0..levels {
        let data = format.level((size >> level).max(1), level == 0);
        let start = bytes.len() as u32;
        write(&mut bytes, 20 + 4 * level, start);
        write(&mut bytes, 84 + 4 * level, data.len() as u32);
        bytes.extend(data);
    }
    bytes
}

/// An addon folder with one texture file for each entry.
fn addons(files: &[(&str, Vec<u8>)]) -> tempfile::TempDir {
    let root = tempfile::tempdir().unwrap();
    std::fs::create_dir(root.path().join("Levels")).unwrap();
    for (name, bytes) in files {
        std::fs::write(root.path().join(format!("Levels/{name}.blp")), bytes).unwrap();
    }
    root
}

pub(in crate::render) fn bc1_addon() -> (tempfile::TempDir, String) {
    let name = "cached-dxt";
    (addons(&[(name, blp(Format::Bc1, 4, 1))]), path(name))
}

fn path(name: &str) -> String {
    format!("Interface/AddOns/Levels/{name}")
}

/// Square pictures of `drawn` pixels in a row: request path and flags of each.
fn render(root: &tempfile::TempDir, drawn: u32, pictures: &[(String, u32)]) -> image::RgbaImage {
    let mut batch = QuadBatch::new();
    for (index, (path, flags)) in pictures.iter().enumerate() {
        let left = Point::new((index as u32 * drawn) as f32, 0.0);
        let bounds = Rectangle::new(left, Size::new(drawn as f32, drawn as f32));
        batch.push_textured_path(bounds, path, [1.0; 4], wow_ui_sim::BlendMode::Alpha);
        batch.set_extra_flags(4, *flags);
    }
    let mut textures = TextureManager::new().with_addons_path(root.path());
    let width = drawn * pictures.len() as u32;
    render_to_image(&batch, &mut textures, width, drawn, None).expect("headless render")
}

fn assert_picture(image: &image::RgbaImage, index: u32, colour: [u8; 4], case: &str) {
    let size = image.height();
    for y in 0..size {
        for x in index * size..(index + 1) * size {
            assert_eq!(image.get_pixel(x, y).0, colour, "{case} at ({x}, {y})");
        }
    }
}

#[test]
fn one_frame_draws_a_file_with_and_without_its_smaller_levels() {
    for format in FORMATS {
        let root = addons(&[("full", blp(format, 64, 7))]);
        let pictures = [
            (path("full"), 0),
            (path("full"), FLAG_NEAREST),
            (path("full") + LEVELS_SUFFIX, 0),
        ];

        let image = render(&root, 16, &pictures);

        assert_picture(&image, 0, RED, &format!("{format:?} LINEAR"));
        assert_picture(&image, 1, RED, &format!("{format:?} NEAREST"));
        assert_picture(&image, 2, GREEN, &format!("{format:?} TRILINEAR"));
    }
}

#[test]
fn trilinear_draws_level_0_of_a_file_with_one_level() {
    for format in FORMATS {
        let root = addons(&[("one", blp(format, 64, 1))]);

        let image = render(&root, 16, &[(path("one") + LEVELS_SUFFIX, 0)]);

        assert_picture(&image, 0, RED, &format!("{format:?}"));
    }
}

/// 45 pixels are half a level below the 64 texels of the file.
#[test]
fn trilinear_mixes_two_levels() {
    for format in FORMATS {
        let root = addons(&[("mixed", blp(format, 64, 7))]);

        let image = render(&root, 45, &[(path("mixed") + LEVELS_SUFFIX, 0)]);

        let [red, green, ..] = image.get_pixel(22, 22).0;
        assert!(red > 100 && green > 100, "{format:?}: {red}, {green}");
    }
}

#[test]
fn a_smaller_level_has_no_colour_of_the_next_cell() {
    for format in FORMATS {
        // Both files fill their cell, so the cells touch.
        let files = [("red", blp(format, 256, 1)), ("green", blp(format, 256, 9))];
        let root = addons(&files);
        let pictures = ["red", "green"].map(|name| (path(name) + LEVELS_SUFFIX, 0));

        let image = render(&root, 7, &pictures);

        assert_picture(&image, 0, RED, &format!("{format:?} red"));
        assert_picture(&image, 1, GREEN, &format!("{format:?} green"));
    }
}

/// A block format stops at a smaller side of 4 texels, the others at 1x1.
#[test]
fn only_the_levels_request_keeps_the_smaller_levels() {
    let files = [
        ("bc1", blp(Format::Bc1, 256, 9)),
        ("short", blp(Format::Bc1, 256, 3)),
        ("raw", blp(Format::Uncompressed, 256, 9)),
    ];
    let root = addons(&files);
    let mut textures = TextureManager::new().with_addons_path(root.path());
    let bytes =
        |sizes: &[usize], per: usize| sizes.iter().map(|size| size * size * per).sum::<usize>();

    let mut bc = |path: String| textures.load_bc(&path).unwrap().bc_data.len();
    let [full, short] = [&[64, 32, 16, 8, 4, 2, 1][..], &[64, 32, 16]].map(|sizes| bytes(sizes, 8));
    assert_eq!(bc(path("bc1")), 64 * 64 * 8);
    assert_eq!(bc(path("bc1") + LEVELS_SUFFIX), full);
    assert_eq!(bc(path("short") + LEVELS_SUFFIX), short);

    let mut rgba = |path: String| textures.load(&path).unwrap().pixels.len();
    let full = bytes(&[256, 128, 64, 32, 16, 8, 4, 2, 1], 4);
    assert_eq!(rgba(path("raw")), 256 * 256 * 4);
    assert_eq!(rgba(path("raw") + LEVELS_SUFFIX), full);
}

#[test]
fn level_counts_follow_the_sides_of_the_file() {
    let blocks = |width, height| sim_texture::level_count(width, height, true);
    assert_eq!(
        (blocks(256, 256), blocks(256, 64), blocks(64, 4)),
        (7, 5, 1)
    );
    let texels = |width, height| sim_texture::level_count(width, height, false);
    assert_eq!((texels(256, 256), texels(256, 64), texels(1, 1)), (9, 9, 1));
}
