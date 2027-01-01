//! FontString creation from XML definitions.

use super::error::LoadError;
use super::helpers::{
    emit_region_parent_refs, escape_lua_string, get_size_values, region_mixin_code,
    region_scripts_code, resolve_lua_escapes, resolve_region_name,
};
use super::helpers_anim::animation_groups_code;
use super::xml_color::{lua_channels, lua_color_name};
use super::xml_file::shadow_override_lines;
use super::xml_lua_args::XmlLuaArgs;
use crate::lua_api::LoaderEnv;
use crate::lua_api::globals::create_frame::has_named_font_global;
use crate::lua_api::methods::val_to_string;
use crate::xml::{FontStringXml, ParentLink, ResolvedFontString};
use rilua::LuaApiMut;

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

fn generate_fontstring_justify_color(code: &mut String, fs: &crate::xml::FontStringXml) {
    if let Some(justify_h) = fs.xml_justify_h() {
        code.push_str(&format!(
            "\n        fs:SetJustifyH(\"{}\")\n        ",
            justify_h
        ));
    }
    if let Some(justify_v) = fs.xml_justify_v() {
        code.push_str(&format!(
            "\n        fs:SetJustifyV(\"{}\")\n        ",
            justify_v
        ));
    }
    if let Some(color) = &fs.color {
        if let Some(named) = lua_color_name(color) {
            code.push_str(&format!(
                "\n        do local c = _G[\"{named}\"]; if c and c.GetRGBA then fs:SetTextColor(c:GetRGBA()) end end\n        "
            ));
        } else {
            let channels = lua_channels(color, 1.0).join(", ");
            code.push_str(&format!("\n        fs:SetTextColor({channels})\n        "));
        }
    }
    if let Some(shadow) = &fs.shadow {
        code.push_str(&shadow_override_lines("fs", shadow));
    }
}

fn generate_fontstring_size(code: &mut String, fs: &crate::xml::FontStringXml) {
    // One size for each node of the font string, bases first.
    for size in &fs.size {
        let (x, y) = get_size_values(size);
        let x = x.filter(|value| *value > 0.0);
        let y = y.filter(|value| *value > 0.0);
        match (x, y) {
            (Some(x), Some(y)) => {
                code.push_str(&format!("\n        fs:SetSize({}, {})\n        ", x, y))
            }
            (Some(x), None) => code.push_str(&format!("\n        fs:SetWidth({})\n        ", x)),
            (None, Some(y)) => code.push_str(&format!("\n        fs:SetHeight({})\n        ", y)),
            _ => {}
        }
    }
}

/// Lua that replaces the height and the flags of the font of `object` by those
/// that `<FontHeight>`, `outline` and `monochrome` of `fs` name.
pub(super) fn font_override_code(object: &str, fs: &crate::xml::FontStringXml) -> Option<String> {
    let height = fs.font_height.as_ref().and_then(|fh| fh.value());
    let flags = fs.xml_font_flags();
    if height.is_none() && flags.is_none() {
        return None;
    }
    let height = height.map_or_else(|| "h".to_string(), |height| height.to_string());
    let flags = flags.map_or_else(|| "fl".to_string(), |flags| format!("\"{flags}\""));
    Some(format!(
        "do local f,h,fl = {object}:GetFont(); if f then {object}:SetFont(f, {height}, {flags}) end end"
    ))
}

fn generate_fontstring_font(code: &mut String, fs: &crate::xml::FontStringXml) {
    if let Some(line) = font_override_code("fs", fs) {
        code.push_str(&format!("\n        {line}\n        "));
    }
}

fn generate_fontstring_flags(code: &mut String, fs: &crate::xml::FontStringXml) {
    if crate::client_profile::HAS_FONT_STRING_SCALE_ANIMATION_MODE
        && let Some(mode) = fs.xml_scale_animation_mode()
    {
        code.push_str(&format!(
            "\n        fs:SetScaleAnimationMode({mode})\n        "
        ));
    }
    // Word wrap and lines also override what a virtual template set.
    if let Some(word_wrap) = fs.word_wrap {
        code.push_str(&format!("\n        fs:SetWordWrap({word_wrap})\n        "));
    }
    if let Some(non_space_wrap) = fs.non_space_wrap {
        code.push_str(&format!(
            "\n        fs:SetNonSpaceWrap({non_space_wrap})\n        "
        ));
    }
    if let Some(max_lines) = fs.max_lines {
        code.push_str(&format!("\n        fs:SetMaxLines({max_lines})\n        "));
    }
    code.push_str(&super::xml_texture::region_flags_code(
        "fs",
        fs.ignore_parent_alpha,
        fs.ignore_parent_scale,
        fs.collapses_layout,
        fs.round_layout_to_nearest_pixel,
    ));
}

fn generate_fontstring_line_style(code: &mut String, fs: &crate::xml::FontStringXml) {
    if let Some(spacing) = fs.spacing {
        code.push_str(&format!("\n        fs:SetSpacing({spacing})\n        "));
    }
    if let Some(indented) = fs.indented {
        code.push_str(&format!(
            "\n        fs:SetIndentedWordWrap({indented})\n        "
        ));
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

fn generate_fontstring_mixin_code(fontstring: &ResolvedFontString) -> String {
    let own = fontstring.element.mixin.as_deref().unwrap_or_default();
    let own = own.split(',').map(str::trim).filter(|name| {
        !name.is_empty() && !fontstring.template_mixins.iter().any(|mixin| mixin == name)
    });
    let mut code = String::new();
    for mixin in &fontstring.template_mixins {
        code.push_str(&region_mixin_code("fs", mixin, true));
    }
    for mixin in own {
        code.push_str(&region_mixin_code("fs", mixin, false));
    }
    code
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

fn append_fontstring_font_code(code: &mut String, fontstring: &crate::xml::FontStringXml) {
    if let Some(font) = &fontstring.font {
        code.push_str(&format!(
            "\n        fs:SetFontObject(\"{}\")\n        ",
            escape_lua_string(font)
        ));
    }
}

fn append_fontstring_text_code(code: &mut String, resolved_text: &Option<String>) {
    if let Some(text) = resolved_text {
        code.push_str(&format!(
            "\n        fs:SetText(\"{}\")\n        ",
            escape_lua_string(text)
        ));
    }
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

/// The justification can also come from a template or a Font object (clean-room 227 and 229).
const DEFAULT_FONTSTRING_POINT_LUA: &str = r#"
        do
            local __side = fs:GetJustifyH()
            if __side ~= "LEFT" and __side ~= "RIGHT" then __side = "CENTER" end
            fs:SetPoint(__side, parent, __side, 0, 0)
        end
        "#;

fn append_fontstring_alpha_visibility_code(
    code: &mut String,
    fontstring: &crate::xml::FontStringXml,
) {
    if let Some(a) = fontstring.alpha {
        code.push_str(&format!("\n        fs:SetAlpha({})\n        ", a));
    }
    if fontstring.hidden == Some(true) {
        code.push_str("\n        fs:Hide()\n        ");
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
