//! UIDropDownMenu_* globals and registration helpers.

use super::helpers::get_global;
use super::helpers::set_global_num;
use crate::lua_api::methods::extract_frame_id;
use crate::lua_bridge::FromStack;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};
use sim_frames::lua_api::globals::create_frame::dropdown_api::apply_button_text_from_info;
use sim_frames::lua_api::globals::create_frame::dropdown_api::copy_info_to_button_fields;
use sim_frames::lua_api::globals::create_frame::dropdown_api::increment_list_button_count;
pub use sim_frames::lua_api::globals::create_frame::dropdown_api::register_dropdown_constants;
use sim_frames::lua_api::globals::create_frame::dropdown_api::register_dropdown_enable_nav;
pub use sim_frames::lua_api::globals::create_frame::dropdown_api::register_dropdown_queries;
pub use sim_frames::lua_api::globals::create_frame::dropdown_api::register_dropdown_selections;
pub use sim_frames::lua_api::globals::create_frame::dropdown_api::ui_dropdown_menu_create_info;
pub use sim_frames::lua_api::globals::create_frame::dropdown_api::ui_dropdown_menu_get_text;
pub use sim_frames::lua_api::globals::create_frame::dropdown_api::ui_dropdown_menu_initialize;
pub use sim_frames::lua_api::globals::create_frame::dropdown_api::ui_dropdown_menu_set_text;
pub use sim_frames::lua_api::globals::create_frame::dropdown_api::ui_dropdown_menu_set_width;

// ---------------------------------------------------------------------------
// UIDropDownMenu_AddButton
// ---------------------------------------------------------------------------

/// `UIDropDownMenu_AddButton(info, level)`
///
/// Adds a button entry to the appropriate DropDownList.
pub fn ui_dropdown_menu_add_button(state: &mut LuaState) -> LuaResult<u32> {
    let info: Val = FromStack::from_stack(state, 1)?;
    let level_val: Option<f64> = FromStack::from_stack(state, 2)?;
    let level = level_val.unwrap_or(1.0) as i32;

    let list_name = format!("DropDownList{}", level);
    let list_val = get_global(state, &list_name);
    let Some(list_id) = extract_frame_id(state, list_val) else {
        return Ok(0);
    };
    let new_index = increment_list_button_count(state, list_id);

    let btn_name = format!("DropDownList{}Button{}", level, new_index);
    let btn_id = find_or_create_dropdown_button(state, list_id, &btn_name, new_index)?;

    copy_info_to_button_fields(state, btn_id, info);
    apply_button_text_from_info(state, btn_id, info)?;
    Ok(0)
}

fn find_or_create_dropdown_button(
    state: &mut LuaState,
    list_id: u64,
    btn_name: &str,
    index: i32,
) -> LuaResult<u64> {
    let btn_val = get_global(state, btn_name);
    if let Some(btn_id) = extract_frame_id(state, btn_val) {
        return Ok(btn_id);
    }

    let btn_id = super::create_frame_instance(
        state,
        crate::widget::WidgetType::Button,
        "Button",
        Some(btn_name.to_string()),
        Some(list_id),
        true,
        Some(index),
    )?;
    super::apply_runtime_template_chain(state, btn_id, Some("UIDropDownMenuButtonTemplate"), true)?;
    super::dropdown_children::ensure_dropdown_button_children(state, btn_id, btn_name)?;
    set_global_num(state, "UIDROPDOWNMENU_MAXBUTTONS", index as f64);
    Ok(btn_id)
}

// ---------------------------------------------------------------------------
// Registration
// ---------------------------------------------------------------------------

pub fn register_dropdown_mutators(lua: &mut rilua::Lua) -> LuaResult<()> {
    register_dropdown_basics(lua)?;
    register_dropdown_enable_nav(lua)
}

fn register_dropdown_basics(lua: &mut rilua::Lua) -> LuaResult<()> {
    LuaApiMut::register_function(
        lua,
        "UIDropDownMenu_CreateInfo",
        ui_dropdown_menu_create_info,
    )?;
    LuaApiMut::register_function(
        lua,
        "UIDropDownMenu_Initialize",
        ui_dropdown_menu_initialize,
    )?;
    LuaApiMut::register_function(lua, "UIDropDownMenu_AddButton", ui_dropdown_menu_add_button)?;
    LuaApiMut::register_function(lua, "UIDropDownMenu_SetWidth", ui_dropdown_menu_set_width)?;
    LuaApiMut::register_function(lua, "UIDropDownMenu_SetText", ui_dropdown_menu_set_text)?;
    LuaApiMut::register_function(lua, "UIDropDownMenu_GetText", ui_dropdown_menu_get_text)?;
    Ok(())
}
