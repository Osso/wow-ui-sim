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
