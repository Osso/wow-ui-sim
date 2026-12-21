use super::{Color, texture_alpha_from_byte};
use crate::client_profile::{ACTIVE, ClientProfile};

/// Byte tint for Texture color writes; other tint producers keep their raw RGBA.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum VertexColor {
    TextureRgb([u8; 3]),
    Raw(Color),
}

impl VertexColor {
    /// Render tint excludes the Texture scalar alpha, applied separately.
    pub fn tint(self) -> Color {
        match self {
            Self::TextureRgb(rgb) => {
                let [r, g, b] = rgb.map(decode_vertex_color_byte);
                Color::rgb(r, g, b)
            }
            Self::Raw(color) => color,
        }
    }
}

pub(crate) fn decode_vertex_color_byte(value: u8) -> f32 {
    match ACTIVE {
        ClientProfile::WowForever => f32::from(value) / 255.0,
        _ => texture_alpha_from_byte(value),
    }
}
