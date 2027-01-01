use crate::lua_api::methods::borrow_state;
use crate::lua_api::methods::borrow_state_mut;
use crate::lua_api::methods::registry_table_or_create;
use crate::lua_api::methods::sync_child_to_rilua;
use crate::lua_api::methods::table_get;
use crate::lua_api::methods::table_get_static;
use crate::lua_api::methods::table_set;
use crate::lua_api::methods::val_to_string;
use crate::render::font::same_font_file;
use crate::widget::FontProperties;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

use super::super::text_attribute_event::refresh_text_measurements;
use super::shared::bind_named_region_global;
use crate::lua_api::globals::create_frame::helpers_shared::register_region;

const BUTTON_TEXT_CHILD_KEYS: [&str; 3] = ["Text", "text", "ButtonText"];
pub const FONT_OBJECTS_REGISTRY_KEY: &str = "__font_objects";

pub fn find_existing_text_child(state: &mut LuaState, id: u64) -> Option<u64> {
    let sim = borrow_state(state).ok()?;
    if let Some(frame) = sim.widgets.get(id) {
        for key in BUTTON_TEXT_CHILD_KEYS {
            if let Some(child_id) = frame.children_keys.get(key).copied() {
                return Some(child_id);
            }
        }
        for key in BUTTON_TEXT_CHILD_KEYS {
            if let Some(child_id) = find_child_by_parent_key(&sim, frame.children.as_slice(), key) {
                return Some(child_id);
            }
        }
    }
    let fallback_name = sim.widgets.get(id)?.name.as_ref()?.to_string() + "Text";
    let child_id = sim.widgets.get_id_by_name(&fallback_name)?;
    let child = sim.widgets.get(child_id)?;
    if child.parent_id == Some(id) && child.widget_type == crate::widget::WidgetType::FontString {
        Some(child_id)
    } else {
        None
    }
}

fn find_child_by_parent_key(
    sim: &crate::lua_api::state::SimState,
    children: &[u64],
    key: &str,
) -> Option<u64> {
    children.iter().copied().find(|child_id| {
        sim.widgets.get(*child_id).is_some_and(|child| {
            child.widget_type == crate::widget::WidgetType::FontString
                && child.parent_key.as_deref() == Some(key)
        })
    })
}

pub fn ensure_button_text_child(state: &mut LuaState, id: u64) -> LuaResult<Option<u64>> {
    if let Some(tid) = find_existing_text_child(state, id) {
        return Ok(Some(tid));
    }

    let Some((child_name, text_value)) = button_text_child_seed(state, id)? else {
        return Ok(None);
    };

    let child_id = register_font_string_child(state, id, child_name, text_value)?;
    let _ = sync_child_to_rilua(state, id, "Text", child_id);
    // The text gives the region its size.
    refresh_text_measurements(state, child_id);
    Ok(Some(child_id))
}

/// The name and text of a new "Text" child, `None` when `id` is not a button.
fn button_text_child_seed(
    state: &LuaState,
    id: u64,
) -> LuaResult<Option<(Option<String>, Option<String>)>> {
    let sim = borrow_state(state)?;
    let button = sim.widgets.get(id).filter(|frame| {
        matches!(
            frame.widget_type,
            crate::widget::WidgetType::Button | crate::widget::WidgetType::CheckButton
        )
    });
    Ok(button.map(|frame| {
        let name = frame.name.as_ref().map(|name| format!("{name}Text"));
        (name, frame.text.clone())
    }))
}

