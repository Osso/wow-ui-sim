use super::simple_html::{get_simple_html_font, is_simple_html_frame, set_simple_html_font};
use super::{
    MeasurementInputChange, frame_text_value, get_string_width, measure_text_width,
    measure_wrapped_width, refresh_after_measurement_input_change, set_text,
};
use crate::lua_api::frame::methods::button_anchor_hierarchy::{
    apply_font_source_to_frame, font_object_of_font_string, is_edit_box, is_font_string,
    read_font_object_fields, relink_font_dependent, store_font_object_for_frame,
};
use crate::lua_api::frame::methods::core_state::size::store_width;
use crate::lua_api::globals::font_strings_collection::fonts::{
    create_font_object, link_font_source,
};
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, call_function_state, create_string, create_table,
    frame_id_from_stack, registry_get, registry_set, registry_table_or_create, table_get,
    table_get_static, table_set, table_set_static, val_to_string,
};
use crate::lua_bridge::stack_val;
use crate::render::font::same_font_file;
use crate::widget::{FontProperties, WidgetType};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};

#[derive(Copy, Clone)]
struct FormattedTextUpdateState {
    text_matches: bool,
    width_is_text_auto: bool,
    current_width: f32,
}

struct CachedFormattedText {
    result: String,
    width_hint: Option<f32>,
}

pub(crate) fn set_formatted_text(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let formatter = table_get(state, Val::Table(state.global), "format");
    let signature = default_formatter_unchanged(state, formatter)
        .then(|| formatted_text_signature(state))
        .flatten();
    let cached = read_cached_formatted_text(state, id, formatter, signature.as_deref());
    let formatted_text = if let Some(cached) = &cached {
        cached.result.clone()
    } else {
        limited_format_text(state, id, formatter)?
    };

    let cached_width_hint = cached.as_ref().and_then(|cached| cached.width_hint);
    apply_formatted_text_update(state, id, formatted_text.clone(), cached_width_hint)?;
    if let Some(signature) = signature.as_deref() {
        write_cached_formatted_text(state, id, formatter, signature, &formatted_text);
    }
    Ok(0)
}

fn apply_formatted_text_update(
    state: &mut LuaState,
    id: u64,
    formatted_text: String,
    cached_width_hint: Option<f32>,
) -> LuaResult<()> {
    let stored = borrow_state(state)?
        .widgets
        .get(id)
        .map(|frame| super::stored_text(frame, formatted_text));
    let Some(stored) = stored else {
        return Ok(());
    };
    if should_skip_formatted_text_update(state, id, &stored, cached_width_hint)? {
        return Ok(());
    }

    replace_text_stack_arg(state, &stored);
    set_text(state)?;
    ensure_intrinsic_formatted_text_width(state, id)
}

fn limited_format_text(state: &mut LuaState, id: u64, formatter: Val) -> LuaResult<String> {
    let mut text = format_text_arg(state, formatter)?;
    if let Some(frame) = borrow_state(state)?.widgets.get(id) {
        frame.limit_formatted_text(&mut text);
    }
    Ok(text)
}

fn format_text_arg(state: &mut LuaState, formatter: Val) -> LuaResult<String> {
    let format = val_to_string(state, stack_val(state, 2)).unwrap_or_default();
    let args = collect_format_args(state, &format);
    let formatted = call_function_state(state, formatter, &args)?;
    Ok(val_to_string(state, formatted).unwrap_or(format))
}

fn collect_format_args(state: &mut LuaState, format: &str) -> Vec<Val> {
    let nargs = (state.top as i32 - state.base as i32) as usize;
    let mut args = Vec::with_capacity(nargs.saturating_sub(1));
    args.push(create_string(state, format));
    for index in 3..=nargs {
        args.push(stack_val(state, index as i32));
    }
    args
}

