//! FontString creation from XML definitions.

use super::error::LoadError;
use super::helpers::emit_region_parent_refs;
use super::helpers::escape_lua_string;
use super::helpers::region_scripts_code;
use super::helpers::resolve_lua_escapes;
use super::helpers::resolve_region_name;
use super::helpers_anim::animation_groups_code;
use super::xml_lua_args::XmlLuaArgs;
use crate::lua_api::LoaderEnv;
use crate::lua_api::globals::create_frame::has_named_font_global;
use crate::lua_api::methods::val_to_string;
use crate::xml::{FontStringXml, ParentLink, ResolvedFontString};
use rilua::LuaApiMut;
use sim_loading::loader::xml_fontstring::DEFAULT_FONTSTRING_POINT_LUA;
use sim_loading::loader::xml_fontstring::append_fontstring_alpha_visibility_code;
use sim_loading::loader::xml_fontstring::append_fontstring_font_code;
use sim_loading::loader::xml_fontstring::append_fontstring_text_code;
use sim_loading::loader::xml_fontstring::generate_fontstring_flags;
use sim_loading::loader::xml_fontstring::generate_fontstring_font;
use sim_loading::loader::xml_fontstring::generate_fontstring_justify_color;
use sim_loading::loader::xml_fontstring::generate_fontstring_line_style;
use sim_loading::loader::xml_fontstring::generate_fontstring_mixin_code;
use sim_loading::loader::xml_fontstring::generate_fontstring_size;

/// Resolve a text key through the global strings.
///
/// The Lua value comes first: stock Lua and addons set strings that the client table does not have
/// (`RANGE_INDICATOR` of `ActionButton.lua`), and Wrath sets all of them in `GlobalStrings.lua`.
pub(super) fn resolve_fontstring_text(
    env: &LoaderEnv<'_>,
    text_key: Option<&str>,
) -> Option<String> {
    let key = text_key?;
    let text = lua_string(env, key).or_else(|| {
        crate::global_strings::get_global_string(key).map(|s| resolve_lua_escapes(s).into_owned())
    });
    Some(text.unwrap_or_else(|| key.to_string()))
}

fn lua_string(env: &LoaderEnv<'_>, key: &str) -> Option<String> {
    env.with_state(|state| {
        let value = LuaApiMut::get_global_val(state, key);
        let text = matches!(value, rilua::Val::Str(_)).then(|| val_to_string(state, value));
        text.flatten().ok_or(())
    })
    .ok()
}

/// Generate Lua code for fontstring visual properties (justification, color, size, wrapping).
fn generate_fontstring_visual_code(
    fs: &crate::xml::FontStringXml,
    args: &mut XmlLuaArgs,
) -> String {
    let mut code = String::new();
    generate_fontstring_justify_color(&mut code, fs);
    generate_fontstring_size(&mut code, fs);
    generate_fontstring_font(&mut code, fs);
    generate_fontstring_flags(&mut code, fs);
    generate_fontstring_smooth_scaling(&mut code, fs, args);
    code
}

fn generate_fontstring_smooth_scaling(
    code: &mut String,
    fs: &crate::xml::FontStringXml,
    args: &mut XmlLuaArgs,
) {
    if let Some(enabled) = fs.smooth_scaling {
        let setter = args.bind_smooth_scaling_setter();
        code.push_str(&format!("\n        {setter}(fs, {enabled})\n        "));
    }
}

/// Resolve the templates of a FontString. A name that is a Font object hides a template.
pub(super) fn resolve_fontstring(env: &LoaderEnv<'_>, fs: &FontStringXml) -> ResolvedFontString {
    crate::xml::resolve_font_string_inheritance(fs, &mut |name| {
        env.with_state(|state| Ok::<_, ()>(has_named_font_global(state, name))) == Ok(true)
    })
}

/// Generate the CreateFontString call.
fn build_fontstring_create_code(
    fontstring: &crate::xml::FontStringXml,
    parent_ref_name: &str,
    draw_layer: &str,
    fs_name: Option<&str>,
    args: &mut XmlLuaArgs,
) -> String {
    let inherits = fontstring.inherits.as_deref().unwrap_or("");
    let create_font_string = args.bind_font_string_creator();
    format!(
        r#"
        local parent = {}
        local fs = {}(parent, {}, "{}", {})
        "#,
        args.bind_frame_ref(parent_ref_name),
        create_font_string,
        args.bind_region_name(fs_name),
        escape_lua_string(draw_layer),
        super::helpers::lua_name_argument((!inherits.is_empty()).then_some(inherits))
    )
}

