use crate::xml::ColorXml;
pub(crate) use sim_base::loader::xml_color::lua_color_name;
use sim_base::loader::xml_color::native_channels;
use sim_base::loader::xml_color::numeric_channels;
pub(crate) use sim_base::loader::xml_color::widget_color;

/// `r`, `g`, `b`, `a` as Lua number literals. `missing_rgb` is the value of an
/// absent numeric channel.
pub fn lua_channels(color: &ColorXml, missing_rgb: f32) -> [String; 4] {
    match native_channels(color) {
        Some(channels) => channels.map(|channel| channel.to_string()),
        None => numeric_channels(color, missing_rgb).map(|channel| channel.to_string()),
    }
}