fn formatted_text_signature(state: &LuaState) -> Option<String> {
    let nargs = (state.top as i32 - state.base as i32) as usize;
    let mut sig = String::new();
    for index in 2..=nargs {
        match stack_val(state, index as i32) {
            Val::Nil => sig.push_str("n;"),
            Val::Bool(value) => {
                sig.push_str("b:");
                sig.push(if value { '1' } else { '0' });
                sig.push(';');
            }
            Val::Num(value) => {
                sig.push_str("d:");
                sig.push_str(&value.to_bits().to_string());
                sig.push(';');
            }
            Val::Str(value) => {
                let text = val_to_string(state, Val::Str(value))?;
                sig.push_str("s:");
                sig.push_str(&text.len().to_string());
                sig.push(':');
                sig.push_str(&text);
                sig.push(';');
            }
            _ => return None,
        }
    }
    Some(sig)
}

fn get_or_create_formatted_text_cache_store(state: &mut LuaState) -> Val {
    registry_table_or_create(state, "__formatted_text_cache")
}

fn capture_default_formatter(state: &mut LuaState) -> Val {
    const DEFAULT_FORMATTER_KEY: &str = "__formatted_text_default_formatter";
    let cached = registry_get(state, DEFAULT_FORMATTER_KEY);
    if !matches!(cached, Val::Nil) {
        return cached;
    }
    let formatter = table_get(state, Val::Table(state.global), "format");
    registry_set(state, DEFAULT_FORMATTER_KEY, formatter);
    formatter
}

fn default_formatter_unchanged(state: &mut LuaState, formatter: Val) -> bool {
    capture_default_formatter(state) == formatter
}

fn read_cached_formatted_text(
    state: &mut LuaState,
    id: u64,
    formatter: Val,
    signature: Option<&str>,
) -> Option<CachedFormattedText> {
    let signature = signature?;
    let store = get_or_create_formatted_text_cache_store(state);
    let id_key = id.to_string();
    let entry = table_get(state, store, &id_key);
    if !matches!(entry, Val::Table(_)) {
        return None;
    }
    let cached_formatter = table_get_static(state, entry, "__formatter");
    if cached_formatter != formatter {
        return None;
    }
    let cached_signature_val = table_get_static(state, entry, "__signature");
    let cached_signature = val_to_string(state, cached_signature_val)?;
    if cached_signature != signature {
        return None;
    }
    let cached_result_val = table_get_static(state, entry, "__result");
    let result = val_to_string(state, cached_result_val)?;
    let width_hint = match table_get_static(state, entry, "__width_hint") {
        Val::Num(width) => Some(width as f32),
        _ => None,
    };
    Some(CachedFormattedText { result, width_hint })
}

fn write_cached_formatted_text(
    state: &mut LuaState,
    id: u64,
    formatter: Val,
    signature: &str,
    result: &str,
) {
    let store = get_or_create_formatted_text_cache_store(state);
    let id_key = id.to_string();
    let mut entry = table_get(state, store, &id_key);
    if !matches!(entry, Val::Table(_)) {
        entry = create_table(state);
    }
    let width_hint = borrow_state(state)
        .ok()
        .and_then(|sim| sim.widgets.get(id).map(|frame| frame.width));
    let signature_val = create_string(state, signature);
    let result_val = create_string(state, result);
    table_set_static(state, entry, "__formatter", formatter);
    table_set_static(state, entry, "__signature", signature_val);
    table_set_static(state, entry, "__result", result_val);
    if let Some(width_hint) = width_hint {
        table_set_static(state, entry, "__width_hint", Val::Num(width_hint as f64));
    } else {
        table_set_static(state, entry, "__width_hint", Val::Nil);
    }
    table_set(state, store, &id_key, entry);
}

