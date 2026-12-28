//! FontString creation from XML definitions.

use super::error::LoadError;
use super::helpers::{
    escape_lua_string, generate_scripts_code_for_target, get_size_values, lua_table_field_ref,
    resolve_lua_escapes, resolve_region_name,
};
use super::helpers_anim::generate_animation_group_code;
use super::xml_color::{lua_channels, lua_color_name};
use super::xml_file::shadow_override_lines;
use super::xml_lua_args::XmlLuaArgs;
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::LoaderEnv;
use crate::lua_api::methods::val_to_string;
use crate::xml::{FontStringXml, get_font_string_template};
use rilua::LuaApiMut;
use std::collections::HashSet;

/// Resolve a text key through the global strings.
///
/// Wrath sets its strings in FrameXML/GlobalStrings.lua. The simulator table has
/// strings of a later client, so the Lua value comes first there.
pub(super) fn resolve_fontstring_text(
    env: &LoaderEnv<'_>,
    text_key: Option<&str>,
) -> Option<String> {
    let key = text_key?;
    let text = client_string(env, key).or_else(|| {
        crate::global_strings::get_global_string(key).map(|s| resolve_lua_escapes(s).into_owned())
    });
    Some(text.unwrap_or_else(|| key.to_string()))
}

fn client_string(env: &LoaderEnv<'_>, key: &str) -> Option<String> {
    if ACTIVE != ClientProfile::Wrath {
        return None;
    }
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
    if let Some(size) = fs.size.last() {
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
    // Both values also override what a virtual template set.
    if let Some(word_wrap) = fs.word_wrap {
        code.push_str(&format!("\n        fs:SetWordWrap({word_wrap})\n        "));
    }
    if let Some(max_lines) = fs.max_lines {
        code.push_str(&format!("\n        fs:SetMaxLines({max_lines})\n        "));
    }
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

/// Generate Lua code for fontstring parent references (parentKey, parentArray).
fn generate_fontstring_parent_code(fs: &crate::xml::FontStringXml) -> String {
    let mut code = String::new();

    if let Some(key) = &fs.parent_key {
        let parent_field = lua_table_field_ref("parent", key);
        code.push_str(&format!("\n        {parent_field} = fs\n        "));
    }

    if let Some(parent_array) = resolve_parent_array(fs, &mut HashSet::new()) {
        let array_ref = lua_table_field_ref("parent", &parent_array);
        code.push_str(&format!(
            "\n        {array_ref} = {array_ref} or {{}}\n        \
             table.insert({array_ref}, fs)\n        ",
        ));
    }

    code
}

/// A FontString instance overrides its template's parentArray when supplied.
fn resolve_parent_array(fs: &FontStringXml, visited: &mut HashSet<String>) -> Option<String> {
    if let Some(array) = &fs.parent_array {
        return Some(array.clone());
    }
    let inherits = fs.inherits.as_deref()?;
    inherits.rsplit(',').map(str::trim).find_map(|name| {
        if !visited.insert(name.to_owned()) {
            return None;
        }
        let template = get_font_string_template(name)?;
        resolve_parent_array(&template, visited)
    })
}

/// Sync fontstring text directly in Rust widget state.
/// Height/width auto-sizing is handled by the Lua SetText path.
pub(super) fn sync_fontstring_text_to_rust(env: &LoaderEnv<'_>, frame_id: u64, text: &str) {
    let state = env.state();
    let mut state_ref = state.borrow_mut();
    if let Some(frame) = state_ref.widgets.get_mut_visual(frame_id) {
        if frame.text_byte_limit != 0 {
            // `SetText` and the limit already made the final text.
            return;
        }
        let text = crate::render::choose_plural_words(text).into_owned();
        frame.text_stripped = Some(crate::render::strip_wow_markup(&text));
        frame.text = Some(text);
    }
}

/// Generate the CreateFontString call and draw layer setup.
fn build_fontstring_create_code(
    fontstring: &crate::xml::FontStringXml,
    parent_ref_name: &str,
    draw_layer: &str,
    sub_level: i32,
    fs_name: Option<&str>,
    args: &mut XmlLuaArgs,
) -> String {
    let inherits = fontstring.inherits.as_deref().unwrap_or("");
    let create_font_string = args.bind_font_string_creator();
    let mut code = format!(
        r#"
        local parent = {}
        local fs = {}(parent, {}, "{}", {})
        "#,
        args.bind_frame_ref(parent_ref_name),
        create_font_string,
        args.bind_region_name(fs_name),
        escape_lua_string(draw_layer),
        super::helpers::lua_name_argument((!inherits.is_empty()).then_some(inherits))
    );
    if sub_level != 0 {
        code.push_str(&format!(
            "\n        fs:SetDrawLayer(\"{}\", {})\n        ",
            draw_layer, sub_level
        ));
    }
    code
}

fn generate_fontstring_mixin_code(fontstring: &crate::xml::FontStringXml) -> String {
    let mixins = crate::xml::collect_font_string_mixins(
        fontstring.inherits.as_deref(),
        fontstring.mixin.as_deref(),
    );
    if mixins.is_empty() {
        return String::new();
    }

    let inherited = crate::xml::collect_font_string_mixins(fontstring.inherits.as_deref(), None);
    let mut code = String::new();
    for mixin in mixins {
        let from_template = inherited.contains(&mixin);
        code.push_str(&super::helpers::region_mixin_code(
            "fs",
            &mixin,
            from_template,
        ));
    }
    code
}

/// Generate Lua code for fontstring text, anchors, alpha, and visibility.
fn build_fontstring_extra_code(
    fontstring: &crate::xml::FontStringXml,
    parent_name: &str,
    resolved_text: &Option<String>,
    args: &mut XmlLuaArgs,
) -> String {
    let mut code = String::new();
    append_fontstring_font_code(&mut code, fontstring);
    // Before the text: the first measurement uses the indent.
    generate_fontstring_line_style(&mut code, fontstring);
    append_fontstring_text_code(&mut code, resolved_text);
    append_fontstring_byte_limit_code(&mut code, fontstring, args);
    code.push_str(&generate_fontstring_visual_code(fontstring, args));
    code.push_str(&generate_fontstring_parent_code(fontstring));
    append_fontstring_anchor_code(&mut code, fontstring, parent_name, args);
    append_fontstring_key_values_code(&mut code, fontstring);
    append_fontstring_scripts_code(&mut code, fontstring);
    append_fontstring_alpha_visibility_code(&mut code, fontstring);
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
    if let Some(anchors) = &fontstring.anchors {
        code.push_str(&args.anchor_code(anchors, "fs", parent_name));
    } else if fontstring.set_all_points == Some(true) {
        code.push_str("\n        fs:SetAllPoints(true)\n        ");
    } else {
        let default_point = default_fontstring_anchor_point(fontstring);
        code.push_str(&format!(
            "\n        fs:SetPoint(\"{default_point}\", parent, \"{default_point}\", 0, 0)\n        "
        ));
    }
}

fn default_fontstring_anchor_point(fontstring: &crate::xml::FontStringXml) -> &str {
    match fontstring.xml_justify_h() {
        Some("LEFT") => "LEFT",
        Some("RIGHT") => "RIGHT",
        _ => "CENTER",
    }
}

fn append_fontstring_key_values_code(code: &mut String, fontstring: &crate::xml::FontStringXml) {
    code.push_str(&super::xml_frame_codegen::generate_key_values_code(
        fontstring.key_values.as_ref(),
        "fs",
    ));
}

fn append_fontstring_scripts_code(code: &mut String, fontstring: &crate::xml::FontStringXml) {
    #[cfg(feature = "client-wowforever")]
    let inherited_load = append_inherited_fontstring_onload(code, fontstring.inherits.as_deref());
    #[cfg(not(feature = "client-wowforever"))]
    let inherited_load = false;
    let direct_load = if let Some(scripts) = &fontstring.scripts {
        code.push_str(&generate_scripts_code_for_target("fs", scripts));
        fontstring_onload_should_fire_immediately(scripts)
    } else {
        false
    };
    if direct_load || inherited_load {
        code.push_str(IMMEDIATE_FONTSTRING_ONLOAD_LUA);
    }
}

#[cfg(feature = "client-wowforever")]
fn append_inherited_fontstring_onload(code: &mut String, inherits: Option<&str>) -> bool {
    let mut seen = std::collections::HashSet::new();
    let mut handlers = Vec::new();
    collect_fontstring_onload(inherits, &mut seen, &mut handlers);
    for handler in &handlers {
        code.push_str(&super::helpers::generate_scripts_code_for_target(
            "fs", handler,
        ));
    }
    !handlers.is_empty()
}

#[cfg(feature = "client-wowforever")]
fn collect_fontstring_onload(
    inherits: Option<&str>,
    seen: &mut std::collections::HashSet<String>,
    handlers: &mut Vec<crate::xml::ScriptsXml>,
) {
    for name in inherits.unwrap_or_default().split(',').map(str::trim) {
        if !seen.insert(name.to_owned()) {
            continue;
        }
        let Some(template) = crate::xml::get_font_string_template(name) else {
            continue;
        };
        collect_fontstring_onload(template.inherits.as_deref(), seen, handlers);
        if let Some(scripts) = template
            .scripts
            .filter(|scripts| !scripts.on_load.is_empty())
        {
            handlers.push(scripts.handler_scripts("OnLoad"));
        }
    }
}

const IMMEDIATE_FONTSTRING_ONLOAD_LUA: &str = r#"
        do
            local __onload = fs:GetScript("OnLoad")
            if __onload then
                local __ok, __err = pcall(__onload, fs)
                if not __ok then
                    local __report = GetGlobalEnvironment().debug.getregistry()["__report_script_error"]
                    if __report then
                        local __name = fs.GetName and fs:GetName() or "?"
                        __report("[OnLoad] " .. tostring(__name) .. ": " .. tostring(__err))
                    else
                        error(__err)
                    end
                end
            end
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

fn fontstring_onload_should_fire_immediately(scripts: &crate::xml::ScriptsXml) -> bool {
    let Some(script) = scripts.on_load.last() else {
        return false;
    };

    let has_function = script
        .function
        .as_ref()
        .is_some_and(|name| !name.is_empty());
    let has_inline_body = script
        .body
        .as_ref()
        .is_some_and(|body| !body.trim().is_empty());
    has_function || has_inline_body
}

/// Build the Lua code string that creates and configures a fontstring.
pub(super) fn build_fontstring_lua(
    fontstring: &crate::xml::FontStringXml,
    parent_ref_name: &str,
    subst_parent_name: &str,
    draw_layer: &str,
    sub_level: i32,
    fs_name: Option<&str>,
    resolved_text: &Option<String>,
    args: &mut XmlLuaArgs,
) -> String {
    let mut code = build_fontstring_create_code(
        fontstring,
        parent_ref_name,
        draw_layer,
        sub_level,
        fs_name,
        args,
    );
    code.push_str(&generate_fontstring_mixin_code(fontstring));
    code.push_str(&build_fontstring_extra_code(
        fontstring,
        subst_parent_name,
        resolved_text,
        args,
    ));
    append_fontstring_animations_code(&mut code, fontstring);
    code
}

fn append_fontstring_animations_code(code: &mut String, fontstring: &FontStringXml) {
    let Some(animations) = &fontstring.animations else {
        return;
    };
    for group in &animations.animations {
        match (group.is_virtual, &group.name) {
            (Some(true), Some(name)) => {
                crate::xml::register_anim_group_template(name, group.clone());
            }
            (Some(true), None) => {}
            _ => code.push_str(&generate_animation_group_code(group, "fs")),
        }
    }
}

/// Create a fontstring from XML definition.
pub fn create_fontstring_from_xml_with_ref(
    env: &LoaderEnv<'_>,
    fontstring: &crate::xml::FontStringXml,
    parent_name: &str,
    parent_ref_name: &str,
    draw_layer: &str,
    sub_level: i32,
) -> Result<(), LoadError> {
    if fontstring.is_virtual == Some(true) {
        return Ok(());
    }

    let name = resolve_region_name(fontstring.name.as_deref(), parent_name, "__fs_");
    let text = resolve_fontstring_text(env, fontstring.text.as_deref());
    let mut args = XmlLuaArgs::default();
    let mut code = build_fontstring_lua(
        fontstring,
        parent_ref_name,
        parent_name,
        draw_layer,
        sub_level,
        name.as_deref(),
        &text,
        &mut args,
    );
    code.push_str("\nreturn fs");
    let owner = XmlLuaArgs::owner_id(env, parent_ref_name)?;
    let child_id = create_fontstring_handle(env, &code, &args, parent_name)?;
    sync_fontstring_child_to_rilua(env, owner, child_id, fontstring, text.as_deref())
}

fn create_fontstring_handle(
    env: &LoaderEnv<'_>,
    code: &str,
    args: &XmlLuaArgs,
    parent: &str,
) -> Result<u64, LoadError> {
    let results = env
        .exec_generated(code, &args.values)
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
    fontstring: &FontStringXml,
    text: Option<&str>,
) -> Result<(), LoadError> {
    if let Some(text) = text {
        sync_fontstring_text_to_rust(env, child_id, text);
    }
    let Some(key) = fontstring.parent_key.as_deref() else {
        return Ok(());
    };
    env.with_state(|state| {
        crate::lua_api::globals::template::declare_parent_key(state, parent_id, key, child_id)
            .map_err(|error| LoadError::Lua(error.to_string()))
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
            text: Some("ADDON_FORCE_LOAD".to_string()),
            ..Default::default()
        };
        create_fontstring_from_xml_with_ref(
            &env.loader_env(),
            &fs,
            "TestFSParent",
            "TestFSParent",
            "ARTWORK",
            0,
        )
        .unwrap();

        let text: String = env.eval("return TestFSResolved:GetText()").unwrap();
        assert_eq!(text, "Load out of date AddOns");

        let state = env.state();
        let state_ref = state.borrow();
        let id = state_ref.widgets.get_id_by_name("TestFSResolved").unwrap();
        let frame = state_ref.widgets.get(id).unwrap();
        assert_eq!(frame.text.as_deref(), Some("Load out of date AddOns"));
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
            0,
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
            0,
        )
        .unwrap();

        let result: String = env.eval("return TestFSMixed:Describe()").unwrap();
        assert_eq!(result, "mixed");
    }
}
