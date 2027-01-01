use super::xml_lua_args::XmlLuaArgs;
pub(crate) use sim_base::loader::xml_frame_codegen::append_xml_attributes_code;
use sim_loading::loader::xml_frame_codegen::append_own_data_code;
use sim_loading::loader::xml_frame_codegen::append_parent_key_code;
use sim_loading::loader::xml_frame_codegen::append_scripts_code;
use sim_loading::loader::xml_frame_codegen::append_strata_code;
use sim_loading::loader::xml_frame_codegen::build_own_data_initializer;
pub(super) use sim_loading::loader::xml_frame_codegen::generate_key_values_code;
use sim_loading::loader::xml_frame_codegen::is_engine_root_frame;
use sim_loading::loader::xml_frame_codegen::keeps_implicit_parent;

/// Build the complete Lua code string for creating a frame from XML.
pub(super) fn build_frame_lua_code(
    widget_type: &str,
    name: &str,
    explicit_parent: Option<&str>,
    inherits: &str,
    frame: &crate::xml::FrameXml,
    parent_ref_expr: &str,
    args: &mut XmlLuaArgs,
) -> String {
    let mut lua_code = build_create_frame_code(
        widget_type,
        name,
        explicit_parent,
        inherits,
        frame,
        parent_ref_expr,
        args,
    );
    if explicit_parent.is_some() || keeps_implicit_parent(frame, inherits) {
        append_parent_key_code(&mut lua_code, frame, inherits, parent_ref_expr);
    }
    if is_engine_root_frame(name) {
        append_own_data_code(&mut lua_code, frame);
    }
    append_xml_attributes_code(&mut lua_code, frame, "SetAttributeNoHandler");
    append_strata_code(&mut lua_code, frame);
    append_scripts_code(&mut lua_code, frame);
    lua_code
}

/// Build the initial `CreateFrame(...)` Lua code.
fn build_create_frame_code(
    widget_type: &str,
    name: &str,
    parent: Option<&str>,
    inherits: &str,
    frame: &crate::xml::FrameXml,
    parent_ref_expr: &str,
    args: &mut XmlLuaArgs,
) -> String {
    if is_engine_root_frame(name) {
        return format!(
            "\n        local frame = {}\n        ",
            args.bind_frame_ref(name)
        );
    }
    let name = args.bind_region_name(super::helpers::xml_frame_name(frame, name));
    let inherits_arg =
        super::helpers::lua_name_argument((!inherits.is_empty()).then_some(inherits));
    let parent_arg = match parent {
        Some(_) => format!("{parent_ref_expr} or UIParent"),
        None if keeps_implicit_parent(frame, inherits) => "UIParent".to_owned(),
        None => "nil".to_owned(),
    };
    // The id goes to CreateFrame: OnLoad scripts of template children read it from their parent.
    let id_arg = frame
        .xml_id
        .map_or_else(|| "nil".to_owned(), |id| id.to_string());
    let initializer_arg = build_own_data_initializer(frame).unwrap_or_else(|| "nil".to_owned());
    format!(
        r#"
        local frame = CreateFrame("{widget_type}", {name}, {parent_arg}, {inherits_arg}, {id_arg}, {initializer_arg})
        "#,
    )
}