/// The content of a font string after its creation, in the order of the client (clean-room answer
/// 477). The chunk must hold the region in `fs` and its parent in `parent`.
pub(super) fn fontstring_body_code(
    resolved: &ResolvedFontString,
    parent_name: &str,
    resolved_text: &Option<String>,
    args: &mut XmlLuaArgs,
) -> String {
    let fontstring = &resolved.element;
    let mut code = args.with_helpers(generate_fontstring_mixin_code(resolved));
    let key_values = fontstring.key_values.as_ref();
    let key_values = super::xml_frame_codegen::generate_key_values_code(key_values, "fs");
    code.push_str(&args.with_helpers(key_values));
    append_fontstring_font_code(&mut code, fontstring);
    // Before the text: the first measurement uses the indent.
    generate_fontstring_line_style(&mut code, fontstring);
    append_fontstring_text_code(&mut code, resolved_text);
    append_fontstring_byte_limit_code(&mut code, fontstring, args);
    code.push_str(&generate_fontstring_visual_code(fontstring, args));
    code.push_str(&emit_region_parent_refs("fs", &resolved.parent_links));
    append_fontstring_anchor_code(&mut code, fontstring, parent_name, args);
    append_fontstring_alpha_visibility_code(&mut code, fontstring);
    let animations = fontstring.animations.iter().flat_map(|own| &own.animations);
    code.push_str(&args.with_helpers(animation_groups_code(animations, "fs")));
    code.push_str(&args.with_helpers(region_scripts_code("fs", &resolved.scripts)));
    code
}

/// After the text, as the client does: a new limit empties the text.
fn append_fontstring_byte_limit_code(
    code: &mut String,
    fontstring: &crate::xml::FontStringXml,
    args: &mut XmlLuaArgs,
) {
    if let Some(bytes) = fontstring.bytes {
        let setter = args.bind_text_byte_limit_setter();
        code.push_str(&format!("\n        {setter}(fs, {bytes})\n        "));
    }
}

fn append_fontstring_anchor_code(
    code: &mut String,
    fontstring: &crate::xml::FontStringXml,
    parent_name: &str,
    args: &mut XmlLuaArgs,
) {
    let fills_parent = fontstring.set_all_points == Some(true);
    if fills_parent {
        code.push_str("\n        fs:SetAllPoints(true)\n        ");
    }
    if let Some(anchors) = &fontstring.anchors {
        code.push_str(&args.anchor_code(anchors, "fs", parent_name));
    } else if !fills_parent {
        code.push_str(DEFAULT_FONTSTRING_POINT_LUA);
    }
}

/// Build the Lua code string that creates and configures a fontstring.
pub(super) fn build_fontstring_lua(
    fontstring: &ResolvedFontString,
    parent_ref_name: &str,
    subst_parent_name: &str,
    draw_layer: &str,
    fs_name: Option<&str>,
    resolved_text: &Option<String>,
    args: &mut XmlLuaArgs,
) -> String {
    let mut code = build_fontstring_create_code(
        &fontstring.element,
        parent_ref_name,
        draw_layer,
        fs_name,
        args,
    );
    code.push_str(&fontstring_body_code(
        fontstring,
        subst_parent_name,
        resolved_text,
        args,
    ));
    code
}

/// Create a fontstring from XML definition.
pub fn create_fontstring_from_xml_with_ref(
    env: &LoaderEnv<'_>,
    fontstring: &crate::xml::FontStringXml,
    parent_name: &str,
    parent_ref_name: &str,
    draw_layer: &str,
) -> Result<(), LoadError> {
    if fontstring.is_virtual == Some(true) {
        return Ok(());
    }

    let name = resolve_region_name(fontstring.name.as_deref(), parent_name, "__fs_");
    let resolved = resolve_fontstring(env, fontstring);
    let text = resolve_fontstring_text(env, resolved.element.text.as_deref());
    let mut args = XmlLuaArgs::default();
    let mut code = build_fontstring_lua(
        &resolved,
        parent_ref_name,
        parent_name,
        draw_layer,
        name.as_deref(),
        &text,
        &mut args,
    );
    code.push_str("\nreturn fs");
    let owner = XmlLuaArgs::owner_id(env, parent_ref_name)?;
    let child_id = create_fontstring_handle(env, &code, &args, parent_name)?;
    sync_fontstring_child_to_rilua(env, owner, child_id, &resolved.parent_links)
}