fn register_font_string_child(
    state: &mut LuaState,
    id: u64,
    child_name: Option<String>,
    text_value: Option<String>,
) -> LuaResult<u64> {
    use crate::widget::{Frame, WidgetType};
    let mut font_string = Frame::new(WidgetType::FontString, child_name, Some(id));
    font_string.parent_key = Some("Text".to_string());
    if let Some(text_value) = text_value {
        font_string.text_stripped = Some(crate::render::strip_wow_markup(&text_value));
        font_string.text = Some(text_value);
    }
    anchor_button_text(&mut font_string, id);
    let child_id = font_string.id;
    let child_global_name = font_string.name.clone();

    register_region(state, font_string)?;
    let mut sim = borrow_state_mut(state)?;
    sim.widgets.add_child(id, child_id);
    if let Some(button) = sim.widgets.get_mut_visual(id) {
        button.children_keys.insert("Text".to_string(), child_id);
    }
    sim.invalidate_strata_buckets();
    drop(sim);
    if let Some(child_global_name) = child_global_name {
        bind_named_region_global(state, &child_global_name, child_id)?;
    }
    Ok(child_id)
}

/// The one anchor a Button gives its own FontString: LEFT, CENTER or RIGHT from
/// justifyH, and no size, so the Button edges do not cut the text (clean-room
/// answer 206, 7a).
fn anchor_button_text(font_string: &mut crate::widget::Frame, button_id: u64) {
    use crate::widget::{Anchor, AnchorPoint, TextJustify};
    let point = match font_string.justify_h {
        TextJustify::Left => AnchorPoint::Left,
        TextJustify::Center => AnchorPoint::Center,
        TextJustify::Right => AnchorPoint::Right,
    };
    font_string.anchors = vec![Anchor {
        point,
        relative_to_id: Some(button_id as usize),
        relative_point: point,
        x_offset: 0.0,
        y_offset: 0.0,
    }];
}

/// Anchor a new Button FontString again, after its font object set justifyH.
pub(super) fn anchor_new_button_text(
    state: &mut LuaState,
    button_id: u64,
    child_id: u64,
) -> LuaResult<()> {
    let mut sim = borrow_state_mut(state)?;
    if let Some(font_string) = sim.widgets.get_mut_visual(child_id) {
        anchor_button_text(font_string, button_id);
        sim.widgets.mark_rect_dirty(child_id);
    }
    Ok(())
}

pub fn resolve_child_name(
    state: &mut LuaState,
    name_raw: Option<String>,
    parent_id: u64,
) -> Option<String> {
    name_raw.map(|n| {
        let sim = borrow_state(state).ok();
        if let Some(sim) = sim {
            crate::lua_api::globals::create_frame::expand_parent_name(&sim, Some(parent_id), &n)
                .into_owned()
        } else {
            n
        }
    })
}

pub fn project_font_object_for_frame(
    state: &mut LuaState,
    frame_id: u64,
    font_object: Val,
) -> LuaResult<()> {
    store_font_object_for_frame(state, frame_id, font_object)?;
    apply_font_source_to_frame(state, frame_id, font_object)
}

pub fn apply_font_source_to_frame(state: &mut LuaState, id: u64, source: Val) -> LuaResult<()> {
    let fields = read_font_object_fields(state, source);
    apply_font_fields_to_frame(state, id, fields)
}

pub fn apply_font_fields_to_frame(
    state: &mut LuaState,
    id: u64,
    fields: FontObjectFields,
) -> LuaResult<()> {
    use super::super::text_attribute_event::refresh_after_measurement_input_change;

    let mut sim = borrow_state_mut(state)?;
    let Some(frame) = sim.widgets.get_mut(id) else {
        return Ok(());
    };
    let fields = fields.only(frame.explicit_font_properties.complement());
    if !font_object_snapshot_changes_frame(frame, &fields) {
        return Ok(());
    }
    let change = font_object_measurement_change(frame, &fields);
    apply_font_object_snapshot(frame, &fields);
    sim.widgets.mark_visual_dirty(id);
    drop(sim);
    if let Some(change) = change {
        refresh_after_measurement_input_change(state, id, change);
    }
    Ok(())
}