fn should_skip_formatted_text_update(
    state: &mut LuaState,
    id: u64,
    formatted_text: &str,
    cached_width_hint: Option<f32>,
) -> LuaResult<bool> {
    let Some(update_state) = read_formatted_text_update_state(state, id, formatted_text)? else {
        return Ok(true);
    };
    if !update_state.text_matches {
        return Ok(false);
    }
    if update_state.width_is_text_auto
        && cached_width_hint
            .is_some_and(|cached_width| (update_state.current_width - cached_width).abs() <= 0.5)
    {
        return Ok(true);
    }
    if let Some(skip) = skip_matching_formatted_text(update_state, None) {
        return Ok(skip);
    }
    let measured_width = measure_text_width(state, id) as f32;
    Ok(skip_matching_formatted_text(update_state, Some(measured_width)).unwrap_or(false))
}

fn read_formatted_text_update_state(
    state: &LuaState,
    id: u64,
    formatted_text: &str,
) -> LuaResult<Option<FormattedTextUpdateState>> {
    let sim = borrow_state(state)?;
    let Some(frame) = sim.widgets.get(id) else {
        return Ok(None);
    };
    let current_text = frame_text_value(&sim, frame, false);
    let current_stripped_text = frame_text_value(&sim, frame, true);
    Ok(Some(FormattedTextUpdateState {
        text_matches: current_text.as_deref() == Some(formatted_text)
            && current_stripped_text.as_deref() == Some(formatted_text),
        width_is_text_auto: frame.width_is_text_auto,
        current_width: frame.width,
    }))
}

fn skip_matching_formatted_text(
    update_state: FormattedTextUpdateState,
    measured_width: Option<f32>,
) -> Option<bool> {
    if !update_state.text_matches {
        return Some(false);
    }
    if !update_state.width_is_text_auto && update_state.current_width != 0.0 {
        return Some(true);
    }
    measured_width.map(|width| (update_state.current_width - width).abs() <= 0.5)
}

fn replace_text_stack_arg(state: &mut LuaState, text: &str) {
    let formatted_value = create_string(state, text);
    // stack_val uses base-relative indexing (index 2 = stack[base + 1]);
    // stack_set is absolute. Match the reader so set_text sees the replacement.
    state.stack_set(state.base + 1, formatted_value);
}

fn ensure_intrinsic_formatted_text_width(state: &mut LuaState, id: u64) -> LuaResult<()> {
    let needs_intrinsic_width = {
        let sim = borrow_state(state)?;
        sim.widgets.get(id).is_some_and(|frame| {
            frame.width == 0.0 && !frame.text.as_deref().unwrap_or("").is_empty()
        })
    };
    if !needs_intrinsic_width {
        return Ok(());
    }

    let width = measure_text_width(state, id) as f32;
    let mut sim = borrow_state_mut(state)?;
    if let Some(frame) = sim.widgets.get_mut_visual(id)
        && frame.width == 0.0
    {
        frame.width = width;
    }
    Ok(())
}

pub(crate) fn set_font(state: &mut LuaState) -> LuaResult<u32> {
    crate::lua_api::frame::methods::secret_origin::authenticate_retail_arguments(state)?;
    let id = frame_id_from_stack(state, 1)?;
    let text_type = val_to_string(state, stack_val(state, 2)).unwrap_or_default();
    if is_simple_html_frame(state, id) {
        let font = val_to_string(state, stack_val(state, 3));
        let size = match stack_val(state, 4) {
            Val::Num(n) => Some(n as f32),
            _ => None,
        };
        let flags = val_to_string(state, stack_val(state, 5));
        set_simple_html_font(state, id, text_type, font, size, flags);
        return Ok(0);
    }
    if crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::Wrath
        && let Some(result) = reject_wrath_font_arguments(state, id)?
    {
        return Ok(result);
    }
    set_frame_font(state, id)
}

