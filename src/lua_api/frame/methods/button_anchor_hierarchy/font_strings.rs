//! FontString methods: GetFontString, SetFontString, CreateFontString.

use crate::loader::xml_color::{lua_color_name, widget_color};
use crate::lua_api::globals::create_frame::has_named_font_global;
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, extract_frame_id, frame_id_from_stack,
    frame_id_from_stack_reject_fully_locked_down, frame_id_from_stack_unrestricted, frame_ref,
    registry_table_or_create, sync_child_to_rilua, table_get, table_get_static, table_set,
    val_to_string,
};
use crate::lua_bridge::{FromStack, stack_val};
use crate::render::font::same_font_file;
use crate::widget::FontProperties;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
use std::collections::HashSet;

use super::super::text_attribute_event::refresh_text_measurements;
use super::shared::{bind_named_region_global, opt_string};
use crate::lua_api::globals::create_frame::helpers_shared::register_region;

const BUTTON_TEXT_CHILD_KEYS: [&str; 3] = ["Text", "text", "ButtonText"];
const FONT_OBJECTS_REGISTRY_KEY: &str = "__font_objects";

/// GetFontString() -> fontstring
pub(super) fn get_font_string(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    if let Some(tid) = find_existing_text_child(state, id) {
        let val = frame_ref(state, tid)?;
        state.push(val);
        return Ok(1);
    }
    create_synthetic_text_child(state, id)
}

