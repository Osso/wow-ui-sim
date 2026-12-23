//! Texture wrap modes of `SetTexture` and `SetAtlas`.

/// VERIFIED on Retail 70688 and Forever 70707: names and native values.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum WrapMode {
    #[default]
    Clamp = 0,
    Repeat = 1,
    ClampToBlack = 2,
    ClampToBlackAdditive = 3,
    ClampToWhite = 4,
    Mirror = 5,
}

impl WrapMode {
    pub fn from_wow_str(name: &str) -> Option<Self> {
        Some(match name.to_ascii_uppercase().as_str() {
            "CLAMP" => Self::Clamp,
            "REPEAT" => Self::Repeat,
            "CLAMPTOBLACK" => Self::ClampToBlack,
            "CLAMPTOBLACKADDITIVE" => Self::ClampToBlackAdditive,
            "CLAMPTOWHITE" => Self::ClampToWhite,
            "MIRROR" => Self::Mirror,
            _ => return None,
        })
    }
}
