use super::shared::opt_string;
use crate::lua_api::globals::create_frame::has_named_font_global;
use crate::lua_api::globals::font_strings_collection::fonts::{
    SHADOW_COLOR_KEYS, TEXT_COLOR_KEYS, font_fields,
};
use crate::lua_api::methods::frame_id_from_stack_reject_fully_locked_down;
use rilua::LuaResult;
use rilua::vm::state::LuaState;
pub(super) use sim_base::lua_api::frame::methods::button_anchor_hierarchy::font_strings::resolve_child_name;
use sim_frames::lua_api::frame::methods::button_anchor_hierarchy::font_strings::create_font_string_for_parent;
pub(crate) use sim_frames::lua_api::frame::methods::button_anchor_hierarchy::font_strings::create_font_string_for_xml;
use sim_frames::lua_api::frame::methods::button_anchor_hierarchy::font_strings::push_font_string;
use sim_frames::lua_api::frame::methods::button_anchor_hierarchy::font_strings::refuse_forbidden_parent;
use sim_frames::lua_api::frame::methods::button_anchor_hierarchy::font_strings::resolve_font_string_frame_template;

/// CreateFontString([name [, layer [, inherits]]]) -> fontstring
pub(super) fn create_font_string(state: &mut LuaState) -> LuaResult<u32> {
    let parent_id = frame_id_from_stack_reject_fully_locked_down(state, 1)?;
    refuse_forbidden_parent(state, parent_id)?;
    let inherits = opt_string(state, 4);
    let frame_template = resolve_font_string_frame_template(state, inherits.as_deref())?;
    let font_template = if frame_template.is_none() {
        inherits.as_deref()
    } else {
        None
    };
    // Clean-room 230 (VERIFIED): a Font object hides a font string template with
    // its name, so the content of the template does not load.
    let xml_template = font_template.filter(|name| !has_named_font_global(state, name));
    let child_id = create_font_string_for_parent(state, parent_id, font_template.into_iter())?;
    push_font_string(state, child_id)?;
    crate::lua_api::globals::create_frame::apply_runtime_template_chain(
        state,
        child_id,
        frame_template,
        true,
    )?;
    if let Some(name) = xml_template {
        crate::loader::region_template::apply_font_string_template(
            state, parent_id, child_id, name,
        )?;
    }
    Ok(1)
}