pub(super) fn find_existing_text_child(state: &mut LuaState, id: u64) -> Option<u64> {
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

fn create_synthetic_text_child(state: &mut LuaState, id: u64) -> LuaResult<u32> {
    let fallback = {
        let sim = borrow_state(state)?;
        sim.widgets.get(id).map(|frame| {
            (
                matches!(
                    frame.widget_type,
                    crate::widget::WidgetType::Button | crate::widget::WidgetType::CheckButton
                ),
                frame.name.as_ref().map(|name| format!("{name}Text")),
                frame.text.clone(),
            )
        })
    };
    let Some((is_button, _child_name, text_value)) = fallback else {
        state.push(Val::Nil);
        return Ok(1);
    };
    let has_normal_font_object = super::buttons::has_normal_font_object(state, id);
    if !is_button || (text_value.is_none() && !has_normal_font_object) {
        state.push(Val::Nil);
        return Ok(1);
    }

    let Some(child_id) = ensure_button_text_child(state, id)? else {
        state.push(Val::Nil);
        return Ok(1);
    };
    let val = frame_ref(state, child_id)?;
    state.push(val);
    Ok(1)
}

pub(crate) fn ensure_button_text_child(state: &mut LuaState, id: u64) -> LuaResult<Option<u64>> {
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

/// SetFontString(fontstring)
pub(super) fn set_font_string(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let fontstring_val = stack_val(state, 2);
    let fs_id_opt = extract_frame_id(state, fontstring_val);
    if let Some(fs_id) = fs_id_opt {
        attach_font_string_to_button(state, id, fs_id)?;
    } else {
        let mut sim = borrow_state_mut(state)?;
        if let Some(btn) = sim.widgets.get_mut_visual(id) {
            btn.children_keys.remove("Text");
        }
    }
    Ok(0)
}

fn attach_font_string_to_button(state: &mut LuaState, id: u64, fs_id: u64) -> LuaResult<()> {
    {
        let mut sim = borrow_state_mut(state)?;
        super::super::methods_hierarchy::reparent_widget(&mut sim.widgets, fs_id, Some(id));
        if let Some(btn) = sim.widgets.get_mut_visual(id) {
            btn.children_keys.insert("Text".to_string(), fs_id);
        }
        if let Some(fs) = sim.widgets.get_mut_visual(fs_id) {
            fs.parent_key = Some("Text".to_string());
            if fs.anchors.is_empty() {
                super::super::methods_helpers::set_all_points_anchors_pub(fs, id);
                sim.widgets.add_anchor_dependent(id, fs_id);
                sim.widgets.mark_rect_dirty(fs_id);
            }
        }
    }
    let _ = sync_child_to_rilua(state, id, "Text", fs_id);
    Ok(())
}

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
    // its name, so the template gives no mixin and no point.
    let xml_template = font_template.filter(|name| !has_named_font_global(state, name));
    let child_id = create_font_string_for_parent(state, parent_id, font_template.into_iter())?;
    apply_font_string_template_mixins(state, child_id, xml_template)?;
    push_font_string(state, child_id)?;
    crate::lua_api::globals::create_frame::apply_runtime_template_chain(
        state,
        child_id,
        frame_template,
        true,
    )?;
    apply_font_template_default_point(state, child_id, parent_id, xml_template)?;
    Ok(1)
}

fn refuse_forbidden_parent(state: &mut LuaState, parent_id: u64) -> LuaResult<()> {
    let parent_forbidden = borrow_state(state)?
        .widgets
        .get(parent_id)
        .is_some_and(|frame| frame.forbidden);
    if parent_forbidden && !rilua::api::state_is_secure(state) {
        return Err(rilua::runtime_error(
            "Attempt to access forbidden object from code tainted by an AddOn",
        ));
    }
    Ok(())
}

/// Clean-room 229 (VERIFIED): a found font string template without anchors gives
/// one point on the parent, by the justification of the region.
fn apply_font_template_default_point(
    state: &mut LuaState,
    region_id: u64,
    parent_id: u64,
    inherits: Option<&str>,
) -> LuaResult<()> {
    let Some(name) = inherits else { return Ok(()) };
    if crate::xml::get_font_string_template(name).is_none()
        // The runtime path does not apply template points: add no wrong ones.
        || font_string_template_declares_points(name, &mut HashSet::new())
    {
        return Ok(());
    }
    let mut sim = borrow_state_mut(state)?;
    let region = sim.widgets.get(region_id);
    let Some(region) = region.filter(|region| region.anchors.is_empty()) else {
        return Ok(());
    };
    let point = justified_anchor_point(region.justify_h);
    super::anchors::apply_parent_point(&mut sim, region_id, parent_id, point)
}

fn justified_anchor_point(justify_h: crate::widget::TextJustify) -> crate::widget::AnchorPoint {
    use crate::widget::{AnchorPoint, TextJustify};
    match justify_h {
        TextJustify::Left => AnchorPoint::Left,
        TextJustify::Right => AnchorPoint::Right,
        TextJustify::Center => AnchorPoint::Center,
    }
}

/// Whether `name` or a template it inherits declares anchors or `setAllPoints`.
fn font_string_template_declares_points(name: &str, visited: &mut HashSet<String>) -> bool {
    if !visited.insert(name.to_string()) {
        return false;
    }
    let Some(template) = crate::xml::get_font_string_template(name) else {
        return false;
    };
    template.anchors.is_some()
        || template.set_all_points == Some(true)
        || crate::xml::xml_template_names(template.inherits.as_deref())
            .any(|parent| font_string_template_declares_points(parent, visited))
}

fn resolve_font_string_frame_template<'a>(
    state: &mut LuaState,
    name: Option<&'a str>,
) -> LuaResult<Option<&'a str>> {
    super::shared::resolve_region_frame_template(name, |name| {
        crate::xml::get_font_string_template(name).is_some() || has_named_font_global(state, name)
    })
}

/// XML loading creates regions through its native construction path, not the Lua resolver.
pub(crate) fn create_font_string_for_xml(state: &mut LuaState) -> LuaResult<u32> {
    let parent_id = frame_id_from_stack_unrestricted(state, 1)?;
    let inherits = opt_string(state, 4);
    let names = crate::xml::xml_template_names(inherits.as_deref());
    let id = create_font_string_for_parent(state, parent_id, names.clone())?;
    apply_font_string_template_mixins(state, id, names)?;
    push_font_string(state, id)?;
    Ok(1)
}

fn push_font_string(state: &mut LuaState, id: u64) -> LuaResult<()> {
    let val = frame_ref(state, id)?;
    state.push(val);
    Ok(())
}

