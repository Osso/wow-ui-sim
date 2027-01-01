//! The one resolver of XML `<Color>` elements.
//!
//! The native XML parser looks `color="NAME"` up in the GlobalColor table of the
//! client and copies the channels. It never reads the Lua environment. Wrath has
//! no such table in our data, so its names stay Lua globals.

use crate::client_profile::ACTIVE;
use crate::xml::ColorXml;

/// The Lua global that a colour name reads on Wrath.
pub fn lua_color_name(color: &ColorXml) -> Option<&str> {
    color
        .color
        .as_deref()
        .filter(|_| !ACTIVE.publishes_global_color_rows())
}

/// RGBA of a named colour from the client's rows. An unknown name is opaque
/// black, and `a` replaces the alpha. The numeric `r`, `g`, `b` do not count.
/// `None` for a numeric element, and on Wrath.
pub fn native_channels(color: &ColorXml) -> Option<[f64; 4]> {
    if !ACTIVE.publishes_global_color_rows() {
        return None;
    }
    let name = color.color.as_deref()?;
    let [r, g, b, a] = crate::c_api::c_ui_color::native_color(name).unwrap_or([0.0, 0.0, 0.0, 1.0]);
    Some([r, g, b, color.a.map_or(a, f64::from)])
}

/// The colour for Rust widget state; `missing_rgb` as in [`lua_channels`].
pub fn widget_color(color: &ColorXml, missing_rgb: f32) -> crate::widget::Color {
    let [r, g, b, a] = match native_channels(color) {
        Some(channels) => channels.map(|channel| channel as f32),
        None => numeric_channels(color, missing_rgb),
    };
    crate::widget::Color::new(r, g, b, a)
}

pub fn numeric_channels(color: &ColorXml, missing_rgb: f32) -> [f32; 4] {
    [
        color.r.unwrap_or(missing_rgb),
        color.g.unwrap_or(missing_rgb),
        color.b.unwrap_or(missing_rgb),
        color.a.unwrap_or(1.0),
    ]
}