fn set_frame_font(state: &mut LuaState, id: u64) -> LuaResult<u32> {
    let Some(font) = val_to_string(state, stack_val(state, 2)) else {
        state.push(Val::Bool(false));
        return Ok(1);
    };
    if crate::render::font::addon_font_file_missing(&font) {
        return Err(missing_font_asset_error(state, id, &font));
    }
    let size = match stack_val(state, 3) {
        Val::Num(n) => Some(n as f32),
        _ => None,
    };
    let flags = val_to_string(state, stack_val(state, 4));
    let changed = borrow_state_mut(state)?
        .widgets
        .get_mut(id)
        .is_some_and(|frame| {
            frame.own_font_property(FontProperties::FONT);
            apply_font_args(frame, Some(font), size, flags)
        });
    if changed {
        refresh_after_measurement_input_change(state, id, MeasurementInputChange::FontResource);
    }
    state.push(Val::Bool(true));
    Ok(1)
}

/// The client's error for a font file it cannot find, e.g.
/// `FontString:SetFont(): Invalid font asset (Interface\\AddOns\\X\\x.ttf): file not found`.
fn missing_font_asset_error(state: &mut LuaState, id: u64, path: &str) -> rilua::LuaError {
    let object_type = borrow_state(state)
        .ok()
        .and_then(|sim| {
            sim.widgets.get(id).map(|frame| {
                frame
                    .object_type_name
                    .clone()
                    .unwrap_or_else(|| frame.widget_type.as_str().to_string())
            })
        })
        .unwrap_or_else(|| "FontString".to_string());
    runtime_error(format!(
        "{object_type}:SetFont(): Invalid font asset ({path}): file not found"
    ))
}

/// Generation acceptance is separate; this path validates only known arguments.
fn reject_wrath_font_arguments(state: &mut LuaState, id: u64) -> LuaResult<Option<u32>> {
    let fontstring = borrow_state(state)?
        .widgets
        .get(id)
        .is_some_and(|frame| frame.widget_type == crate::widget::WidgetType::FontString);
    let path = crate::lua_api::wrath_arguments::convert_string(state, stack_val(state, 2))?;
    let height = match stack_val(state, 3) {
        Val::Num(value) => Some(value),
        _ => None,
    };
    if fontstring && (path.is_none() || height.is_none_or(|height| height <= 0.0)) {
        return Err(runtime_error(
            "SetFont: expected a filename and positive height",
        ));
    }
    if !fontstring && height.is_some_and(|height| height <= 0.0) {
        state.push(Val::Nil);
        return Ok(Some(1));
    }
    if fontstring && path.as_deref() == Some("") {
        return Ok(Some(0));
    }
    Ok(None)
}

/// Apply the given font fields; returns whether any of them changed.
fn apply_font_args(
    frame: &mut crate::widget::Frame,
    font: Option<String>,
    size: Option<f32>,
    flags: Option<String>,
) -> bool {
    // Another spelling of the same file is stored, but is no change.
    let file_changed = font.as_deref().is_some_and(|new| {
        let current = frame.font.as_deref();
        !current.is_some_and(|current| same_font_file(current, new))
    });
    let size = size.filter(|&s| frame.loads_font_size(s));
    let parsed = flags.map(|f| crate::widget::FontFlags::from_wow_str(&f));
    let flags_changed = parsed.filter(|&p| p != frame.font_flags);
    let changed = file_changed || size.is_some() || flags_changed.is_some();
    if let Some(f) = font {
        frame.font = Some(f);
    }
    if let Some(s) = size {
        frame.load_font_size(s);
    }
    if let Some(p) = flags_changed {
        frame.font_flags = p;
        frame.font_outline = p.outline();
    }
    changed
}

