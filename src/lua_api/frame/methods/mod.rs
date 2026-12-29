//! Pure helper modules plus the rilua-backed frame method registrars.

pub(crate) mod button_anchor_hierarchy;
pub(crate) mod core_state;
pub(crate) mod forbidden_aspects;
pub(crate) mod map_frames;
pub(crate) mod methods_helpers;
pub(crate) mod methods_hierarchy;
pub(crate) mod misc;
pub(crate) mod secret_origin;
pub(crate) mod text_attribute_event;
pub(crate) mod widget_scroll;
pub(crate) mod widgets;

pub(crate) use widgets::texture::set_wrap_modes_for_xml;

/// The function registered for a public special-texture method. XML binds it directly, so a
/// Lua replacement of the public method is not called during XML loading (clean-room item 64b).
pub(crate) fn special_texture_method(method: &str) -> (&'static str, rilua::vm::closure::RustFn) {
    button_anchor_hierarchy::BUTTON_TEXTURE_METHODS
        .iter()
        .chain(widgets::special_texture_methods())
        .copied()
        .find(|(name, _)| *name == method)
        .unwrap_or_else(|| panic!("{method} is not a special-texture method"))
}
