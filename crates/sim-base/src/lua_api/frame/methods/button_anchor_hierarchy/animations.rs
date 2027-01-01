//! Animation group and animation creation/control methods.

use crate::lua_api::animation::AnimationType;
pub mod fields;
mod path;
mod transforms;
mod vertex_color;

pub(crate) use path::CONTROL_POINT_METHODS;

/// The methods that only this animation type has.
pub(crate) fn own_animation_methods(
    anim_type: AnimationType,
) -> &'static [(&'static str, rilua::RustFn)] {
    match anim_type {
        AnimationType::Path => path::PATH_METHODS,
        AnimationType::VertexColor => vertex_color::VERTEX_COLOR_METHODS,
        _ => transforms::transform_methods(anim_type),
    }
}
