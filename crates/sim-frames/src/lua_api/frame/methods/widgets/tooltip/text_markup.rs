use crate::widget::{Color, TextSegment};
use rilua::vm::state::LuaState;
use sim_base::lua_api::frame::methods::widgets::tooltip::text_markup::parse_tooltip_color_segments;

pub(crate) fn presentation_segments(state: &mut LuaState, text: &str) -> Vec<TextSegment> {
    parse_tooltip_color_segments(state, text)
        .1
        .into_iter()
        .map(|(text, color)| TextSegment {
            text,
            color: color.map(|(r, g, b)| Color::rgb(r as f32, g as f32, b as f32)),
        })
        .collect()
}
