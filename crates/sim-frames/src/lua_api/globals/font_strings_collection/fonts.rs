//! Font API — CreateFont, GetFonts, GetFontInfo, CreateFontFamily,
//! register_standard_font_objects, and the per-font-object method table.

#[cfg(feature = "forbidden-aspects")]
mod object_state;

use crate::lua_api::frame::methods::button_anchor_hierarchy::update_font_dependents;
use crate::lua_api::methods::{
    create_string, create_string_static, create_table, registry_get, registry_set,
    registry_table_or_create, table_get, table_get_static, table_set, table_set_num,
    table_set_static, val_to_string,
};
use crate::lua_bridge::table_set_rust_fn_static;
use crate::lua_bridge::{FromStack, IntoStack, stack_val};
use crate::widget::FontProperties;
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table as RiluaTable;
use rilua::vm::value::Userdata;
use rilua::{LuaApiMut, LuaResult, Val, runtime_error};

use std::collections::HashSet;

use super::set_global_val;
use super::standard_fonts::STANDARD_FONTS;

type FontTableRef = GcRef<RiluaTable>;

// ── Data ─────────────────────────────────────────────────────────────────────

const DEFAULT_FONT_PATH: &str = "Fonts\\FRIZQT__.TTF";
const FONT_METATABLE_REGISTRY_KEY: &str = "__wow_font_object_metatable";
const NAMED_FONTS_REGISTRY_KEY: &str = "__wow_named_font_objects";
const FONT_FIELDS: usize = 21;

// ── Low-level field helpers ───────────────────────────────────────────────────

/// The private fields of a Font. They are the environment of the userdata at
/// slot 0, so that `pairs` does not show them. Nil for another value.
pub(crate) fn font_fields(state: &LuaState, font: Val) -> Val {
    let Val::Table(font) = font else {
        return Val::Nil;
    };
    let token = state.gc.tables.get(font).map(|table| table.get_int(0));
    let Some(Val::Userdata(token)) = token else {
        return Val::Nil;
    };
    let fields = state.gc.userdata.get(token).and_then(|token| token.env());
    fields.map_or(Val::Nil, Val::Table)
}

pub(crate) fn font_get(state: &mut LuaState, font: Val, key: &'static str) -> Val {
    let fields = font_fields(state, font);
    table_get_static(state, fields, key)
}

fn font_set(state: &mut LuaState, font: Val, key: &'static str, value: Val) {
    let fields = font_fields(state, font);
    table_set_static(state, fields, key, value);
}

fn attach_font_fields(state: &mut LuaState, font: FontTableRef) {
    let fields = RiluaTable::with_sizes(0, FONT_FIELDS);
    let fields = state.gc.alloc_table(fields);
    #[cfg(feature = "forbidden-aspects")]
    let mut token = Userdata::new(Box::new(object_state::FontObjectState::default()));
    #[cfg(not(feature = "forbidden-aspects"))]
    let mut token = Userdata::new(Box::new(()));
    token.set_env(Some(fields));
    let token = Val::Userdata(state.gc.alloc_userdata(token));
    table_set_num(state, font, 0.0, token);
}

fn font_f64_static(state: &mut LuaState, font: Val, key: &'static str) -> f64 {
    match font_get(state, font, key) {
        Val::Num(n) => n,
        _ => 0.0,
    }
}

pub(super) fn font_str_static(state: &mut LuaState, font: Val, key: &'static str) -> String {
    let value = font_get(state, font, key);
    val_to_string(state, value).unwrap_or_default()
}

fn font_set_defaults(state: &mut LuaState, font: Val, name: Option<&str>) {
    reset_font_style(state, font);
    if let Some(name) = name {
        let value = create_string(state, name);
        font_set(state, font, "__name", value);
    }
}

fn reset_font_style(state: &mut LuaState, font: Val) {
    for key in [
        "__fontPath",
        "__fontObject",
        "__spacing",
        "__indentedWordWrap",
    ] {
        font_set(state, font, key, Val::Nil);
    }
    reset_font_colors(state, font);
    reset_font_layout(state, font);
}

