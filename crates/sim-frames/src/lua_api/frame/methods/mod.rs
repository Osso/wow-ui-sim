//! Pure helper modules plus the rilua-backed frame method registrars.

pub mod button_anchor_hierarchy;
pub mod core_state;
pub mod forbidden_aspects;
pub mod map_frames;
pub mod methods_helpers;
pub mod methods_hierarchy;
pub mod misc;
pub(crate) mod secret_origin;
pub mod text_attribute_event;
pub mod widget_scroll;
pub mod widgets;

/// The function registered for a public special-texture method. XML binds it directly, so a
/// Lua replacement of the public method is not called during XML loading (clean-room item 64b).
pub fn special_texture_method(method: &str) -> (&'static str, rilua::vm::closure::RustFn) {
    button_anchor_hierarchy::BUTTON_TEXTURE_METHODS
        .iter()
        .chain(widgets::special_texture_methods())
        .copied()
        .find(|(name, _)| *name == method)
        .unwrap_or_else(|| panic!("{method} is not a special-texture method"))
}