fn create_fontstring_handle(
    env: &LoaderEnv<'_>,
    code: &str,
    args: &XmlLuaArgs,
    parent: &str,
) -> Result<u64, LoadError> {
    let results = env
        .exec_generated(code, &args.values, args.helper_locals())
        .map_err(|error| LoadError::Lua(format!("fontstring on {parent}: {error}")))?;
    env.with_state(|state| {
        results
            .first()
            .and_then(|&value| crate::lua_api::methods::native_frame_id_from_val(state, value))
            .ok_or_else(|| LoadError::Lua(format!("missing fontstring on {parent}")))
    })
}

fn sync_fontstring_child_to_rilua(
    env: &LoaderEnv<'_>,
    parent_id: u64,
    child_id: u64,
    links: &[ParentLink],
) -> Result<(), LoadError> {
    env.with_state(|state| {
        for key in links.iter().filter_map(|link| link.key.as_deref()) {
            crate::lua_api::globals::template::declare_parent_key(state, parent_id, key, child_id)
                .map_err(|error| LoadError::Lua(error.to_string()))?;
        }
        Ok(())
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lua_api::WowLuaEnv;
    use crate::xml::FontStringXml;

    #[test]
    fn xml_fontstring_text_resolves_global_string_key() {
        let env = WowLuaEnv::new().unwrap();
        env.exec(r#"CreateFrame("Frame", "TestFSParent", UIParent)"#)
            .unwrap();

        let fs = FontStringXml {
            name: Some("TestFSResolved".to_string()),
            text: Some("OKAY".to_string()),
            ..Default::default()
        };
        create_fontstring_from_xml_with_ref(
            &env.loader_env(),
            &fs,
            "TestFSParent",
            "TestFSParent",
            "ARTWORK",
        )
        .unwrap();

        let text: String = env.eval("return TestFSResolved:GetText()").unwrap();
        assert_eq!(text, "Okay");

        let state = env.state();
        let state_ref = state.borrow();
        let id = state_ref.widgets.get_id_by_name("TestFSResolved").unwrap();
        let frame = state_ref.widgets.get(id).unwrap();
        assert_eq!(frame.text.as_deref(), Some("Okay"));
    }

    #[test]
    fn xml_fontstring_text_reads_a_string_that_lua_sets() {
        let env = WowLuaEnv::new().unwrap();
        env.exec("TEST_FS_TITLE = 'Title of an addon'").unwrap();
        for (name, key, expected) in [
            ("TestFSLua", "TEST_FS_TITLE", "Title of an addon"),
            ("TestFSPlain", "TEST_FS_UNKNOWN", "TEST_FS_UNKNOWN"),
        ] {
            let fontstring = FontStringXml {
                name: Some(name.into()),
                text: Some(key.into()),
                ..Default::default()
            };
            create_fontstring_from_xml_with_ref(
                &env.loader_env(),
                &fontstring,
                "UIParent",
                "UIParent",
                "ARTWORK",
            )
            .unwrap();
            let text: String = env.eval(&format!("return {name}:GetText()")).unwrap();
            assert_eq!(text, expected);
        }
    }

    #[test]
    fn xml_fontstring_direct_creation_preserves_backslashes_in_names() {
        let env = WowLuaEnv::new().unwrap();
        let name = r#"Parent-|TInterface\AddOns\Addon\Icon:0|t.__fs_1"#;
        let fontstring = FontStringXml {
            name: Some(name.into()),
            ..Default::default()
        };
        create_fontstring_from_xml_with_ref(
            &env.loader_env(),
            &fontstring,
            "UIParent",
            "UIParent",
            "ARTWORK",
        )
        .unwrap();
        let actual: String = env
            .eval(r#"return _G["Parent-|TInterface\\AddOns\\Addon\\Icon:0|t.__fs_1"]:GetName()"#)
            .unwrap();
        assert_eq!(actual, name);
    }

    #[test]
    fn xml_fontstring_direct_mixin_applies_to_created_fontstring() {
        let env = WowLuaEnv::new().unwrap();
        env.exec(
            r#"
            CreateFrame("Frame", "TestFSMixinParent", UIParent)
            TestFontStringMixin = {}
            function TestFontStringMixin:Describe()
                return "mixed"
            end
            "#,
        )
        .unwrap();

        let fs = FontStringXml {
            name: Some("TestFSMixed".to_string()),
            mixin: Some("TestFontStringMixin".to_string()),
            ..Default::default()
        };
        create_fontstring_from_xml_with_ref(
            &env.loader_env(),
            &fs,
            "TestFSMixinParent",
            "TestFSMixinParent",
            "ARTWORK",
        )
        .unwrap();

        let result: String = env.eval("return TestFSMixed:Describe()").unwrap();
        assert_eq!(result, "mixed");
    }
}
