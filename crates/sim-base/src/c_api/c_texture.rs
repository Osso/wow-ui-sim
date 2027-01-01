#[cfg(not(feature = "client-wrath"))]
use rilua::LuaResult;
#[cfg(not(feature = "client-wrath"))]
use rilua::Val;
#[cfg(not(feature = "client-wrath"))]
use rilua::vm::state::LuaState;

/// Whether `value` is a Texture object.
#[cfg(not(feature = "client-wrath"))]
pub fn is_texture(state: &LuaState, value: Val) -> LuaResult<bool> {
    use crate::lua_api::methods::{borrow_state, extract_frame_id};
    let Some(id) = extract_frame_id(state, value) else {
        return Ok(false);
    };
    let sim = borrow_state(state)?;
    let kind = sim.widgets.get(id).map(|frame| frame.widget_type);
    Ok(kind == Some(crate::widget::WidgetType::Texture))
}
