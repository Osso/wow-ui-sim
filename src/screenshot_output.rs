//! Shared screenshot encoding; callers retain responsibility for image geometry and colors.

use std::fs::File;
use std::io::{Cursor, Write};
use std::path::{Path, PathBuf};

use image::buffer::ConvertBuffer;

/// The file format of one `Screenshot()` call, from `screenshotFormat` and `screenshotQuality`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScreenshotEncoding {
    /// With the encoder quality.
    Jpeg(u8),
    Tga,
    Png,
}

impl ScreenshotEncoding {
    /// `None` for a value that the client does not accept. The quality applies to JPEG only.
    pub(crate) fn from_cvars(format: &str, quality: &str) -> Option<Self> {
        match format.to_ascii_lowercase().as_str() {
            "jpg" | "jpeg" => jpeg_encoder_quality(quality).map(Self::Jpeg),
            "tga" => Some(Self::Tga),
            "png" => Some(Self::Png),
            _ => None,
        }
    }

    fn extension(self) -> &'static str {
        match self {
            Self::Jpeg(_) => "jpg",
            Self::Tga => "tga",
            Self::Png => "png",
        }
    }
}

/// VERIFIED: `floor((11 * q + 90) / 2)` for a `screenshotQuality` of 1 to 10.
fn jpeg_encoder_quality(quality: &str) -> Option<u8> {
    let quality: u8 = quality.parse().ok()?;
    (1..=10).contains(&quality).then(|| (11 * quality + 90) / 2)
}

/// Write `image` as `<directory>/<stem>.<extension>`. No file is overwritten: a
/// second picture of the same second gets the next free name, `<stem>_2` and so on.
pub(crate) fn save_game_screenshot(
    image: &image::RgbaImage,
    directory: &Path,
    stem: &str,
    encoding: ScreenshotEncoding,
) -> Result<PathBuf, String> {
    let bytes = encode_game_screenshot(image, encoding)?;
    std::fs::create_dir_all(directory)
        .map_err(|error| format!("Failed to create '{}': {error}", directory.display()))?;
    let (path, mut file) = create_free_file(directory, stem, encoding.extension())?;
    file.write_all(&bytes)
        .map_err(|error| format!("Failed to write '{}': {error}", path.display()))?;
    Ok(path)
}

fn encode_game_screenshot(
    image: &image::RgbaImage,
    encoding: ScreenshotEncoding,
) -> Result<Vec<u8>, String> {
    let mut bytes = Cursor::new(Vec::new());
    let result = match encoding {
        ScreenshotEncoding::Jpeg(quality) => {
            let rgb: image::RgbImage = image.convert();
            image::codecs::jpeg::JpegEncoder::new_with_quality(&mut bytes, quality).encode(
                rgb.as_raw(),
                rgb.width(),
                rgb.height(),
                image::ExtendedColorType::Rgb8,
            )
        }
        ScreenshotEncoding::Tga => image.write_to(&mut bytes, image::ImageFormat::Tga),
        ScreenshotEncoding::Png => image.write_to(&mut bytes, image::ImageFormat::Png),
    };
    result.map_err(|error| format!("Failed to encode the screenshot: {error}"))?;
    Ok(bytes.into_inner())
}

fn create_free_file(
    directory: &Path,
    stem: &str,
    extension: &str,
) -> Result<(PathBuf, File), String> {
    let mut path = directory.join(format!("{stem}.{extension}"));
    let mut number = 1;
    loop {
        match File::create_new(&path) {
            Ok(file) => return Ok((path, file)),
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => number += 1,
            Err(error) => return Err(format!("Failed to create '{}': {error}", path.display())),
        }
        path = directory.join(format!("{stem}_{number}.{extension}"));
    }
}

/// `WoWScrnShot_MMDDYY_HHMMSS` of the local time. UNKNOWN: the native time zone.
pub(crate) fn game_screenshot_stem() -> Result<String, String> {
    let time = local_time()?;
    Ok(format!(
        "WoWScrnShot_{:02}{:02}{:02}_{:02}{:02}{:02}",
        time.tm_mon + 1,
        time.tm_mday,
        time.tm_year % 100,
        time.tm_hour,
        time.tm_min,
        time.tm_sec
    ))
}

fn local_time() -> Result<libc::tm, String> {
    // SAFETY: `tm` is a plain C struct, and each call writes only to its output argument.
    unsafe {
        let now = libc::time(std::ptr::null_mut());
        let mut time: libc::tm = std::mem::zeroed();
        #[cfg(not(windows))]
        let converted = !libc::localtime_r(&now, &mut time).is_null();
        #[cfg(windows)]
        let converted = libc::localtime_s(&mut time, &now) == 0;
        converted
            .then_some(time)
            .ok_or_else(|| "The local time is not available".to_string())
    }
}