pub(crate) fn get_font(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let text_type = val_to_string(state, stack_val(state, 2)).unwrap_or_default();
    if is_simple_html_frame(state, id)
        && let Some((font_path, font_size, flags)) = get_simple_html_font(state, id, text_type)
    {
        let font_path_val = create_string(state, &font_path);
        let flags_val = create_string(state, &flags);
        state.push(font_path_val);
        state.push(Val::Num(font_size as f64));
        state.push(flags_val);
        return Ok(3);
    }
    let sim = borrow_state(state)?;
    let frame = sim.widgets.get(id);
    // VERIFIED (70688/70707): absent descriptor -> nil first result; the
    // served height/flags still return. Empty name -> signed id is UNKNOWN
    // (no live ids modeled); empty stored name also yields nil here.
    let font_path = frame
        .and_then(|f| f.font.as_deref())
        .filter(|p| !p.is_empty())
        .map(str::to_string);
    let font_size = frame.map(|f| f.font_size).unwrap_or(12.0);
    let flags = frame
        .map(|f| f.font_flags.to_wow_string())
        .unwrap_or_default();
    drop(sim);
    let first = match font_path {
        Some(path) => create_string(state, &path),
        None => Val::Nil,
    };
    state.push(first);
    state.push(Val::Num(font_size as f64));
    let flags_val = create_string(state, &flags);
    state.push(flags_val);
    Ok(3)
}

pub(crate) fn set_font_height(state: &mut LuaState) -> LuaResult<u32> {
    apply_font_height(state, false)
}

/// Scales the text to a changed height without a new font face (answer 288). It
/// turns the pixel rounding of the line height off for good (answer 211).
pub(crate) fn set_text_height(state: &mut LuaState) -> LuaResult<u32> {
    apply_font_height(state, true)
}

fn apply_font_height(state: &mut LuaState, keeps_face: bool) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let Val::Num(height) = stack_val(state, 2) else {
        return Ok(0);
    };
    let height = height as f32;
    let mut sim = borrow_state_mut(state)?;
    let Some(frame) = sim.widgets.get_mut(id) else {
        return Ok(0);
    };
    let changed = if keeps_face {
        frame.font_size != height
    } else {
        frame.loads_font_size(height)
    };
    if !changed {
        return Ok(0);
    }
    if keeps_face {
        frame.scale_text_to_height(height);
    } else {
        frame.load_font_size(height);
    }
    drop(sim);
    refresh_after_measurement_input_change(state, id, MeasurementInputChange::FontResource);
    Ok(0)
}

pub(crate) fn get_font_height(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let sim = borrow_state(state)?;
    let size = sim.widgets.get(id).map(|f| f.font_size).unwrap_or(12.0);
    drop(sim);
    state.push(Val::Num(size as f64));
    Ok(1)
}

fn get_or_create_font_object_store(state: &mut LuaState) -> Val {
    registry_table_or_create(state, "__font_objects")
}

pub(crate) fn set_font_object(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    if is_simple_html_frame(state, id) {
        return set_simple_html_font_object(state, id);
    }

    // Nil removes the link of a FontString and keeps its current values.
    if stack_val(state, 2) == Val::Nil && is_font_string(&*borrow_state(state)?, id) {
        store_font_object_for_frame(state, id, Val::Nil)?;
        return Ok(0);
    }
    if stack_val(state, 2) == Val::Nil && is_font_owning_message_frame(state, id)? {
        return Err(runtime_error("Usage: self:SetFontObject(font)"));
    }
    let font_object = resolve_font_object_arg(state, stack_val(state, 2))?;
    if !bind_frame_font_source(state, id, font_object)? {
        return Ok(0);
    }
    apply_font_source_to_frame(state, id, font_object)?;
    Ok(0)
}

/// The native MessageFrame owns a Font (VERIFIED for Retail and Forever, clean-room answer 36).
fn is_font_owning_message_frame(state: &LuaState, id: u64) -> LuaResult<bool> {
    if !crate::client_profile::ACTIVE.shares_retail_12_api() {
        return Ok(false);
    }
    Ok(borrow_state(state)?.widgets.get(id).is_some_and(|frame| {
        frame.widget_type == WidgetType::MessageFrame
            && frame
                .object_type_name
                .as_deref()
                .is_none_or(|name| name == "MessageFrame")
    }))
}