/// Link a frame to a Font object, or unlink it with nil. Returns whether the link changed.
pub fn store_font_object_for_frame(
    state: &mut LuaState,
    frame_id: u64,
    font_object: Val,
) -> LuaResult<bool> {
    let store = registry_table_or_create(state, FONT_OBJECTS_REGISTRY_KEY);
    let key = frame_id.to_string();
    let previous = table_get(state, store, &key);
    if previous == font_object {
        return Ok(false);
    }
    table_set(state, store, &key, font_object);
    let mut sim = borrow_state_mut(state)?;
    if is_font_string(&sim, frame_id) || is_edit_box(&sim, frame_id) {
        relink_font_dependent(&mut sim, frame_id, previous, font_object);
    }
    Ok(true)
}

pub fn is_font_string(sim: &crate::lua_api::SimState, id: u64) -> bool {
    sim.widgets
        .get(id)
        .is_some_and(|frame| frame.widget_type == crate::widget::WidgetType::FontString)
}

pub fn is_edit_box(sim: &crate::lua_api::SimState, id: u64) -> bool {
    sim.widgets
        .get(id)
        .is_some_and(|frame| frame.widget_type == crate::widget::WidgetType::EditBox)
}

/// Move `frame_id` to the dependents of the Font object it is now linked to.
pub fn relink_font_dependent(
    sim: &mut crate::lua_api::SimState,
    frame_id: u64,
    previous: Val,
    font_object: Val,
) {
    if let Val::Table(font) = previous
        && let Some(dependents) = sim.font_dependents.get_mut(&font)
    {
        dependents.remove(&frame_id);
        if dependents.is_empty() {
            sim.font_dependents.remove(&font);
        }
    }
    if let Val::Table(font) = font_object {
        sim.font_dependents
            .entry(font)
            .or_default()
            .insert(frame_id);
    }
}

#[derive(Clone)]
pub struct FontObjectFields {
    pub font: Option<String>,
    pub font_size: Option<f32>,
    pub spacing: Option<f32>,
    pub(crate) font_outline: Option<crate::widget::TextOutline>,
    pub font_flags: Option<crate::widget::FontFlags>,
    pub justify_h: Option<crate::widget::TextJustify>,
    pub justify_v: Option<crate::widget::TextJustify>,
    pub text_color: Option<crate::widget::Color>,
    pub shadow_color: Option<crate::widget::Color>,
    pub shadow_offset: Option<(f32, f32)>,
    pub indented_word_wrap: Option<bool>,
}

impl FontObjectFields {
    pub fn only(mut self, properties: FontProperties) -> Self {
        if !properties.contains(FontProperties::FONT) {
            self.font = None;
            self.font_size = None;
            self.font_outline = None;
            self.font_flags = None;
        }
        if !properties.contains(FontProperties::JUSTIFY_H) {
            self.justify_h = None;
        }
        if !properties.contains(FontProperties::JUSTIFY_V) {
            self.justify_v = None;
        }
        if !properties.contains(FontProperties::TEXT_COLOR) {
            self.text_color = None;
        }
        if !properties.contains(FontProperties::SHADOW) {
            self.shadow_color = None;
            self.shadow_offset = None;
        }
        if !properties.contains(FontProperties::SPACING) {
            self.spacing = None;
        }
        if !properties.contains(FontProperties::INDENTED_WORD_WRAP) {
            self.indented_word_wrap = None;
        }
        self
    }
}