fn reset_font_layout(state: &mut LuaState, font: Val) {
    font_set(state, font, "__fontHeight", Val::Num(0.0));
    let empty = create_string(state, "");
    font_set(state, font, "__fontFlags", empty);
    font_set(state, font, "__shadowOffsetX", Val::Num(0.0));
    font_set(state, font, "__shadowOffsetY", Val::Num(0.0));
    let center = create_string_static(state, "CENTER");
    font_set(state, font, "__justifyH", center);
    let middle = create_string_static(state, "MIDDLE");
    font_set(state, font, "__justifyV", middle);
}

fn reset_font_colors(state: &mut LuaState, font: Val) {
    font_set(state, font, "__textColorR", Val::Num(1.0));
    font_set(state, font, "__textColorG", Val::Num(1.0));
    font_set(state, font, "__textColorB", Val::Num(1.0));
    font_set(state, font, "__textColorA", Val::Num(1.0));
    font_set(state, font, "__shadowColorR", Val::Num(0.0));
    font_set(state, font, "__shadowColorG", Val::Num(0.0));
    font_set(state, font, "__shadowColorB", Val::Num(0.0));
    font_set(state, font, "__shadowColorA", Val::Num(0.0));
}

// ── Method group registrations ────────────────────────────────────────────────

fn add_font_field_methods(state: &mut LuaState, font_ref: FontTableRef) -> LuaResult<()> {
    table_set_rust_fn_static(state, font_ref, "SetFontHeight", font_set_font_height)?;
    table_set_rust_fn_static(state, font_ref, "GetFontHeight", font_get_font_height)?;
    table_set_rust_fn_static(state, font_ref, "SetFont", font_set_font)?;
    table_set_rust_fn_static(state, font_ref, "GetFont", font_get_font)?;
    #[cfg(feature = "forbidden-aspects")]
    {
        table_set_rust_fn_static(state, font_ref, "SetAlpha", font_set_alpha)?;
        table_set_rust_fn_static(state, font_ref, "GetAlpha", font_get_alpha)?;
    }
    Ok(())
}

#[cfg(feature = "forbidden-aspects")]
fn font_set_alpha(state: &mut LuaState) -> LuaResult<u32> {
    let alpha = f64::from_stack(state, 2)?;
    if !(0.0..=1.0).contains(&alpha) {
        return Err(runtime_error("SetAlpha alpha must be between 0.0 and 1.0"));
    }
    let font = stack_val(state, 1);
    font_set(state, font, "__textColorA", Val::Num(alpha));
    update_font_dependents(state, font, FontProperties::TEXT_COLOR)?;
    Ok(0)
}

#[cfg(feature = "forbidden-aspects")]
fn font_get_alpha(state: &mut LuaState) -> LuaResult<u32> {
    let font = stack_val(state, 1);
    font_f64_static(state, font, "__textColorA").into_stack(state)
}

fn font_set_font_height(state: &mut LuaState) -> LuaResult<u32> {
    let font = stack_val(state, 1);
    let height = f64::from_stack(state, 2)?;
    font_set(state, font, "__fontHeight", Val::Num(height));
    update_font_dependents(state, font, FontProperties::FONT)?;
    Ok(0)
}

fn font_get_font_height(state: &mut LuaState) -> LuaResult<u32> {
    let font = stack_val(state, 1);
    font_f64_static(state, font, "__fontHeight").into_stack(state)
}

fn font_set_font(state: &mut LuaState) -> LuaResult<u32> {
    crate::lua_api::frame::methods::secret_origin::authenticate_retail_arguments(state)?;
    let font = stack_val(state, 1);
    let path = Option::<String>::from_stack(state, 2)?;
    let height = Option::<f64>::from_stack(state, 3)?;
    let flags = Option::<String>::from_stack(state, 4)?;
    let Some(path) = path else { return Ok(0) };
    if crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::Wrath
        && height.is_some_and(|height| height <= 0.0)
    {
        state.push(Val::Nil);
        return Ok(1);
    }
    let path_val = create_string(state, &path);
    font_set(state, font, "__fontPath", path_val);
    if let Some(h) = height {
        font_set(state, font, "__fontHeight", Val::Num(h));
    }
    let flags_val = create_string(state, flags.as_deref().unwrap_or(""));
    font_set(state, font, "__fontFlags", flags_val);
    update_font_dependents(state, font, FontProperties::FONT)?;
    Ok(0)
}

