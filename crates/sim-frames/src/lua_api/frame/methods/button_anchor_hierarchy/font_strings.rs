//! FontString methods: GetFontString, SetFontString, CreateFontString.

use super::shared::{bind_named_region_global, opt_string};
use crate::loader::xml_color::{lua_color_name, widget_color};
use crate::lua_api::globals::create_frame::has_named_font_global;
use crate::lua_api::globals::create_frame::helpers_shared::register_region;
use crate::lua_api::methods::borrow_state;
use crate::lua_api::methods::borrow_state_mut;
use crate::lua_api::methods::extract_frame_id;
use crate::lua_api::methods::frame_id_from_stack;
use crate::lua_api::methods::frame_id_from_stack_unrestricted;
use crate::lua_api::methods::frame_ref;
use crate::lua_api::methods::registry_table_or_create;
use crate::lua_api::methods::sync_child_to_rilua;
use crate::lua_api::methods::table_get;
use crate::lua_bridge::{FromStack, stack_val};
use crate::widget::FontProperties;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
use sim_base::lua_api::frame::methods::button_anchor_hierarchy::font_strings::FONT_OBJECTS_REGISTRY_KEY;
pub(crate) use sim_base::lua_api::frame::methods::button_anchor_hierarchy::font_strings::FontObjectFields;
use sim_base::lua_api::frame::methods::button_anchor_hierarchy::font_strings::apply_font_fields_to_frame;
pub(crate) use sim_base::lua_api::frame::methods::button_anchor_hierarchy::font_strings::apply_font_object_snapshot;
pub(crate) use sim_base::lua_api::frame::methods::button_anchor_hierarchy::font_strings::apply_font_source_to_frame;
pub(crate) use sim_base::lua_api::frame::methods::button_anchor_hierarchy::font_strings::ensure_button_text_child;
pub(super) use sim_base::lua_api::frame::methods::button_anchor_hierarchy::font_strings::find_existing_text_child;
pub(crate) use sim_base::lua_api::frame::methods::button_anchor_hierarchy::font_strings::is_edit_box;
pub(crate) use sim_base::lua_api::frame::methods::button_anchor_hierarchy::font_strings::is_font_string;
pub(crate) use sim_base::lua_api::frame::methods::button_anchor_hierarchy::font_strings::project_font_object_for_frame;
pub(crate) use sim_base::lua_api::frame::methods::button_anchor_hierarchy::font_strings::read_font_object_fields;
pub(crate) use sim_base::lua_api::frame::methods::button_anchor_hierarchy::font_strings::relink_font_dependent;
pub(super) use sim_base::lua_api::frame::methods::button_anchor_hierarchy::font_strings::resolve_child_name;
pub(crate) use sim_base::lua_api::frame::methods::button_anchor_hierarchy::font_strings::store_font_object_for_frame;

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

pub fn refuse_forbidden_parent(state: &mut LuaState, parent_id: u64) -> LuaResult<()> {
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

pub fn resolve_font_string_frame_template<'a>(
    state: &mut LuaState,
    name: Option<&'a str>,
) -> LuaResult<Option<&'a str>> {
    super::shared::resolve_region_frame_template(name, |name| {
        crate::xml::get_font_string_template(name).is_some() || has_named_font_global(state, name)
    })
}

/// XML loading creates regions through its native construction path, not the Lua resolver.
pub fn create_font_string_for_xml(state: &mut LuaState) -> LuaResult<u32> {
    let parent_id = frame_id_from_stack_unrestricted(state, 1)?;
    let inherits = opt_string(state, 4);
    let names = crate::xml::xml_template_names(inherits.as_deref());
    let id = create_font_string_for_parent(state, parent_id, names)?;
    push_font_string(state, id)?;
    Ok(1)
}

pub fn push_font_string(state: &mut LuaState, id: u64) -> LuaResult<()> {
    let val = frame_ref(state, id)?;
    state.push(val);
    Ok(())
}

pub fn create_font_string_for_parent<'a>(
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
        apply_font_inherit_names(state, &mut fontstring, names, &mut Vec::new());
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
    fontstring.full_lockdown = borrow_state(state)?.loading_full_lockdown;
    let child_id = fontstring.id;
    register_region(state, fontstring)?;
    let mut sim = borrow_state_mut(state)?;
    sim.widgets.add_child(parent_id, child_id);
    sim.invalidate_strata_buckets();
    Ok(())
}

fn apply_font_inherit_names<'a>(
    state: &mut LuaState,
    fontstring: &mut crate::widget::Frame,
    names: impl IntoIterator<Item = &'a str>,
    path: &mut Vec<String>,
) -> Option<Val> {
    let mut inherited_font_object = None;
    let mut list_has_font = false;
    for name in names {
        if name.is_empty() {
            continue;
        }
        // Clean-room 477 (VERIFIED): only the first Font object of a list counts.
        if list_has_font && has_named_font_global(state, name) {
            continue;
        }
        if let Some(font_object) = apply_font_object_by_name(state, fontstring, name) {
            list_has_font = true;
            inherited_font_object.get_or_insert(font_object);
            continue;
        }
        let template_font_object = apply_named_font_string_template(state, fontstring, name, path);
        inherited_font_object = inherited_font_object.or(template_font_object);
    }
    inherited_font_object
}

/// Two names of a list can share a base; it applies for each (clean-room answer 478, Q1). Only a
/// name in `path` is a cycle.
fn apply_named_font_string_template(
    state: &mut LuaState,
    fontstring: &mut crate::widget::Frame,
    name: &str,
    path: &mut Vec<String>,
) -> Option<Val> {
    let key = name.to_ascii_lowercase();
    if path.contains(&key) {
        return None;
    }
    let template = crate::xml::get_font_string_template(name)?;
    path.push(key);
    let font_object = apply_font_string_template(state, fontstring, &template, path);
    path.pop();
    font_object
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
    path: &mut Vec<String>,
) -> Option<Val> {
    let mut inherited_font_object = None;
    if let Some(inherits) = template.inherits.as_deref() {
        let names = crate::xml::xml_template_names(Some(inherits));
        inherited_font_object = apply_font_inherit_names(state, fontstring, names, path);
    }
    if let Some(font) = template.font.as_deref() {
        let names = crate::xml::xml_template_names(Some(font));
        let font_object = apply_font_inherit_names(state, fontstring, names, path);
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

/// The Font object that a FontString is linked to, or nil.
pub(crate) fn font_object_of_font_string(state: &mut LuaState, id: u64) -> Val {
    let store = registry_table_or_create(state, FONT_OBJECTS_REGISTRY_KEY);
    table_get(state, store, &id.to_string())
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

pub(crate) fn apply_font_object_fields(
    state: &mut LuaState,
    fontstring: &mut crate::widget::Frame,
    font_object: Val,
) {
    let fields = read_font_object_fields(state, font_object)
        .only(fontstring.explicit_font_properties.complement());
    apply_font_object_snapshot(fontstring, &fields);
}