fn create_font_string_for_parent<'a>(
    state: &mut LuaState,
    parent_id: u64,
    names: impl Iterator<Item = &'a str>,
) -> LuaResult<u64> {
    use crate::widget::{DrawLayer, Frame, WidgetType};
    let name_raw = Option::<String>::from_stack(state, 2)?;
    let name = resolve_child_name(state, name_raw, parent_id);
    let mut fontstring = Frame::new(WidgetType::FontString, name.clone(), Some(parent_id));
    if let Some(draw_layer) = opt_string(state, 3)
        .as_deref()
        .and_then(DrawLayer::from_str)
    {
        fontstring.draw_layer = draw_layer;
    }
    let inherited_font_object =
        apply_font_inherit_names(state, &mut fontstring, names, &mut HashSet::new());
    let child_id = fontstring.id;
    register_font_string(state, parent_id, fontstring)?;
    if let Some(name) = &name {
        bind_named_region_global(state, name, child_id)?;
    }
    if let Some(font_object) = inherited_font_object {
        store_font_object_for_frame(state, child_id, font_object)?;
    }
    Ok(child_id)
}

fn register_font_string(
    state: &mut LuaState,
    parent_id: u64,
    mut fontstring: crate::widget::Frame,
) -> LuaResult<()> {
    {
        let sim = borrow_state(state)?;
        let parent = sim.widgets.get(parent_id);
        fontstring.full_lockdown = sim.loading_full_lockdown;
        fontstring.forbidden = sim.loading_forbidden || parent.is_some_and(|frame| frame.forbidden);
    }
    let child_id = fontstring.id;
    register_region(state, fontstring)?;
    let mut sim = borrow_state_mut(state)?;
    sim.widgets.add_child(parent_id, child_id);
    sim.invalidate_strata_buckets();
    Ok(())
}

pub(super) fn resolve_child_name(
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

fn apply_font_inherit_names<'a>(
    state: &mut LuaState,
    fontstring: &mut crate::widget::Frame,
    names: impl IntoIterator<Item = &'a str>,
    visited: &mut HashSet<String>,
) -> Option<Val> {
    let mut inherited_font_object = None;
    for name in names {
        if name.is_empty() || !visited.insert(name.to_string()) {
            continue;
        }
        if let Some(font_object) = apply_font_object_by_name(state, fontstring, name) {
            inherited_font_object.get_or_insert(font_object);
            continue;
        }
        if let Some(template) = crate::xml::get_font_string_template(name) {
            let template_font_object =
                apply_font_string_template(state, fontstring, &template, visited);
            inherited_font_object = inherited_font_object.or(template_font_object);
        }
    }
    inherited_font_object
}

fn apply_font_object_by_name(
    state: &mut LuaState,
    fontstring: &mut crate::widget::Frame,
    name: &str,
) -> Option<Val> {
    let font_object = table_get(state, Val::Table(state.global), name);
    if !matches!(font_object, Val::Table(_)) {
        return None;
    }

    apply_font_object_fields(state, fontstring, font_object.clone());
    Some(font_object)
}

fn apply_font_string_template(
    state: &mut LuaState,
    fontstring: &mut crate::widget::Frame,
    template: &crate::xml::FontStringXml,
    visited: &mut HashSet<String>,
) -> Option<Val> {
    let mut inherited_font_object = None;
    if let Some(inherits) = template.inherits.as_deref() {
        let names = crate::xml::xml_template_names(Some(inherits));
        inherited_font_object = apply_font_inherit_names(state, fontstring, names, visited);
    }
    if let Some(font) = template.font.as_deref() {
        let names = crate::xml::xml_template_names(Some(font));
        let font_object = apply_font_inherit_names(state, fontstring, names, visited);
        inherited_font_object = inherited_font_object.or(font_object);
    }
    apply_font_string_template_fields(state, fontstring, template);
    apply_font_string_template_line_style(fontstring, template);
    apply_font_string_template_wrapping(fontstring, template);
    if let Some(bytes) = template.bytes {
        fontstring.set_text_byte_limit(bytes);
    }
    inherited_font_object
}

pub(crate) fn project_font_object_for_frame(
    state: &mut LuaState,
    frame_id: u64,
    font_object: Val,
) -> LuaResult<()> {
    store_font_object_for_frame(state, frame_id, font_object)?;
    apply_font_source_to_frame(state, frame_id, font_object)
}

pub(crate) fn apply_font_source_to_frame(
    state: &mut LuaState,
    id: u64,
    source: Val,
) -> LuaResult<()> {
    let fields = read_font_object_fields(state, source);
    apply_font_fields_to_frame(state, id, fields)
}

