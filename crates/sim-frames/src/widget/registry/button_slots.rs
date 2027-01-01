use crate::widget::DrawLayer;
pub use sim_base::widget::registry::button_slots::ButtonState;

/// The draw layer of a texture that enters a slot (clean-room answer 470, 1.3).
pub(crate) fn slot_draw_layer(key: &str) -> DrawLayer {
    match key {
        "HighlightTexture" => DrawLayer::Highlight,
        "CheckedTexture" | "DisabledCheckedTexture" => DrawLayer::Overlay,
        _ => DrawLayer::Artwork,
    }
}