/// Link the frame to `source`. A new link of an EditBox ends its local
/// overrides, and later changes of `source` reach it.
fn bind_frame_font_source(state: &mut LuaState, id: u64, source: Val) -> LuaResult<bool> {
    if is_font_owning_message_frame(state, id)? {
        return link_owned_font(state, id, source).map(|previous| previous.is_some());
    }
    if !is_edit_box(&*borrow_state(state)?, id) {
        return store_font_object_for_frame(state, id, source);
    }
    let changed = if crate::client_profile::ACTIVE.shares_retail_12_api() {
        let previous = link_owned_font(state, id, source)?;
        if let Some(previous) = previous {
            relink_font_dependent(&mut *borrow_state_mut(state)?, id, previous, source);
        }
        previous.is_some()
    } else {
        store_font_object_for_frame(state, id, source)?
    };
    if changed && let Some(frame) = borrow_state_mut(state)?.widgets.get_mut(id) {
        frame.explicit_font_properties = FontProperties::default();
    }
    Ok(changed)
}

/// Retail 12 gives an EditBox and a MessageFrame a Font object of its own, which inherits
/// `source`. Returns the previous source if the link changed.
fn link_owned_font(state: &mut LuaState, id: u64, source: Val) -> LuaResult<Option<Val>> {
    let font = get_or_create_frame_font(state, id);
    let previous = table_get_static(state, font, "__fontObject");
    if previous == source {
        return Ok(None);
    }
    link_font_source(state, font, source)?;
    Ok(Some(previous))
}

fn set_simple_html_font_object(state: &mut LuaState, id: u64) -> LuaResult<u32> {
    let text_type = val_to_string(state, stack_val(state, 2)).unwrap_or_default();
    let font_object = resolve_font_object_arg(state, stack_val(state, 3))?;
    let fields = read_font_object_fields(state, font_object);
    set_simple_html_font(
        state,
        id,
        text_type,
        fields.font,
        fields.font_size,
        fields.font_outline.map(simple_html_font_flags),
    );
    Ok(0)
}

fn resolve_font_object_arg(state: &mut LuaState, value: Val) -> LuaResult<Val> {
    match value {
        Val::Table(_) => Ok(value),
        Val::Str(_) => {
            let name = val_to_string(state, value)
                .ok_or_else(|| runtime_error("SetFontObject requires a font object"))?;
            let font_object = table_get(state, Val::Table(state.global), &name);
            matches!(font_object, Val::Table(_))
                .then_some(font_object)
                .ok_or_else(|| runtime_error("SetFontObject requires a font object"))
        }
        _ => Err(runtime_error("SetFontObject requires a font object")),
    }
}

fn simple_html_font_flags(outline: crate::widget::TextOutline) -> String {
    match outline {
        crate::widget::TextOutline::None => String::new(),
        crate::widget::TextOutline::Outline => "OUTLINE".to_string(),
        crate::widget::TextOutline::ThickOutline => "THICKOUTLINE".to_string(),
    }
}

pub(crate) fn get_font_object(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let font_object = if is_font_string(&*borrow_state(state)?, id) {
        font_object_of_font_string(state, id)
    } else {
        get_or_create_frame_font(state, id)
    };
    state.push(font_object);
    Ok(1)
}

fn get_or_create_frame_font(state: &mut LuaState, id: u64) -> Val {
    let store = get_or_create_font_object_store(state);
    let key = id.to_string();
    let font = table_get(state, store, &key);
    if !matches!(font, Val::Nil) {
        return font;
    }
    let font = create_font_object(state, None);
    table_set(state, store, &key, font);
    font
}

pub(crate) fn set_font_objects_to_try(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    for index in 2..=8 {
        let font_object = stack_val(state, index);
        if !matches!(font_object, Val::Nil) {
            store_font_object_for_frame(state, id, font_object)?;
            break;
        }
    }
    Ok(0)
}

