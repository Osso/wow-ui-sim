//! FontString creation from XML definitions.

use super::error::LoadError;
use super::helpers::{
    escape_lua_string, generate_scripts_code_for_target, get_size_values, lua_table_field_ref,
    resolve_child_name, resolve_lua_escapes,
};
use super::xml_lua_args::{XmlLuaArgs, anonymous_regions_suppressed};
use crate::lua_api::LoaderEnv;
use crate::xml::{FontStringXml, get_font_string_template};
use rilua::Val;
use std::collections::HashSet;

/// Resolve a text key through the global strings table.
pub(super) fn resolve_fontstring_text(text_key: Option<&str>) -> Option<String> {
    text_key.map(|key| {
        crate::global_strings::get_global_string(key)
            .map(|s| resolve_lua_escapes(s).into_owned())
            .unwrap_or_else(|| key.to_string())
    })
}

/// Generate Lua code for fontstring visual properties (justification, color, size, wrapping).
fn generate_fontstring_visual_code(fs: &crate::xml::FontStringXml) -> String {
    let mut code = String::new();
    generate_fontstring_justify_color(&mut code, fs);
    generate_fontstring_size(&mut code, fs);
    generate_fontstring_flags(&mut code, fs);
    code
}

fn generate_fontstring_justify_color(code: &mut String, fs: &crate::xml::FontStringXml) {
    if let Some(justify_h) = &fs.justify_h {
        code.push_str(&format!(
            "\n        fs:SetJustifyH(\"{}\")\n        ",
            justify_h
        ));
    }
    if let Some(justify_v) = &fs.justify_v {
        code.push_str(&format!(
            "\n        fs:SetJustifyV(\"{}\")\n        ",
            justify_v
        ));
    }
    if let Some(color) = &fs.color {
        if let Some(named) = &color.color {
            // <Color color="NORMAL_FONT_COLOR"/>: a colour object global.
            code.push_str(&format!(
                "\n        do local c = _G[\"{named}\"]; if c and c.GetRGBA then fs:SetTextColor(c:GetRGBA()) end end\n        "
            ));
        } else {
            code.push_str(&format!(
                "\n        fs:SetTextColor({}, {}, {}, {})\n        ",
                color.r.unwrap_or(1.0),
                color.g.unwrap_or(1.0),
                color.b.unwrap_or(1.0),
                color.a.unwrap_or(1.0)
            ));
        }
    }
}

fn generate_fontstring_size(code: &mut String, fs: &crate::xml::FontStringXml) {
    if let Some(size) = fs.size.last() {
        let (x, y) = get_size_values(size);
        match (x, y) {
            (Some(x), Some(y)) => {
                code.push_str(&format!("\n        fs:SetSize({}, {})\n        ", x, y))
            }
            (Some(x), None) => code.push_str(&format!("\n        fs:SetWidth({})\n        ", x)),
            (None, Some(y)) => code.push_str(&format!("\n        fs:SetHeight({})\n        ", y)),
            _ => {}
        }
    }
    if let Some(h) = fs.font_height.as_ref().and_then(|fh| fh.value()) {
        code.push_str(&format!(
            "\n        do local f,_,fl = fs:GetFont(); if f then fs:SetFont(f, {h}, fl) end end\n        "
        ));
    }
}

