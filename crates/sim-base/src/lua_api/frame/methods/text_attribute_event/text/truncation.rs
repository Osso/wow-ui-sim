use super::text_measurement_frame;
use crate::lua_api::methods::borrow_state;
use crate::render::single_line::permitted_lines;
use crate::widget::WidgetType;
use rilua::vm::state::LuaState;

/// The lines that `GetStringHeight()` and the automatic height count, 0 for
/// all. It reads the explicit size only, never a size from anchors: without an
/// explicit width no line limit applies (answer 277 d).
pub(super) fn string_height_lines(state: &LuaState, id: u64) -> u32 {
    let sim = borrow_state(state).expect("sim state should exist");
    let Some(own) = sim.widgets.get(id) else {
        return 0;
    };
    let frame = text_measurement_frame(&sim, own);
    if frame.widget_type != WidgetType::FontString {
        return frame.max_lines;
    }
    if !frame.word_wrap {
        return 1;
    }
    if frame.width_is_text_auto {
        return 0;
    }
    let height = (!frame.height_is_text_auto).then_some(frame.height);
    permitted_lines(frame, height, sim.px_per_unit())
}