fn font_get_font(state: &mut LuaState) -> LuaResult<u32> {
    let font = stack_val(state, 1);
    let path = font_get(state, font, "__fontPath");
    let path_val = match path {
        Val::Str(_) => path,
        _ => Val::Nil,
    };
    let height = font_f64_static(state, font, "__fontHeight");
    let flags = font_str_static(state, font, "__fontFlags");
    let flags_val = create_string(state, &flags);
    state.push(path_val);
    state.push(Val::Num(height));
    state.push(flags_val);
    Ok(3)
}

fn add_font_text_color_methods(state: &mut LuaState, font_ref: FontTableRef) -> LuaResult<()> {
    table_set_rust_fn_static(state, font_ref, "SetTextColor", font_set_text_color)?;
    table_set_rust_fn_static(state, font_ref, "GetTextColor", font_get_text_color)?;
    Ok(())
}

fn font_set_text_color(state: &mut LuaState) -> LuaResult<u32> {
    let font = stack_val(state, 1);
    font_set(state, font, "__wow_named_color", Val::Nil);
    if crate::client_profile::ACTIVE != crate::client_profile::ClientProfile::Wrath {
        return set_color(state, TEXT_COLOR_KEYS, FontProperties::TEXT_COLOR);
    }
    let color = crate::lua_api::wrath_arguments::read_text_color(state)?;
    let font = stack_val(state, 1);
    for (key, value) in TEXT_COLOR_KEYS.into_iter().zip(color) {
        font_set(state, font, key, Val::Num(value as f64));
    }
    update_font_dependents(state, font, FontProperties::TEXT_COLOR)?;
    Ok(0)
}

fn font_get_text_color(state: &mut LuaState) -> LuaResult<u32> {
    let font = stack_val(state, 1);
    let named = font_get(state, font, "__wow_named_color");
    if let Some(name) = val_to_string(state, named) {
        let color = table_get(state, Val::Table(state.global), &name);
        let r = table_get_static(state, color, "r");
        let g = table_get_static(state, color, "g");
        let b = table_get_static(state, color, "b");
        let a = table_get_static(state, color, "a");
        if let (Val::Num(r), Val::Num(g), Val::Num(b)) = (r, g, b) {
            let a = match a {
                Val::Num(a) => a,
                _ => 1.0,
            };
            return (r, g, b, a).into_stack(state);
        }
    }
    push_color(state, TEXT_COLOR_KEYS)
}

fn add_font_shadow_methods(state: &mut LuaState, font_ref: FontTableRef) -> LuaResult<()> {
    table_set_rust_fn_static(state, font_ref, "SetShadowColor", font_set_shadow_color)?;
    table_set_rust_fn_static(state, font_ref, "GetShadowColor", font_get_shadow_color)?;
    table_set_rust_fn_static(state, font_ref, "SetShadowOffset", font_set_shadow_offset)?;
    table_set_rust_fn_static(state, font_ref, "GetShadowOffset", font_get_shadow_offset)?;
    Ok(())
}

fn font_set_shadow_color(state: &mut LuaState) -> LuaResult<u32> {
    set_color(state, SHADOW_COLOR_KEYS, FontProperties::SHADOW)
}

fn font_get_shadow_color(state: &mut LuaState) -> LuaResult<u32> {
    push_color(state, SHADOW_COLOR_KEYS)
}