/// Pass a change of `properties` on a Font object to its linked FontStrings and
/// SimpleHTML text types.
pub(crate) fn update_font_dependents(
    state: &mut LuaState,
    font: Val,
    properties: FontProperties,
) -> LuaResult<()> {
    use super::super::text_attribute_event::{is_simple_html_frame, update_linked_styles};

    let Val::Table(font_ref) = font else {
        return Ok(());
    };
    let Some(dependents) = borrow_state(state)?.font_dependents.get(&font_ref).cloned() else {
        return Ok(());
    };
    let fields = read_font_object_fields(state, font).only(properties);
    for id in dependents {
        if is_simple_html_frame(state, id) {
            update_linked_styles(state, id, font, &fields);
        } else {
            apply_font_fields_to_frame(state, id, fields.clone())?;
        }
    }
    Ok(())
}

fn apply_font_fields_to_frame(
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

/// The Font object that a FontString is linked to, or nil.
pub(crate) fn font_object_of_font_string(state: &mut LuaState, id: u64) -> Val {
    let store = registry_table_or_create(state, FONT_OBJECTS_REGISTRY_KEY);
    table_get(state, store, &id.to_string())
}

/// Link a frame to a Font object, or unlink it with nil. Returns whether the link changed.
pub(crate) fn store_font_object_for_frame(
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

pub(crate) fn is_font_string(sim: &crate::lua_api::SimState, id: u64) -> bool {
    sim.widgets
        .get(id)
        .is_some_and(|frame| frame.widget_type == crate::widget::WidgetType::FontString)
}

pub(crate) fn is_edit_box(sim: &crate::lua_api::SimState, id: u64) -> bool {
    sim.widgets
        .get(id)
        .is_some_and(|frame| frame.widget_type == crate::widget::WidgetType::EditBox)
}

/// Move `frame_id` to the dependents of the Font object it is now linked to.
pub(crate) fn relink_font_dependent(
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

fn apply_font_string_template_fields(
    state: &mut LuaState,
    fontstring: &mut crate::widget::Frame,
    template: &crate::xml::FontStringXml,
) {
    apply_font_string_template_scaling(fontstring, template);
    if let Some(justify_h) = template.xml_justify_h() {
        fontstring.justify_h = crate::widget::TextJustify::from_wow_str(justify_h);
        fontstring.own_font_property(FontProperties::JUSTIFY_H);
    }
    if let Some(justify_v) = template.xml_justify_v() {
        fontstring.justify_v = crate::widget::TextJustify::from_wow_str(justify_v);
        fontstring.own_font_property(FontProperties::JUSTIFY_V);
    }
    apply_font_string_template_font(fontstring, template);
    if let Some(color) = template_color(state, template.color.as_ref(), 1.0) {
        fontstring.text_color = color;
        fontstring.own_font_property(FontProperties::TEXT_COLOR);
    }
    if let Some(shadow) = &template.shadow {
        apply_font_string_template_shadow(state, fontstring, shadow);
    }
}

/// `<FontHeight>`, `outline` and `monochrome` of a virtual template.
fn apply_font_string_template_font(
    fontstring: &mut crate::widget::Frame,
    template: &crate::xml::FontStringXml,
) {
    if let Some(height) = template
        .font_height
        .as_ref()
        .and_then(|font_height| font_height.value())
    {
        fontstring.load_font_size(height as f32);
        fontstring.own_font_property(FontProperties::FONT);
    }
    if let Some(flags) = template.xml_font_flags() {
        fontstring.font_flags = crate::widget::FontFlags::from_wow_str(&flags);
        fontstring.font_outline = fontstring.font_flags.outline();
        fontstring.own_font_property(FontProperties::FONT);
    }
}

/// The state that `SetWordWrap` and `SetMaxLines` write for an XML instance.
fn apply_font_string_template_wrapping(
    fontstring: &mut crate::widget::Frame,
    template: &crate::xml::FontStringXml,
) {
    if let Some(word_wrap) = template.word_wrap {
        fontstring.word_wrap = word_wrap;
    }
    if let Some(max_lines) = template.max_lines {
        fontstring.max_lines = max_lines;
    }
}

fn apply_font_string_template_line_style(
    fontstring: &mut crate::widget::Frame,
    template: &crate::xml::FontStringXml,
) {
    if let Some(spacing) = template.spacing {
        fontstring.text_line_spacing = fontstring.stored_line_spacing(spacing);
        fontstring.own_font_property(FontProperties::SPACING);
    }
    if let Some(indented) = template.indented {
        fontstring.indented_word_wrap = indented;
        fontstring.own_font_property(FontProperties::INDENTED_WORD_WRAP);
    }
}

fn apply_font_string_template_shadow(
    state: &mut LuaState,
    fontstring: &mut crate::widget::Frame,
    shadow: &crate::xml::ShadowXml,
) {
    fontstring.shadow_offset = shadow.stored_offset();
    if shadow.color.is_none() {
        fontstring.shadow_color = crate::widget::Color::new(0.0, 0.0, 0.0, 1.0);
    } else if let Some(color) = template_color(state, shadow.color.as_ref(), 0.0) {
        fontstring.shadow_color = color;
    }
    fontstring.own_font_property(FontProperties::SHADOW);
}

fn apply_font_string_template_scaling(
    fontstring: &mut crate::widget::Frame,
    template: &crate::xml::FontStringXml,
) {
    if let Some(enabled) = template.smooth_scaling {
        fontstring.set_smooth_scaling(enabled);
    }
    if crate::client_profile::HAS_FONT_STRING_SCALE_ANIMATION_MODE
        && let Some(mode) = template.xml_scale_animation_mode()
    {
        fontstring.font_string_scale_animation_mode = mode;
    }
}

fn template_color(
    state: &mut LuaState,
    color: Option<&crate::xml::ColorXml>,
    missing_rgb: f32,
) -> Option<crate::widget::Color> {
    let color = color?;
    if let Some(name) = lua_color_name(color) {
        return named_color(state, name);
    }
    Some(widget_color(color, missing_rgb))
}

fn named_color(state: &mut LuaState, name: &str) -> Option<crate::widget::Color> {
    let (r, g, b, a) = crate::lua_api::global_colors::global_color_rgba(state, name)?;
    Some(crate::widget::Color::new(
        r as f32, g as f32, b as f32, a as f32,
    ))
}

fn apply_font_string_template_mixins<'a>(
    state: &mut LuaState,
    child_id: u64,
    names: impl IntoIterator<Item = &'a str>,
) -> LuaResult<()> {
    let mixins = crate::xml::collect_font_string_mixins_for_names(names, None);
    if mixins.is_empty() {
        return Ok(());
    }

    // A template's mixin does not take the caller's source; a tagged field of
    // the mixin still spreads its tag.
    crate::loader::stack_taint::with_source(state, None, |state| {
        crate::lua_api::globals::create_frame::apply_frame_mixins(
            state,
            child_id,
            Some(&mixins.join(",")),
        )
    })
}

pub(crate) fn apply_font_object_fields(
    state: &mut LuaState,
    fontstring: &mut crate::widget::Frame,
    font_object: Val,
) {
    let fields = read_font_object_fields(state, font_object)
        .only(fontstring.explicit_font_properties.complement());
    apply_font_object_snapshot(fontstring, &fields);
}

#[derive(Clone)]
pub(crate) struct FontObjectFields {
    pub(crate) font: Option<String>,
    pub(crate) font_size: Option<f32>,
    pub(crate) spacing: Option<f32>,
    pub(crate) font_outline: Option<crate::widget::TextOutline>,
    pub(crate) font_flags: Option<crate::widget::FontFlags>,
    pub(crate) justify_h: Option<crate::widget::TextJustify>,
    pub(crate) justify_v: Option<crate::widget::TextJustify>,
    pub(crate) text_color: Option<crate::widget::Color>,
    pub(crate) shadow_color: Option<crate::widget::Color>,
    pub(crate) shadow_offset: Option<(f32, f32)>,
    pub(crate) indented_word_wrap: Option<bool>,
}

impl FontObjectFields {
    pub(crate) fn only(mut self, properties: FontProperties) -> Self {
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

pub(crate) fn read_font_object_fields(state: &mut LuaState, font_object: Val) -> FontObjectFields {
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

pub(crate) fn apply_font_object_snapshot(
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