/// Save RGBA pixels as lossless PNG or lossy WebP, forcing the matching extension.
#[cfg(feature = "gui")]
pub fn save_screenshot(
    img: &image::RgbaImage,
    output: &Path,
    png: bool,
    webp_quality: f32,
) -> Result<PathBuf, String> {
    let output = output.with_extension(if png { "png" } else { "webp" });
    if png {
        img.save_with_format(&output, image::ImageFormat::Png)
            .map_err(|error| {
                format!(
                    "Failed to save screenshot to '{}': {error}",
                    output.display()
                )
            })?;
    } else {
        let encoder = webp::Encoder::from_rgba(img.as_raw(), img.width(), img.height());
        let encoded = encoder.encode(webp_quality);
        std::fs::write(&output, &*encoded).map_err(|error| {
            format!(
                "Failed to save screenshot to '{}': {error}",
                output.display()
            )
        })?;
    }
    Ok(output)
}

#[cfg(all(test, feature = "gui"))]
mod tests {
    use super::save_screenshot;
    use image::{ImageFormat, RgbaImage};
    use std::fs;

    fn rgba_fixture() -> RgbaImage {
        RgbaImage::from_raw(
            2,
            2,
            vec![
                12, 34, 56, 255, 78, 90, 123, 128, 145, 167, 189, 0, 210, 232, 254, 1,
            ],
        )
        .unwrap()
    }

    #[test]
    fn png_preserves_every_rgba_byte_and_forces_extension() {
        let directory = tempfile::tempdir().unwrap();
        let image = rgba_fixture();
        for filename in ["capture.webp", "capture.jpg", "capture", "capture.png"] {
            let requested = directory.path().join(filename);
            let expected = requested.with_extension("png");
            let saved = save_screenshot(&image, &requested, true, 15.0).unwrap();

            assert_eq!(saved, expected);
            let bytes = fs::read(&saved).unwrap();
            assert!(bytes.starts_with(b"\x89PNG\r\n\x1a\n"));
            let decoded = image::load_from_memory_with_format(&bytes, ImageFormat::Png)
                .unwrap()
                .to_rgba8();
            assert_eq!(decoded.dimensions(), image.dimensions());
            assert_eq!(decoded.as_raw(), image.as_raw());
            if requested != expected {
                assert!(!requested.exists());
            }
            fs::remove_file(saved).unwrap();
        }
    }

    #[test]
    fn webp_has_riff_webp_signature_and_forces_extension() {
        let directory = tempfile::tempdir().unwrap();
        let image = rgba_fixture();
        for quality in [15.0, 65.0] {
            for filename in ["capture.png", "capture", "capture.webp"] {
                let requested = directory.path().join(filename);
                let expected = requested.with_extension("webp");
                let saved = save_screenshot(&image, &requested, false, quality).unwrap();

                assert_eq!(saved, expected);
                let bytes = fs::read(&saved).unwrap();
                assert_eq!(&bytes[..4], b"RIFF");
                assert_eq!(&bytes[8..12], b"WEBP");
                let decoded =
                    image::load_from_memory_with_format(&bytes, ImageFormat::WebP).unwrap();
                assert_eq!((decoded.width(), decoded.height()), image.dimensions());
                if requested != expected {
                    assert!(!requested.exists());
                }
                fs::remove_file(saved).unwrap();
            }
        }
    }

    #[test]
    fn missing_parent_returns_write_error_for_both_formats() {
        let directory = tempfile::tempdir().unwrap();
        let requested = directory.path().join("missing/capture.jpg");
        for png in [true, false] {
            let error = save_screenshot(&rgba_fixture(), &requested, png, 65.0).unwrap_err();
            assert!(!error.is_empty());
            assert!(!requested.with_extension("png").exists());
            assert!(!requested.with_extension("webp").exists());
        }
        assert!(!directory.path().join("missing").exists());
    }

    #[test]
    fn directory_destination_returns_write_error_for_both_formats() {
        let directory = tempfile::tempdir().unwrap();
        let requested = directory.path().join("capture.jpg");
        for (png, extension) in [(true, "png"), (false, "webp")] {
            let destination = requested.with_extension(extension);
            fs::create_dir(&destination).unwrap();
            let error = save_screenshot(&rgba_fixture(), &requested, png, 65.0).unwrap_err();
            assert!(!error.is_empty());
            assert!(destination.is_dir());
            assert_eq!(fs::read_dir(&destination).unwrap().count(), 0);
        }
    }
}
