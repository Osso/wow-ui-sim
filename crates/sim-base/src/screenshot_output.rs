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
    pub fn from_cvars(format: &str, quality: &str) -> Option<Self> {
        match format.to_ascii_lowercase().as_str() {
            "jpg" | "jpeg" => jpeg_encoder_quality(quality).map(Self::Jpeg),
            "tga" => Some(Self::Tga),
            "png" => Some(Self::Png),
            _ => None,
        }
    }

    pub fn extension(self) -> &'static str {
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