pub(crate) fn get_unbounded_string_width(state: &mut LuaState) -> LuaResult<u32> {
    get_string_width(state)
}

pub(crate) fn get_wrapped_width(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let wrapped_width = match read_active_wrap_width(state, id) {
        Some(width) => measure_wrapped_width(state, id, width),
        None => measure_text_width(state, id),
    };
    state.push(Val::Num(wrapped_width));
    Ok(1)
}

fn read_active_wrap_width(state: &LuaState, id: u64) -> Option<f64> {
    let sim = borrow_state(state).ok()?;
    let frame = sim.widgets.get(id)?;
    (frame.word_wrap && frame.width > 0.0).then_some(f64::from(frame.width))
}

/// `SetText(text)`, then `SetWidth(0)`: the text gives the width, and the height
/// too unless the FontString has an explicit height (answer 216 d).
pub(crate) fn set_text_to_fit(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    set_text(state)?;
    store_width(state, id, 0.0, false)?;
    Ok(0)
}

pub(crate) fn scale_text_to_fit(_state: &mut LuaState) -> LuaResult<u32> {
    Ok(0)
}

pub(crate) fn apply_default_text(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let default_text = val_to_string(state, stack_val(state, 2)).unwrap_or_default();
    let mut sim = borrow_state_mut(state)?;
    if let Some(frame) = sim.widgets.get_mut_visual(id) {
        store_default_text_attrs(frame, &default_text, true);
    }
    Ok(0)
}

fn store_default_text_attrs(
    frame: &mut crate::widget::Frame,
    default_text: &str,
    mark_enabled: bool,
) {
    use crate::widget::AttributeValue;
    frame.attributes.insert(
        "__default_text".to_string(),
        AttributeValue::String(default_text.to_string()),
    );
    if mark_enabled {
        frame.attributes.insert(
            "__default_text_enabled".to_string(),
            AttributeValue::Boolean(true),
        );
    }
    if frame.text.as_deref().unwrap_or_default().is_empty() {
        frame.text = Some(default_text.to_string());
        frame.clear_string_height();
        frame
            .attributes
            .insert("__defaulted".to_string(), AttributeValue::Boolean(true));
    }
}

pub(crate) fn try_apply_default_text(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let default_text = {
        let sim = borrow_state(state)?;
        sim.widgets
            .get(id)
            .and_then(|frame| match frame.attributes.get("__default_text") {
                Some(crate::widget::AttributeValue::String(text)) => Some(text.clone()),
                _ => None,
            })
    };
    let Some(default_text) = default_text else {
        return Ok(0);
    };
    let mut sim = borrow_state_mut(state)?;
    if let Some(frame) = sim.widgets.get_mut_visual(id)
        && frame.text.as_deref().unwrap_or_default().is_empty()
    {
        frame.text = Some(default_text.clone());
        frame.clear_string_height();
        frame.attributes.insert(
            "__defaulted".to_string(),
            crate::widget::AttributeValue::Boolean(true),
        );
    }
    Ok(0)
}

#[cfg(test)]
mod tests {
    use super::{FormattedTextUpdateState, skip_matching_formatted_text};

    #[test]
    fn skip_matching_formatted_text_skips_when_text_matches_and_width_is_stable() {
        let update_state = FormattedTextUpdateState {
            text_matches: true,
            width_is_text_auto: true,
            current_width: 24.0,
        };

        assert_eq!(
            skip_matching_formatted_text(update_state, Some(24.2)),
            Some(true)
        );
    }

    #[test]
    fn skip_matching_formatted_text_requires_measurement_for_auto_width() {
        let update_state = FormattedTextUpdateState {
            text_matches: true,
            width_is_text_auto: true,
            current_width: 24.0,
        };

        assert_eq!(skip_matching_formatted_text(update_state, None), None);
    }
}
