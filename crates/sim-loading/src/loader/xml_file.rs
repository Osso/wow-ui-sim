use crate::widget::ForbiddenCreation;
use crate::xml::FrameXml;
use crate::xml::XmlElement;
use rilua::Val;
use rilua::vm::table::Table;
use std::path::Path;
use std::time::Instant;

use super::LoadTiming;
use super::addon::AddonContext;
use super::error::LoadError;
use super::helpers::resolve_xml_path_with_virtual;
use super::xml_color::{lua_channels, lua_color_name};

/// The text of the one `LUA_WARNING` argument. The client can put a location before it.
pub fn duplicate_binding_warning(name: &str, binding: &crate::xml::BindingXml) -> String {
    let source = binding
        .source_path
        .as_ref()
        .map(|path| path.display().to_string())
        .unwrap_or_default();
    format!("Binding {name} was attempted to be loaded more than once. Source: {source}")
}

pub fn top_level_animation(element: &XmlElement) -> Option<&crate::xml::AnimationXml> {
    match element {
        XmlElement::Animation(animation)
        | XmlElement::Alpha(animation)
        | XmlElement::Translation(animation)
        | XmlElement::LineTranslation(animation)
        | XmlElement::Rotation(animation)
        | XmlElement::Scale(animation)
        | XmlElement::LineScale(animation)
        | XmlElement::Path(animation)
        | XmlElement::FlipBook(animation)
        | XmlElement::VertexColor(animation)
        | XmlElement::TextureCoordTranslation(animation)
        | XmlElement::RadialProgress(animation) => Some(animation),
        _ => None,
    }
}

pub struct SavedScopedModifier {
    pub forbidden: Option<ForbiddenCreation>,
    pub full_lockdown: bool,
    pub script_env: Option<Val>,
    pub add_to_secure_env: bool,
    pub hide_from_global_env: bool,
    pub use_forbidden_object_table: bool,
    pub allow_untainted_creation: bool,
}

pub type TableRef = rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>;

pub struct ScopedScriptEnvFallbackGuard {
    env_ref: TableRef,
    metatable_ref: TableRef,
    original_metatable: Option<TableRef>,
    fallback: Val,
}

pub fn restore_scoped_script_env_state(
    state: &mut rilua::vm::state::LuaState,
    guard: ScopedScriptEnvFallbackGuard,
) {
    let current = state
        .gc
        .tables
        .get(guard.env_ref)
        .and_then(Table::metatable);
    if current != Some(guard.metatable_ref) {
        return;
    }
    let index_key = state.gc.intern_string_static(b"__index");
    if scoped_env_metatable_index(state, guard.metatable_ref, index_key) != guard.fallback {
        return;
    }
    clear_scoped_env_metatable_index(state, guard.metatable_ref, index_key);
    if guard.original_metatable.is_none()
        && scoped_env_metatable_is_empty(state, guard.metatable_ref)
    {
        detach_scoped_env_metatable(state, guard.env_ref);
    }
}

fn scoped_env_metatable_index(
    state: &rilua::vm::state::LuaState,
    metatable_ref: TableRef,
    index_key: rilua::vm::gc::arena::GcRef<rilua::vm::string::LuaString>,
) -> Val {
    state
        .gc
        .tables
        .get(metatable_ref)
        .map(|table| table.get_str(index_key, &state.gc.string_arena))
        .unwrap_or(Val::Nil)
}

fn clear_scoped_env_metatable_index(
    state: &mut rilua::vm::state::LuaState,
    metatable_ref: TableRef,
    index_key: rilua::vm::gc::arena::GcRef<rilua::vm::string::LuaString>,
) {
    if let Some(metatable) = state.gc.tables.get_mut(metatable_ref) {
        let _ = metatable.raw_set(Val::Str(index_key), Val::Nil, &state.gc.string_arena);
    }
    state.gc.barrier_back(metatable_ref);
}

fn detach_scoped_env_metatable(state: &mut rilua::vm::state::LuaState, env_ref: TableRef) {
    if let Some(table) = state.gc.tables.get_mut(env_ref) {
        table.set_metatable(None);
    }
    state.gc.barrier_back(env_ref);
}