pub fn read_font_object_fields(state: &mut LuaState, font_object: Val) -> FontObjectFields {
    FontObjectFields {
        font: font_field_string(state, font_object.clone(), "__fontPath", "__font"),
        font_size: font_field_number(state, font_object.clone(), "__fontHeight", "__height")
            .map(|height| height as f32),
        spacing: font_field_number(state, font_object.clone(), "__spacing", "__spacing")
            .map(|spacing| spacing as f32),
        font_outline: font_field_string(state, font_object.clone(), "__fontFlags", "__outline")
            .map(|outline| crate::widget::TextOutline::from_wow_str(&outline)),
        font_flags: font_field_string(state, font_object.clone(), "__fontFlags", "__outline")
            .map(|flags| crate::widget::FontFlags::from_wow_str(&flags)),
        justify_h: font_field_string(state, font_object.clone(), "__justifyH", "__justifyH")
            .map(|justify| crate::widget::TextJustify::from_wow_str(&justify)),
        justify_v: font_field_string(state, font_object.clone(), "__justifyV", "__justifyV")
            .map(|justify| crate::widget::TextJustify::from_wow_str(&justify)),
        text_color: read_color(state, font_object.clone(), TEXT_COLOR_FIELD_KEYS),
        shadow_color: read_color(state, font_object.clone(), SHADOW_COLOR_FIELD_KEYS),
        shadow_offset: read_shadow_offset(state, font_object),
        indented_word_wrap: Some(
            table_get_static(state, font_object, "__indentedWordWrap") == Val::Bool(true),
        ),
    }
}

const TEXT_COLOR_FIELD_KEYS: [&str; 4] = [
    "__textColorR",
    "__textColorG",
    "__textColorB",
    "__textColorA",
];

const SHADOW_COLOR_FIELD_KEYS: [&str; 4] = [
    "__shadowColorR",
    "__shadowColorG",
    "__shadowColorB",
    "__shadowColorA",
];

pub fn apply_font_object_snapshot(
    fontstring: &mut crate::widget::Frame,
    fields: &FontObjectFields,
) {
    if let Some(path) = &fields.font {
        fontstring.font = Some(path.clone());
    }
    if let Some(height) = fields.font_size {
        fontstring.load_font_size(height);
    }
    if let Some(spacing) = fields.spacing {
        fontstring.text_line_spacing = fontstring.stored_line_spacing(spacing);
    }
    if let Some(outline) = fields.font_outline {
        fontstring.font_outline = outline;
    }
    if let Some(flags) = fields.font_flags {
        fontstring.font_flags = flags;
        fontstring.font_outline = flags.outline();
    }
    apply_font_object_layout(fontstring, fields);
    apply_font_object_colors_and_shadow(fontstring, fields);
}

fn apply_font_object_layout(fontstring: &mut crate::widget::Frame, fields: &FontObjectFields) {
    if let Some(justify_h) = fields.justify_h {
        fontstring.justify_h = justify_h;
    }
    if let Some(justify_v) = fields.justify_v {
        fontstring.justify_v = justify_v;
    }
    if let Some(indented) = fields.indented_word_wrap {
        fontstring.indented_word_wrap = indented;
    }
}

fn apply_font_object_colors_and_shadow(
    fontstring: &mut crate::widget::Frame,
    fields: &FontObjectFields,
) {
    if let Some(text_color) = fields.text_color {
        fontstring.text_color = text_color;
    }
    if let Some(shadow_color) = fields.shadow_color {
        fontstring.shadow_color = shadow_color;
    }
    if let Some(shadow_offset) = fields.shadow_offset {
        fontstring.shadow_offset = shadow_offset;
    }
}

/// A FontString keeps its rectangle for a change of only the spacing or the
/// indent flag, on each client (docs/specs/rectangle-geometry-queries.md).
fn font_object_measurement_change(
    frame: &crate::widget::Frame,
    fields: &FontObjectFields,
) -> Option<super::super::text_attribute_event::MeasurementInputChange> {
    use super::super::text_attribute_event::MeasurementInputChange;

    if frame.widget_type != crate::widget::WidgetType::FontString {
        return Some(MeasurementInputChange::IntrinsicExtent);
    }
    let floor = frame.uses_item45_fontstring_measurement();
    if font_object_changes_resource(frame, fields) {
        return Some(if floor {
            MeasurementInputChange::FontResource
        } else {
            MeasurementInputChange::IntrinsicExtent
        });
    }
    // Without the auto-size floor a change of the look measures again too.
    if !floor && font_object_changes_look(frame, fields) {
        return Some(MeasurementInputChange::IntrinsicExtent);
    }
    font_object_changes_spacing(frame, fields)
        .then_some(MeasurementInputChange::HeightPreservingRect)
}