fn font_set_shadow_offset(state: &mut LuaState) -> LuaResult<u32> {
    let font = stack_val(state, 1);
    let x = f64::from_stack(state, 2)?;
    let y = f64::from_stack(state, 3)?;
    font_set(state, font, "__shadowOffsetX", Val::Num(x));
    font_set(state, font, "__shadowOffsetY", Val::Num(y));
    update_font_dependents(state, font, FontProperties::SHADOW)?;
    Ok(0)
}

fn font_get_shadow_offset(state: &mut LuaState) -> LuaResult<u32> {
    let font = stack_val(state, 1);
    let x = font_f64_static(state, font, "__shadowOffsetX");
    let y = font_f64_static(state, font, "__shadowOffsetY");
    (x, y).into_stack(state)
}

/// Read r,g,b,a from stack (2..=5, a defaulting to 1.0) and store on the
/// font under `{prefix}R`, `{prefix}G`, `{prefix}B`, `{prefix}A`.
fn set_color(
    state: &mut LuaState,
    keys: [&'static str; 4],
    properties: FontProperties,
) -> LuaResult<u32> {
    let font = stack_val(state, 1);
    let r = f64::from_stack(state, 2)?;
    let g = f64::from_stack(state, 3)?;
    let b = f64::from_stack(state, 4)?;
    let a = Option::<f64>::from_stack(state, 5)?.unwrap_or(1.0);
    for (key, value) in keys.into_iter().zip([r, g, b, a]) {
        font_set(state, font, key, Val::Num(value));
    }
    update_font_dependents(state, font, properties)?;
    Ok(0)
}

fn push_color(state: &mut LuaState, keys: [&'static str; 4]) -> LuaResult<u32> {
    let font = stack_val(state, 1);
    let [r, g, b, a] = keys.map(|key| font_f64_static(state, font, key));
    (r, g, b, a).into_stack(state)
}

fn font_set_justify_h(state: &mut LuaState) -> LuaResult<u32> {
    let font = stack_val(state, 1);
    let j = String::from_stack(state, 2)?;
    let j = if crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::Wrath {
        crate::lua_api::wrath_arguments::parse_justification(&j, true)?
    } else {
        &j
    };
    let jv = create_string(state, j);
    font_set(state, font, "__justifyH", jv);
    update_font_dependents(state, font, FontProperties::JUSTIFY_H)?;
    Ok(0)
}

fn font_get_justify_h(state: &mut LuaState) -> LuaResult<u32> {
    let font = stack_val(state, 1);
    let j = font_str_static(state, font, "__justifyH");
    create_string(state, &j).into_stack(state)
}

fn font_set_justify_v(state: &mut LuaState) -> LuaResult<u32> {
    let font = stack_val(state, 1);
    let j = String::from_stack(state, 2)?;
    let j = if crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::Wrath {
        crate::lua_api::wrath_arguments::parse_justification(&j, false)?
    } else {
        &j
    };
    let jv = create_string(state, j);
    font_set(state, font, "__justifyV", jv);
    update_font_dependents(state, font, FontProperties::JUSTIFY_V)?;
    Ok(0)
}

fn font_get_justify_v(state: &mut LuaState) -> LuaResult<u32> {
    let font = stack_val(state, 1);
    let j = font_str_static(state, font, "__justifyV");
    create_string(state, &j).into_stack(state)
}

fn font_set_spacing(state: &mut LuaState) -> LuaResult<u32> {
    let font = stack_val(state, 1);
    let spacing = f64::from_stack(state, 2)?;
    font_set(state, font, "__spacing", Val::Num(spacing));
    update_font_dependents(state, font, FontProperties::SPACING)?;
    Ok(0)
}

fn font_get_spacing(state: &mut LuaState) -> LuaResult<u32> {
    let font = stack_val(state, 1);
    font_f64_static(state, font, "__spacing").into_stack(state)
}

fn add_font_justify_methods(state: &mut LuaState, font_ref: FontTableRef) -> LuaResult<()> {
    table_set_rust_fn_static(state, font_ref, "SetJustifyH", font_set_justify_h)?;
    table_set_rust_fn_static(state, font_ref, "GetJustifyH", font_get_justify_h)?;
    table_set_rust_fn_static(state, font_ref, "SetJustifyV", font_set_justify_v)?;
    table_set_rust_fn_static(state, font_ref, "GetJustifyV", font_get_justify_v)?;
    table_set_rust_fn_static(state, font_ref, "SetSpacing", font_set_spacing)?;
    table_set_rust_fn_static(state, font_ref, "GetSpacing", font_get_spacing)?;
    Ok(())
}

fn add_font_wrap_methods(state: &mut LuaState, font_ref: FontTableRef) -> LuaResult<()> {
    table_set_rust_fn_static(state, font_ref, "SetIndentedWordWrap", |state| {
        let font = stack_val(state, 1);
        let v = bool::from_stack(state, 2)?;
        font_set(state, font, "__indentedWordWrap", Val::Bool(v));
        update_font_dependents(state, font, FontProperties::INDENTED_WORD_WRAP)?;
        Ok(0)
    })?;
    table_set_rust_fn_static(state, font_ref, "GetIndentedWordWrap", |state| {
        let font = stack_val(state, 1);
        let v = matches!(font_get(state, font, "__indentedWordWrap"), Val::Bool(true));
        v.into_stack(state)
    })?;
    Ok(())
}

fn font_get_name(state: &mut LuaState) -> LuaResult<u32> {
    let font = stack_val(state, 1);
    let name = font_get(state, font, "__name");
    match name {
        Val::Str(_) => name.into_stack(state),
        _ => Val::Nil.into_stack(state),
    }
}

fn font_get_font_object_for_alphabet(state: &mut LuaState) -> LuaResult<u32> {
    stack_val(state, 1).into_stack(state)
}

fn font_copy_font_object(state: &mut LuaState) -> LuaResult<u32> {
    let dest = stack_val(state, 1);
    let Some(src) = resolve_font_object(state, stack_val(state, 2)) else {
        return Ok(0);
    };

    copy_font_fields(state, dest, src);
    update_font_dependents(state, dest, FontProperties::ALL)?;
    Ok(0)
}

fn font_get_object_type(state: &mut LuaState) -> LuaResult<u32> {
    create_string(state, "Font").into_stack(state)
}

fn font_is_object_type(state: &mut LuaState) -> LuaResult<u32> {
    let name = Option::<String>::from_stack(state, 2)?.unwrap_or_default();
    name.eq_ignore_ascii_case("Font").into_stack(state)
}

fn font_get_font_object(state: &mut LuaState) -> LuaResult<u32> {
    let font = stack_val(state, 1);
    font_get(state, font, "__fontObject").into_stack(state)
}

fn font_set_font_object(state: &mut LuaState) -> LuaResult<u32> {
    let font = stack_val(state, 1);
    let target = stack_val(state, 2);
    let resolved = match target {
        Val::Table(_) => Some(target),
        Val::Str(_) => resolve_font_object(state, target),
        _ => None,
    }
    .ok_or_else(|| runtime_error("SetFontObject requires a font object"))?;
    link_font_source(state, font, resolved)?;
    Ok(0)
}

pub(crate) fn link_font_source(state: &mut LuaState, font: Val, source: Val) -> LuaResult<()> {
    if font_source_contains_cycle(state, font, source) {
        let name = font_str_static(state, font, "__name");
        return Err(runtime_error(format!(
            "{name}:SetFontObject(): Can't create a font object loop"
        )));
    }
    font_set(state, font, "__fontObject", source);
    Ok(())
}

fn font_source_contains_cycle(state: &mut LuaState, font: Val, mut source: Val) -> bool {
    let mut visited = HashSet::new();
    while let Val::Table(source_ref) = source {
        if source == font || !visited.insert(source_ref) {
            return true;
        }
        source = font_get(state, source, "__fontObject");
    }
    false
}

fn add_font_meta_methods(state: &mut LuaState, font_ref: FontTableRef) -> LuaResult<()> {
    table_set_rust_fn_static(state, font_ref, "GetName", font_get_name)?;
    table_set_rust_fn_static(
        state,
        font_ref,
        "GetFontObjectForAlphabet",
        font_get_font_object_for_alphabet,
    )?;
    table_set_rust_fn_static(state, font_ref, "CopyFontObject", font_copy_font_object)?;
    table_set_rust_fn_static(state, font_ref, "GetObjectType", font_get_object_type)?;
    table_set_rust_fn_static(state, font_ref, "IsObjectType", font_is_object_type)?;
    table_set_rust_fn_static(state, font_ref, "GetFontObject", font_get_font_object)?;
    table_set_rust_fn_static(state, font_ref, "SetFontObject", font_set_font_object)?;
    Ok(())
}

/// Register all font methods on a font table Val.
pub(super) fn add_font_methods(state: &mut LuaState, font: Val) -> LuaResult<()> {
    let Val::Table(font_ref) = font else {
        return Err(runtime_error("add_font_methods: expected table"));
    };
    add_font_field_methods(state, font_ref)?;
    add_font_text_color_methods(state, font_ref)?;
    add_font_shadow_methods(state, font_ref)?;
    add_font_justify_methods(state, font_ref)?;
    add_font_wrap_methods(state, font_ref)?;
    add_font_meta_methods(state, font_ref)?;
    #[cfg(feature = "forbidden-aspects")]
    object_state::register(state, font_ref)?;
    Ok(())
}

pub(crate) fn create_font_object(state: &mut LuaState, name: Option<&str>) -> Val {
    let reference = state.gc.alloc_table(RiluaTable::new());
    let font = Val::Table(reference);
    attach_font_fields(state, reference);
    font_set_defaults(state, font, name);
    attach_font_methods_metatable(state, font);
    font
}

fn find_or_create_named_font(state: &mut LuaState, name: &str) -> Val {
    let registry = registry_table_or_create(state, NAMED_FONTS_REGISTRY_KEY);
    let existing = table_get(state, registry, name);
    if matches!(existing, Val::Table(_)) {
        return existing;
    }
    let font = create_font_object(state, Some(name));
    table_set(state, registry, name, font);
    set_global_val(state, name, font);
    font
}

fn attach_font_methods_metatable(state: &mut LuaState, font: Val) {
    let Val::Table(font_ref) = font else {
        return;
    };

    let mt = shared_font_metatable(state);
    let Val::Table(mt_ref) = mt else {
        return;
    };

    if let Some(font_table) = state.gc.tables.get_mut(font_ref) {
        font_table.set_metatable(Some(mt_ref));
    }
    state.gc.barrier_back(font_ref);
}

fn shared_font_metatable(state: &mut LuaState) -> Val {
    let existing = registry_get(state, FONT_METATABLE_REGISTRY_KEY);
    if let Val::Table(_) = existing {
        return existing;
    }

    let methods = create_table(state);
    let _ = add_font_methods(state, methods);
    let mt = create_table(state);
    table_set_static(state, mt, "__index", methods);
    registry_set(state, FONT_METATABLE_REGISTRY_KEY, mt);
    mt
}

// ── Top-level Font API functions ──────────────────────────────────────────────

pub fn create_font(state: &mut LuaState) -> LuaResult<u32> {
    // Coerce name arg (string or number); nil/other → error
    let name_val = stack_val(state, 1);
    let name = match name_val {
        Val::Str(_) => val_to_string(state, name_val)
            .ok_or_else(|| runtime_error("CreateFont: invalid string"))?,
        Val::Num(n) => (n as i64).to_string(),
        _ => return Err(runtime_error("Usage: CreateFont(\"name\")")),
    };
    let font = find_or_create_named_font(state, &name);
    font.into_stack(state)
}

/// The names of the Font objects, in the order of the alphabet.
pub fn get_fonts(state: &mut LuaState) -> LuaResult<u32> {
    let mut names = Vec::new();
    if let Val::Table(registry) = registry_table_or_create(state, NAMED_FONTS_REGISTRY_KEY) {
        let mut key = Val::Nil;
        let table = state.gc.tables.get(registry);
        while let Some((next, _)) = table
            .map(|table| table.next(key, &state.gc.string_arena))
            .transpose()?
            .flatten()
        {
            names.extend(val_to_string(state, next));
            key = next;
        }
    }
    names.sort_unstable();
    let array = create_table(state);
    for (index, name) in (1..).zip(&names) {
        let name = create_string(state, name);
        crate::c_api::helpers::set_table_array(state, array, index, name);
    }
    array.into_stack(state)
}

/// `FontScriptInfo` of `FontDocumentation.lua`; nothing for a font that does not exist.
pub fn get_font_info(state: &mut LuaState) -> LuaResult<u32> {
    let info = match resolve_font_object(state, stack_val(state, 1)) {
        Some(font) => font_script_info(state, font),
        None => Val::Nil,
    };
    info.into_stack(state)
}

fn font_script_info(state: &mut LuaState, font: Val) -> Val {
    let info = create_table(state);
    let color = font_color(state, font, TEXT_COLOR_KEYS);
    table_set_static(state, info, "color", color);
    let height = font_f64_static(state, font, "__fontHeight");
    table_set_static(state, info, "height", Val::Num(height));
    let outline = font_str_static(state, font, "__fontFlags");
    let outline = create_string(state, &outline);
    table_set_static(state, info, "outline", outline);
    let shadow = font_shadow_info(state, font);
    table_set_static(state, info, "shadow", shadow);
    table_set_static(state, info, "fontObject", font);
    let can_be_scaled = font_get(state, font, "__canBeUserScaled") == Val::Bool(true);
    table_set_static(state, info, "canBeUserScaled", Val::Bool(can_be_scaled));
    info
}

/// INFERRED: a font without an offset or with a clear shadow has no shadow.
fn font_shadow_info(state: &mut LuaState, font: Val) -> Val {
    let x = font_f64_static(state, font, "__shadowOffsetX");
    let y = font_f64_static(state, font, "__shadowOffsetY");
    let alpha = font_f64_static(state, font, "__shadowColorA");
    if (x, y) == (0.0, 0.0) || alpha == 0.0 {
        return Val::Nil;
    }
    let shadow = create_table(state);
    let color = font_color(state, font, SHADOW_COLOR_KEYS);
    table_set_static(state, shadow, "color", color);
    table_set_static(state, shadow, "x", Val::Num(x));
    table_set_static(state, shadow, "y", Val::Num(y));
    shadow
}

const TEXT_COLOR_KEYS: [&str; 4] = [
    "__textColorR",
    "__textColorG",
    "__textColorB",
    "__textColorA",
];
const SHADOW_COLOR_KEYS: [&str; 4] = [
    "__shadowColorR",
    "__shadowColorG",
    "__shadowColorB",
    "__shadowColorA",
];

fn font_color(state: &mut LuaState, font: Val, keys: [&'static str; 4]) -> Val {
    let channels = keys.map(|key| font_f64_static(state, font, key));
    crate::c_api::c_ui_color::new_color(state, channels)
}

fn resolve_font_object(state: &mut LuaState, value: Val) -> Option<Val> {
    match value {
        Val::Table(_) => Some(value),
        Val::Str(_) => {
            let name = val_to_string(state, value)?;
            let font = table_get(state, Val::Table(state.global), &name);
            matches!(font, Val::Table(_)).then_some(font)
        }
        _ => None,
    }
}

fn first_family_member_snapshot(
    state: &mut LuaState,
    members: Val,
) -> (Option<String>, f64, String) {
    let Val::Table(members_ref) = members else {
        return (None, 0.0, String::new());
    };
    let first = state
        .gc
        .tables
        .get(members_ref)
        .map(|table| table.get_int(1))
        .unwrap_or(Val::Nil);
    let Val::Table(member_ref) = first else {
        return (None, 0.0, String::new());
    };

    let file = table_get(state, Val::Table(member_ref), "file");
    let path = match file {
        Val::Str(_) => val_to_string(state, file),
        _ => None,
    };
    let height = match table_get(state, Val::Table(member_ref), "height") {
        Val::Num(n) => n,
        _ => 0.0,
    };
    let flags_val = table_get(state, Val::Table(member_ref), "flags");
    let flags = match flags_val {
        Val::Str(_) => val_to_string(state, flags_val).unwrap_or_default(),
        _ => String::new(),
    };
    (path, height, flags)
}

/// Copies each style field that the source has. The name, the source font and
/// the named color stay.
fn copy_font_fields(state: &mut LuaState, dest: Val, src: Val) {
    let keys = [
        "__fontPath",
        "__fontHeight",
        "__fontFlags",
        "__shadowOffsetX",
        "__shadowOffsetY",
        "__justifyH",
        "__justifyV",
        "__spacing",
        "__indentedWordWrap",
    ];
    for key in keys
        .into_iter()
        .chain(TEXT_COLOR_KEYS)
        .chain(SHADOW_COLOR_KEYS)
    {
        let value = font_get(state, src, key);
        if value != Val::Nil {
            font_set(state, dest, key, value);
        }
    }
}

/// The parts of an XML Font that no method sets.
pub(crate) fn set_xml_font_fields(
    state: &mut LuaState,
    name: &str,
    can_be_user_scaled: bool,
    named_color: Option<&str>,
) {
    let font = find_or_create_named_font(state, name);
    if can_be_user_scaled {
        font_set(state, font, "__canBeUserScaled", Val::Bool(true));
    }
    if let Some(color) = named_color {
        let color = create_string(state, color);
        font_set(state, font, "__wow_named_color", color);
    }
}

pub fn create_font_family(state: &mut LuaState) -> LuaResult<u32> {
    let name = String::from_stack(state, 1)?;
    let members = stack_val(state, 2);
    let (path, height, flags) = first_family_member_snapshot(state, members);
    let font = find_or_create_named_font(state, &name);
    if let Some(path) = path {
        let path_val = create_string(state, &path);
        font_set(state, font, "__fontPath", path_val);
    }
    font_set(state, font, "__fontHeight", Val::Num(height));
    let flags_val = create_string(state, &flags);
    font_set(state, font, "__fontFlags", flags_val);
    font.into_stack(state)
}

fn apply_standard_font_colors(
    state: &mut LuaState,
    font: Val,
    height: f64,
    flags: &str,
    r: f64,
    g: f64,
    b: f64,
) {
    let path = create_string_static(state, DEFAULT_FONT_PATH);
    font_set(state, font, "__fontPath", path);
    font_set(state, font, "__fontHeight", Val::Num(height));
    let flags_val = create_string(state, flags);
    font_set(state, font, "__fontFlags", flags_val);
    font_set(state, font, "__textColorR", Val::Num(r));
    font_set(state, font, "__textColorG", Val::Num(g));
    font_set(state, font, "__textColorB", Val::Num(b));
}

/// Create and register all standard WoW font globals on the rilua state.
pub fn register_standard_font_objects(lua: &mut rilua::Lua) -> LuaResult<()> {
    for &(name, height, flags, r, g, b) in STANDARD_FONTS {
        let state = lua.state_mut();
        let font = find_or_create_named_font(state, name);
        apply_standard_font_colors(state, font, height, flags, r, g, b);
    }
    Ok(())
}

/// Register font API globals (CreateFont, GetFonts, GetFontInfo, CreateFontFamily)
/// plus all standard font objects.
pub fn register_all(lua: &mut rilua::Lua) -> LuaResult<()> {
    LuaApiMut::register_function(lua, "CreateFont", create_font)?;
    LuaApiMut::register_function(lua, "GetFonts", get_fonts)?;
    LuaApiMut::register_function(lua, "GetFontInfo", get_font_info)?;
    LuaApiMut::register_function(lua, "CreateFontFamily", create_font_family)?;
    register_standard_font_objects(lua)?;
    Ok(())
}