fn scoped_env_metatable_is_empty(
    state: &rilua::vm::state::LuaState,
    metatable_ref: TableRef,
) -> bool {
    state.gc.tables.get(metatable_ref).is_none_or(|table| {
        table.array_slice().iter().all(|value| value.is_nil())
            && table.hash_entries().iter().all(|(_, value)| value.is_nil())
    })
}

pub fn is_retail_secure_addon(ctx: &AddonContext<'_>) -> bool {
    ctx.use_secure_env && crate::client_profile::is_active_retail_12_1_5()
}

pub fn ensure_scoped_script_env_fallback(
    state: &mut rilua::vm::state::LuaState,
    env_ref: TableRef,
    fallback: Val,
) -> crate::Result<Option<ScopedScriptEnvFallbackGuard>> {
    let index_key = state.gc.intern_string_static(b"__index");
    let original_metatable = state.gc.tables.get(env_ref).and_then(Table::metatable);
    let metatable_ref = match original_metatable {
        Some(metatable_ref) => {
            if scoped_env_metatable_has_index(state, metatable_ref, index_key) {
                return Ok(None);
            }
            metatable_ref
        }
        None => attach_scoped_fallback_metatable(state, env_ref)?,
    };
    if let Some(metatable) = state.gc.tables.get_mut(metatable_ref) {
        let _ = metatable.raw_set(Val::Str(index_key), fallback, &state.gc.string_arena);
    }
    state.gc.barrier_back(metatable_ref);
    Ok(Some(ScopedScriptEnvFallbackGuard {
        env_ref,
        metatable_ref,
        original_metatable,
        fallback,
    }))
}

fn scoped_env_metatable_has_index(
    state: &rilua::vm::state::LuaState,
    metatable_ref: TableRef,
    index_key: rilua::vm::gc::arena::GcRef<rilua::vm::string::LuaString>,
) -> bool {
    state
        .gc
        .tables
        .get(metatable_ref)
        .is_some_and(|table| table.get_str(index_key, &state.gc.string_arena) != Val::Nil)
}

fn attach_scoped_fallback_metatable(
    state: &mut rilua::vm::state::LuaState,
    env_ref: TableRef,
) -> crate::Result<TableRef> {
    let metatable = crate::lua_api::methods::create_table(state);
    let Val::Table(metatable_ref) = metatable else {
        unreachable!("create_table must return table");
    };
    if let Some(table) = state.gc.tables.get_mut(env_ref) {
        table.set_metatable(Some(metatable_ref));
    }
    state.gc.barrier_back(env_ref);
    Ok(metatable_ref)
}

pub fn uses_retail_secure_scoped_inline_env(
    state: &mut rilua::vm::state::LuaState,
    ctx: &AddonContext<'_>,
) -> Result<bool, LoadError> {
    if !is_retail_secure_addon(ctx) {
        return Ok(false);
    }
    crate::lua_api::methods::borrow_state(state)
        .map(|sim| sim.loading_scoped_script_env.is_some())
        .map_err(|error| LoadError::Lua(error.to_string()))
}

pub fn record_inline_script_call_timing(timing: &mut LoadTiming, call_start: Instant) {
    let call_elapsed = call_start.elapsed();
    timing.lua_call_time += call_elapsed;
    timing.lua_exec_time += call_elapsed;
}

pub fn resolve_xml_child(
    ctx: &AddonContext<'_>,
    xml_dir: &Path,
    declared_path: &str,
    child: &str,
) -> (std::path::PathBuf, String) {
    let parent = declared_path.rsplit_once('/').map_or("", |(dir, _)| dir);
    let addon_root = format!("Interface/AddOns/{}", ctx.name);
    resolve_xml_path_with_virtual(xml_dir, ctx.addon_root, parent, &addon_root, child)
}

pub fn continue_wrath_parent_after_child(
    file: &str,
    result: Result<usize, LoadError>,
) -> Result<usize, LoadError> {
    if crate::client_profile::ACTIVE != crate::client_profile::ClientProfile::Wrath {
        return result;
    }
    match result {
        Ok(count) => Ok(count),
        Err(error) => {
            tracing::warn!("Included file error ({}): {}", file, error);
            Ok(0)
        }
    }
}

