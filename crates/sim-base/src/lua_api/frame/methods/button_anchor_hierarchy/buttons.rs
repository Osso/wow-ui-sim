use crate::lua_api::methods::borrow_state;
use crate::lua_api::methods::table_get;
use rilua::LuaResult;
use rilua::Val;
use rilua::vm::state::LuaState;

// ── Button font objects ───────────────────────────────────────────────────────

use crate::lua_api::methods::registry_table_or_create;

pub fn get_or_create_button_font_store(state: &mut LuaState) -> Val {
    registry_table_or_create(state, "__button_font_objects")
}

pub fn active_button_font_slot(state: &LuaState, id: u64) -> LuaResult<Option<&'static str>> {
    let sim = borrow_state(state)?;
    let Some(frame) = sim.widgets.get(id) else {
        return Ok(None);
    };
    if !matches!(
        frame.widget_type,
        crate::widget::WidgetType::Button | crate::widget::WidgetType::CheckButton
    ) {
        return Ok(None);
    }
    // Text highlight remains active while pushed, unlike highlight textures.
    Ok(Some(if !frame.is_enabled() {
        "disabled"
    } else if frame.highlight_locked || sim.hovered_frame == Some(id) {
        "highlight"
    } else {
        "normal"
    }))
}

pub fn refresh_button_font(state: &mut LuaState, id: u64) -> LuaResult<()> {
    let Some(slot) = active_button_font_slot(state, id)? else {
        return Ok(());
    };
    let store = get_or_create_button_font_store(state);
    let font_object = table_get(state, store, &format!("{id}:{slot}"));
    if !matches!(font_object, Val::Table(_)) {
        return Ok(());
    }
    let new_child = super::font_strings::find_existing_text_child(state, id).is_none();
    if let Some(child_id) = super::font_strings::ensure_button_text_child(state, id)? {
        super::font_strings::project_font_object_for_frame(state, child_id, font_object)?;
        if new_child {
            super::font_strings::anchor_new_button_text(state, id, child_id)?;
        }
    }
    Ok(())
}
