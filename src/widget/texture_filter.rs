//! Texture filter modes of `SetTexture` and `SetAtlas`.

/// How a texture is sampled. All sources that name no filter, XML too, use LINEAR.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum TextureFilter {
    /// The texel that holds the sample point.
    Nearest,
    /// Linear between texels, on the nearest mip level.
    #[default]
    Linear,
    /// Linear between texels and between two mip levels.
    Trilinear,
}

impl TextureFilter {
    /// Letter case does not count. An unknown name selects LINEAR.
    pub fn from_wow_str(name: &str) -> Self {
        match name.to_ascii_uppercase().as_str() {
            "NEAREST" => Self::Nearest,
            "TRILINEAR" => Self::Trilinear,
            _ => Self::Linear,
        }
    }
}