/// Extract the FrameXml data, widget type, and optional intrinsic name from an XmlElement.
///
/// XmlElement-specific overrides vs the shared `widget_type_for_tag`:
/// - `DropDownToggleButton` and `EventButton` map to plain `"Button"` (no intrinsic)
pub fn resolve_frame_element(
    element: &XmlElement,
) -> Option<(&FrameXml, &'static str, Option<&'static str>)> {
    let (f, tag) = element.as_frame_data()?;
    let (wt, intrinsic) = match tag {
        "DropDownToggleButton" | "EventButton" => ("Button", None),
        _ => crate::xml::widget_type_for_tag(tag)?,
    };
    let intrinsic = intrinsic.or_else(|| super::xml_frame::registered_intrinsic_tag(tag));
    Some((f, wt, intrinsic))
}

pub fn register_virtual_font(font: &crate::xml::FontXml) {
    if font.is_virtual == Some(true)
        && let Some(name) = font.name.as_deref().filter(|name| !name.is_empty())
    {
        crate::xml::register_animation_factory_font(name);
    }
}

pub fn register_virtual_animation(animation: &crate::xml::AnimationXml) {
    if animation.is_virtual == Some(true)
        && let Some(name) = &animation.name
    {
        crate::xml::register_animation_template(name, animation.clone());
    }
}

/// Register a top-level virtual AnimationGroup template.
pub fn register_virtual_anim_group(anim_group: &crate::xml::AnimationGroupXml) {
    if anim_group.is_virtual == Some(true)
        && let Some(ref name) = anim_group.name
    {
        crate::xml::register_anim_group_template(name, anim_group.clone());
    }
}

/// Lua template for Font objects. Placeholders: {name}, {font_path}, {font_height},
/// {font_outline}, {justify_h}, {justify_v}.
const FONT_LUA_TEMPLATE: &str = r#"
{name} = CreateFont("{name}")
{name}:SetFont("{font_path}", {font_height}, "{font_outline}")
{name}:SetJustifyH("{justify_h}")
{name}:SetJustifyV("{justify_v}")
{name}.__font = "{font_path}"
{name}.__height = {font_height}
{name}.__outline = "{font_outline}"
{name}.__r = 1.0; {name}.__g = 1.0; {name}.__b = 1.0
"#;

pub fn font_path(font: &crate::xml::FontXml) -> String {
    font.font
        .as_deref()
        .unwrap_or("Fonts/FRIZQT__.TTF")
        .replace('\\', "/")
}

pub fn build_font_lua_code(name: &str, font: &crate::xml::FontXml, font_path: &str) -> String {
    FONT_LUA_TEMPLATE
        .replace("{name}", name)
        .replace("{font_path}", font_path)
        .replace(
            "{font_height}",
            &font.xml_height().unwrap_or(12.0).to_string(),
        )
        .replace("{font_outline}", &font.xml_font_flags().unwrap_or_default())
        .replace("{justify_h}", font.justify_h.as_deref().unwrap_or("CENTER"))
        .replace("{justify_v}", font.justify_v.as_deref().unwrap_or("MIDDLE"))
}

pub fn build_font_inheritance_code(
    name: &str,
    parent: &str,
    font: &crate::xml::FontXml,
    font_path: &str,
) -> String {
    let mut copy_code = format!("if {parent} then {name}:CopyFontObject({parent}) end\n");
    append_font_override_lines(&mut copy_code, name, font, font_path);
    copy_code
}

/// Lua statements applying a `<Shadow>` element to the font object or font
/// string `name`.
pub(super) fn shadow_override_lines(name: &str, shadow: &crate::xml::ShadowXml) -> String {
    let (x, y) = shadow.stored_offset();
    let color = shadow.color.as_ref();
    let color = if let Some(named) = color.and_then(lua_color_name) {
        format!(
            "do local c = _G[\"{named}\"]; if c and c.GetRGBA then {name}:SetShadowColor(c:GetRGBA()) end end\n"
        )
    } else {
        let channels = color.map_or_else(
            || "0, 0, 0, 1".to_string(),
            |color| lua_channels(color, 0.0).join(", "),
        );
        format!("{name}:SetShadowColor({channels})\n")
    };
    format!("{name}:SetShadowOffset({x}, {y})\n{color}")
}

