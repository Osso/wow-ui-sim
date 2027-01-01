use crate::lua_api::globals::missing_surface::tooltip_info::append_line;
use crate::lua_api::globals::missing_surface::tooltip_info::compose_tooltip;
use crate::lua_api::globals::missing_surface::tooltip_info::global_text;
use crate::lua_api::globals::missing_surface::tooltip_info::named_color;
use crate::lua_api::methods::table_set;
use rilua::Val;
use rilua::vm::state::LuaState;

// Forever TooltipInfoSharedDocumentation.lua:34,107.
const LINE_TYPE_PLAIN: f64 = 0.0;
const TOOLTIP_TYPE_PET_ACTION: f64 = 11.0;

pub const USAGE: &str = "Usage: local data = C_TooltipInfo.GetPetAction(slot)";

pub fn tooltip_for_command(state: &mut LuaState, title_key: &str, body_key: &str) -> Val {
    let Some(title) = global_text(state, title_key) else {
        return Val::Nil;
    };
    // The native builder emits a wrapped second row even on a total body lookup miss.
    let body = global_text(state, body_key).unwrap_or_default();
    let title_color = named_color(state, "HIGHLIGHT_FONT_COLOR");
    let body_color = named_color(state, "NORMAL_FONT_COLOR");
    let tooltip = compose_tooltip(state, TOOLTIP_TYPE_PET_ACTION, None);
    append_line(state, tooltip, LINE_TYPE_PLAIN, &title, title_color);
    let body_line = append_line(state, tooltip, LINE_TYPE_PLAIN, &body, body_color);
    table_set(state, body_line, "wrapText", Val::Bool(true));
    tooltip
}