fn font_object_changes_resource(frame: &crate::widget::Frame, fields: &FontObjectFields) -> bool {
    fields.font.as_deref().is_some_and(|font| {
        let current = frame.font.as_deref();
        !current.is_some_and(|current| same_font_file(current, font))
    }) || fields
        .font_size
        .is_some_and(|size| frame.loads_font_size(size))
        || fields
            .font_flags
            .is_some_and(|flags| frame.font_flags != flags)
}

fn font_object_changes_spacing(frame: &crate::widget::Frame, fields: &FontObjectFields) -> bool {
    fields
        .spacing
        .is_some_and(|spacing| frame.text_line_spacing != frame.stored_line_spacing(spacing))
}

fn font_object_snapshot_changes_frame(
    frame: &crate::widget::Frame,
    fields: &FontObjectFields,
) -> bool {
    font_object_changes_resource(frame, fields)
        || fields
            .font
            .as_ref()
            .is_some_and(|font| frame.font.as_ref() != Some(font))
        || font_object_changes_spacing(frame, fields)
        || fields
            .indented_word_wrap
            .is_some_and(|indented| frame.indented_word_wrap != indented)
        || font_object_changes_look(frame, fields)
}

/// Changes of the outline, justification, colors and shadow.
fn font_object_changes_look(frame: &crate::widget::Frame, fields: &FontObjectFields) -> bool {
    fields
        .font_outline
        .is_some_and(|outline| frame.font_outline != outline)
        || fields
            .justify_h
            .is_some_and(|justify_h| frame.justify_h != justify_h)
        || fields
            .justify_v
            .is_some_and(|justify_v| frame.justify_v != justify_v)
        || font_object_colors_or_shadow_change(frame, fields)
}

fn font_object_colors_or_shadow_change(
    frame: &crate::widget::Frame,
    fields: &FontObjectFields,
) -> bool {
    fields
        .text_color
        .is_some_and(|color| frame.text_color != color)
        || fields
            .shadow_color
            .is_some_and(|color| frame.shadow_color != color)
        || fields
            .shadow_offset
            .is_some_and(|shadow_offset| frame.shadow_offset != shadow_offset)
}

fn font_field_string(
    state: &mut LuaState,
    table: Val,
    primary: &'static str,
    fallback: &'static str,
) -> Option<String> {
    let primary_value = table_get_static(state, table.clone(), primary);
    match primary_value {
        Val::Str(_) => val_to_string(state, primary_value),
        _ => {
            let fallback_value = table_get_static(state, table, fallback);
            val_to_string(state, fallback_value)
        }
    }
}

fn font_field_number(
    state: &mut LuaState,
    table: Val,
    primary: &'static str,
    fallback: &'static str,
) -> Option<f64> {
    match table_get_static(state, table.clone(), primary) {
        Val::Num(value) => Some(value),
        _ => match table_get_static(state, table, fallback) {
            Val::Num(value) => Some(value),
            _ => None,
        },
    }
}

fn read_color(
    state: &mut LuaState,
    table: Val,
    keys: [&'static str; 4],
) -> Option<crate::widget::Color> {
    let r = font_field_number(state, table.clone(), keys[0], keys[0])?;
    let g = font_field_number(state, table.clone(), keys[1], keys[1])?;
    let b = font_field_number(state, table.clone(), keys[2], keys[2])?;
    let a = font_field_number(state, table, keys[3], keys[3]).unwrap_or(1.0);
    Some(crate::widget::Color::new(
        r as f32, g as f32, b as f32, a as f32,
    ))
}

fn read_shadow_offset(state: &mut LuaState, table: Val) -> Option<(f32, f32)> {
    let x = font_field_number(state, table.clone(), "__shadowOffsetX", "__shadowOffsetX")?;
    let y = font_field_number(state, table, "__shadowOffsetY", "__shadowOffsetY")?;
    Some((x as f32, y as f32))
}