fn generate_fontstring_flags(code: &mut String, fs: &crate::xml::FontStringXml) {
    #[cfg(feature = "retail-12-0-5")]
    if let Some(enabled) = fs.smooth_scaling {
        code.push_str(&format!(
            "\n        fs:SetSmoothScaling({enabled})\n        "
        ));
    }
    if fs.word_wrap == Some(false) {
        code.push_str("\n        fs:SetWordWrap(false)\n        ");
    }
    if let Some(max_lines) = fs.max_lines
        && max_lines > 0
    {
        code.push_str(&format!(
            "\n        fs:SetMaxLines({})\n        ",
            max_lines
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
pub(super) fn sync_fontstring_text_to_rust(env: &LoaderEnv<'_>, fs_name: &str, text: &str) {
    let state = env.state();
    let mut state_ref = state.borrow_mut();
    if let Some(frame_id) = state_ref.widgets.get_id_by_name(fs_name)
        && let Some(frame) = state_ref.widgets.get_mut_visual(frame_id)
    {
        frame.text_stripped = Some(crate::render::strip_wow_markup(text));
        frame.text = Some(text.to_string());
    }
}

pub(super) fn sync_fontstring_text_by_id(env: &LoaderEnv<'_>, frame_id: u64, text: &str) {
    let state = env.state();
    let mut state_ref = state.borrow_mut();
    if let Some(frame) = state_ref.widgets.get_mut_visual(frame_id) {
        frame.text_stripped = Some(crate::render::strip_wow_markup(text));
        frame.text = Some(text.to_string());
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
        args.bind_name_or_nil(fs_name),
        escape_lua_string(draw_layer),
        if inherits.is_empty() {
            "nil".to_string()
        } else {
            format!("\"{}\"", escape_lua_string(inherits))
        }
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

    let mut code = String::new();
    for mixin in mixins {
        code.push_str(&format!(
            "\n        if {mixin} then Mixin(fs, {mixin}) end\n        "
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
    append_fontstring_text_code(&mut code, resolved_text);
    code.push_str(&generate_fontstring_visual_code(fontstring));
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
    match fontstring.justify_h.as_deref() {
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
        code.push_str(&super::helpers::apply_script_handlers(
            "fs",
            &[("OnLoad", Some(handler))],
        ));
    }
    !handlers.is_empty()
}

#[cfg(feature = "client-wowforever")]
fn collect_fontstring_onload(
    inherits: Option<&str>,
    seen: &mut std::collections::HashSet<String>,
    handlers: &mut Vec<crate::xml::ScriptBodyXml>,
) {
    for name in inherits.unwrap_or_default().split(',').map(str::trim) {
        if !seen.insert(name.to_owned()) {
            continue;
        }
        let Some(template) = crate::xml::get_font_string_template(name) else {
            continue;
        };
        collect_fontstring_onload(template.inherits.as_deref(), seen, handlers);
        if let Some(handler) = template
            .scripts
            .and_then(|mut scripts| scripts.on_load.pop())
        {
            handlers.push(handler);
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
    build_fontstring_lua_staged(
        &FontstringBuild {
            fontstring,
            parent_ref_name,
            subst_parent_name,
            draw_layer,
            sub_level,
            fs_name,
            resolved_text,
            new_index: None,
        },
        args,
    )
}

pub(super) struct FontstringBuild<'a> {
    pub fontstring: &'a crate::xml::FontStringXml,
    pub parent_ref_name: &'a str,
    pub subst_parent_name: &'a str,
    pub draw_layer: &'a str,
    pub sub_level: i32,
    pub fs_name: Option<&'a str>,
    pub resolved_text: &'a Option<String>,
    pub new_index: Option<usize>,
}

pub(super) fn build_fontstring_lua_staged(
    build: &FontstringBuild<'_>,
    args: &mut XmlLuaArgs,
) -> String {
    let mut code = build_fontstring_create_code(
        build.fontstring,
        build.parent_ref_name,
        build.draw_layer,
        build.sub_level,
        build.fs_name,
        args,
    );
    code.push_str(&generate_fontstring_mixin_code(build.fontstring));
    code.push_str(&build_fontstring_extra_code(
        build.fontstring,
        build.subst_parent_name,
        build.resolved_text,
        args,
    ));
    append_fontstring_stage(&mut code, build.new_index);
    code
}

fn append_fontstring_stage(code: &mut String, new_index: Option<usize>) {
    if let Some(index) = new_index {
        code.push_str(&format!(
            "\n        __anonymous_xml_regions[{index}] = fs\n        "
        ));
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
    let input = DirectFontstringInput {
        fontstring,
        parent_name,
        parent_ref_name,
        draw_layer,
        sub_level,
    };
    create_direct_fontstring(env, &input)
}

struct DirectFontstringInput<'a> {
    fontstring: &'a crate::xml::FontStringXml,
    parent_name: &'a str,
    parent_ref_name: &'a str,
    draw_layer: &'a str,
    sub_level: i32,
}

fn create_direct_fontstring(
    env: &LoaderEnv<'_>,
    input: &DirectFontstringInput<'_>,
) -> Result<(), LoadError> {
    let fontstring = input.fontstring;
    let prepared = prepare_direct_fontstring(input);
    if prepared.suppress {
        return create_suppressed_fontstring(
            env,
            fontstring,
            input.parent_name,
            &prepared.lua_code,
            &prepared.args.values,
            &prepared.resolved_text,
        );
    }
    finish_named_fontstring(
        env,
        fontstring,
        input.parent_name,
        &prepared.lua_code,
        &prepared.args.values,
        &prepared.fs_name,
        &prepared.resolved_text,
    )
}

struct PreparedDirectFontstring {
    fs_name: String,
    resolved_text: Option<String>,
    suppress: bool,
    lua_code: String,
    args: XmlLuaArgs,
}

fn prepare_direct_fontstring(input: &DirectFontstringInput<'_>) -> PreparedDirectFontstring {
    let fontstring = input.fontstring;
    let fs_name = resolve_child_name(fontstring.name.as_deref(), input.parent_name, "__fs_");
    let resolved_text = resolve_fontstring_text(fontstring.text.as_deref());
    let suppress = fontstring.name.is_none() && anonymous_regions_suppressed();
    let mut args = XmlLuaArgs::default();
    let lua_code = direct_fontstring_code(
        fontstring,
        input.parent_ref_name,
        input.parent_name,
        input.draw_layer,
        input.sub_level,
        &fs_name,
        suppress,
        &resolved_text,
        &mut args,
    );
    PreparedDirectFontstring {
        fs_name,
        resolved_text,
        suppress,
        lua_code,
        args,
    }
}

fn finish_named_fontstring(
    env: &LoaderEnv<'_>,
    fontstring: &crate::xml::FontStringXml,
    parent_name: &str,
    lua_code: &str,
    args: &[crate::lua_api::loader_env::GeneratedChunkArg],
    fs_name: &str,
    resolved_text: &Option<String>,
) -> Result<(), LoadError> {
    exec_named_fontstring(
        env,
        lua_code,
        args,
        fs_name,
        parent_name,
        fontstring.parent_key.as_deref(),
    )?;
    sync_fontstring_child_to_rilua(env, parent_name, fs_name, fontstring.parent_key.as_deref())?;
    if let Some(text) = resolved_text {
        sync_fontstring_text_to_rust(env, fs_name, text);
    }
    Ok(())
}

fn direct_fontstring_code(
    fontstring: &crate::xml::FontStringXml,
    parent_ref_name: &str,
    parent_name: &str,
    draw_layer: &str,
    sub_level: i32,
    fs_name: &str,
    suppress: bool,
    resolved_text: &Option<String>,
    args: &mut XmlLuaArgs,
) -> String {
    let create_name = if suppress { None } else { Some(fs_name) };
    let new_index = suppress.then_some(1);
    let build = FontstringBuild {
        fontstring,
        parent_ref_name,
        subst_parent_name: parent_name,
        draw_layer,
        sub_level,
        fs_name: create_name,
        resolved_text,
        new_index,
    };
    let code = build_fontstring_lua_staged(&build, args);
    if suppress {
        format!("local __anonymous_xml_regions = {{}}\n{code}\nreturn __anonymous_xml_regions")
    } else {
        code
    }
}

fn exec_named_fontstring(
    env: &LoaderEnv<'_>,
    code: &str,
    args: &[crate::lua_api::loader_env::GeneratedChunkArg],
    fs_name: &str,
    parent_name: &str,
    _parent_key: Option<&str>,
) -> Result<(), LoadError> {
    env.exec_with_args(code, args).map_err(|e| {
        LoadError::Lua(format!(
            "Failed to create fontstring {} on {}: {}",
            fs_name, parent_name, e
        ))
    })
}

fn create_suppressed_fontstring(
    env: &LoaderEnv<'_>,
    fontstring: &crate::xml::FontStringXml,
    parent_name: &str,
    lua_code: &str,
    args: &[crate::lua_api::loader_env::GeneratedChunkArg],
    resolved_text: &Option<String>,
) -> Result<(), LoadError> {
    let created_id = exec_fontstring_created(env, lua_code, args, parent_name)?;
    sync_fontstring_child_by_id(
        env,
        parent_name,
        created_id,
        fontstring.parent_key.as_deref(),
    )?;
    if let Some(text) = resolved_text {
        sync_fontstring_text_by_id(env, created_id, text);
    }
    Ok(())
}

fn exec_fontstring_created(
    env: &LoaderEnv<'_>,
    code: &str,
    args: &[crate::lua_api::loader_env::GeneratedChunkArg],
    parent_name: &str,
) -> Result<u64, LoadError> {
    let results = env.exec_generated_with_args(code, args).map_err(|e| {
        LoadError::Lua(format!(
            "Failed to create fontstring on {}: {}",
            parent_name, e
        ))
    })?;
    let staged = results
        .iter()
        .rev()
        .find(|value| matches!(value, Val::Table(_)));
    let Some(&staged) = staged else {
        return Err(LoadError::Lua(format!(
            "fontstring on {} returned no handle",
            parent_name
        )));
    };
    env.with_state(|state| extract_staged_child_id(state, staged, parent_name))
}

fn extract_staged_child_id(
    state: &mut rilua::vm::state::LuaState,
    staged: Val,
    parent_name: &str,
) -> Result<u64, LoadError> {
    let Val::Table(table_ref) = staged else {
        return Err(LoadError::Lua(format!(
            "fontstring on {} returned a non-frame handle",
            parent_name
        )));
    };
    let handle = state
        .gc
        .tables
        .get(table_ref)
        .map(|table| table.get_int(1))
        .unwrap_or(Val::Nil);
    crate::lua_api::methods::extract_frame_id(state, handle).ok_or_else(|| {
        LoadError::Lua(format!(
            "fontstring on {} returned a non-frame handle",
            parent_name
        ))
    })
}

fn sync_fontstring_child_by_id(
    env: &LoaderEnv<'_>,
    parent_name: &str,
    child_id: u64,
    parent_key: Option<&str>,
) -> Result<(), LoadError> {
    let Some(parent_key) = parent_key else {
        return Ok(());
    };
    let Some(parent_id) = env.state().borrow().widgets.get_id_by_name(parent_name) else {
        return Ok(());
    };
    env.with_state(|state| {
        crate::lua_api::globals::template::assign_parent_key(state, parent_id, parent_key, child_id)
            .map_err(|e| crate::Error::Other(e.to_string()))
    })
    .map_err(|e| LoadError::Lua(e.to_string()))
}

fn sync_fontstring_child_to_rilua(
    env: &LoaderEnv<'_>,
    parent_name: &str,
    fs_name: &str,
    parent_key: Option<&str>,
) -> Result<(), LoadError> {
    let Some(parent_key) = parent_key else {
        return Ok(());
    };
    let (parent_id, child_id) = {
        let sim = env.state().borrow();
        let Some(parent_id) = sim.widgets.get_id_by_name(parent_name) else {
            return Ok(());
        };
        let Some(child_id) = sim.widgets.get_id_by_name(fs_name) else {
            return Ok(());
        };
        (parent_id, child_id)
    };
    env.with_state(|state| {
        crate::lua_api::globals::template::assign_parent_key(state, parent_id, parent_key, child_id)
            .map_err(|e| crate::Error::Other(e.to_string()))
    })
    .map_err(|e| LoadError::Lua(e.to_string()))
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