/// Lua statements applying a font's `<Color>` element to font object `name`,
/// the same two forms as the shadow colour.
fn text_color_override_lines(name: &str, color: &crate::xml::ColorXml) -> String {
    if let Some(named) = lua_color_name(color) {
        format!(
            "do local c = _G[\"{named}\"]; if c and c.GetRGBA then {name}:SetTextColor(c:GetRGBA()) elseif type(c) == 'table' then {name}:SetTextColor(c.r or 0, c.g or 0, c.b or 0, c.a or 1) end end\n{name}.__wow_named_color = \"{named}\"\n"
        )
    } else {
        format!(
            "{name}:SetTextColor({})\n",
            lua_channels(color, 1.0).join(", ")
        )
    }
}

fn append_font_override_lines(
    copy_code: &mut String,
    name: &str,
    font: &crate::xml::FontXml,
    font_path: &str,
) {
    // Re-apply explicit overrides from the XML so they win over inherited values.
    if font.font.is_some() {
        copy_code.push_str(&format!("{name}.__font = \"{font_path}\"\n"));
        copy_code.push_str(&format!("{name}.__fontPath = \"{font_path}\"\n"));
    }
    if let Some(h) = font.xml_height() {
        copy_code.push_str(&format!("{name}.__height = {h}\n"));
        copy_code.push_str(&format!("{name}.__fontHeight = {h}\n"));
    }
    if let Some(flags) = font.xml_font_flags() {
        copy_code.push_str(&format!("{name}.__outline = \"{flags}\"\n"));
        copy_code.push_str(&format!("{name}.__fontFlags = \"{flags}\"\n"));
    }
    if let Some(jh) = &font.justify_h {
        copy_code.push_str(&format!("{name}:SetJustifyH(\"{jh}\")\n"));
    }
    if let Some(jv) = &font.justify_v {
        copy_code.push_str(&format!("{name}:SetJustifyV(\"{jv}\")\n"));
    }
    copy_code.push_str(&font_style_override_lines(name, font));
}

/// Lua statements applying the spacing, `<Shadow>` and `<Color>` of `font` to
/// font object `name`.
pub fn font_style_override_lines(name: &str, font: &crate::xml::FontXml) -> String {
    let mut code = String::new();
    if let Some(spacing) = font.spacing {
        code.push_str(&format!("{name}:SetSpacing({spacing})\n"));
    }
    if let Some(shadow) = &font.shadow {
        code.push_str(&shadow_override_lines(name, shadow));
    }
    if let Some(color) = &font.color {
        code.push_str(&text_color_override_lines(name, color));
    }
    code
}

/// Create a FontFamily object in Lua from XML definition.
pub const FONT_FAMILY_LUA_TEMPLATE: &str = r#"
{name} = CreateFont("{name}")
{name}:SetFont("Fonts/FRIZQT__.TTF", 12.0, "")
{name}:SetTextColor(1.0, 1.0, 1.0)
{name}:SetJustifyH("CENTER")
{name}:SetJustifyV("MIDDLE")
{name}.__font = "Fonts/FRIZQT__.TTF"
{name}.__height = 12.0
{name}.__outline = ""
{name}.__r = 1.0; {name}.__g = 1.0; {name}.__b = 1.0
"#;

/// Build Lua override statements from the roman member's font properties.
pub fn build_roman_font_overrides(name: &str, font_family: &crate::xml::FontFamilyXml) -> String {
    let font = match find_roman_font(font_family) {
        Some(f) => f,
        None => return String::new(),
    };
    let mut code = String::new();
    if let Some(path) = &font.font {
        let p = path.replace('\\', "/");
        code.push_str(&format!("{name}.__font = \"{p}\"\n"));
        code.push_str(&format!("{name}.__fontPath = \"{p}\"\n"));
    }
    if let Some(h) = font.xml_height() {
        code.push_str(&format!("{name}.__height = {h}\n"));
        code.push_str(&format!("{name}.__fontHeight = {h}\n"));
    }
    if let Some(flags) = font.xml_font_flags() {
        code.push_str(&format!("{name}.__outline = \"{flags}\"\n"));
        code.push_str(&format!("{name}.__fontFlags = \"{flags}\"\n"));
    }
    code.push_str(&font_style_override_lines(name, font));
    code
}

/// Find the roman alphabet member's font definition.
fn find_roman_font(font_family: &crate::xml::FontFamilyXml) -> Option<&crate::xml::FontXml> {
    font_family
        .members
        .iter()
        .find(|m| m.alphabet.as_deref() == Some("roman"))
        .and_then(|m| m.font.as_ref())
}
