//! Direct Rust property setters for frame creation.
//!
//! These functions bypass Lua compilation to set frame properties directly
//! on the Rust Frame struct, avoiding the ~30-50µs overhead per `lua.load().exec()`
//! call. Used during template application and XML frame loading.

use crate::lua_api::SimState;
pub(crate) use sim_base::lua_api::globals::template::direct::starts_with_parent_key;
pub mod editbox;
pub mod frame_level;
pub mod message_frame;
pub mod node_flags;
pub mod xml_region_anchor;
pub(crate) use node_flags::apply_node_flags;

pub use frame_level::{apply_template_node_level, apply_xml_frame_level, apply_xml_frame_strata};

use crate::lua_api::frame::methods::widgets::store_slider_step;
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, extract_frame_id, frame_ref, table_get,
};
use crate::widget::{AnchorPoint, WidgetType};
use crate::xml::{AnchorXml, FrameXml};
use rilua::LuaResult;
use rilua::vm::state::LuaState;
use std::cell::RefCell;
use std::rc::Rc;

/// Set a single anchor point on a frame.
fn set_single_anchor(
    state: &mut LuaState,
    frame_id: u64,
    anchor: &AnchorXml,
    name_parent: &str,
) -> LuaResult<()> {
    let Some((point, relative_point)) = anchor_points(anchor) else {
        return Ok(());
    };
    let binding = anchor_binding(state, frame_id, anchor, name_parent)?;
    let mut sim = borrow_state_mut(state)?;
    let relative_to_id = match binding {
        Ok(target) => target,
        Err(reason) => {
            warn_anchor_binding_failure(&mut sim, frame_id, &reason);
            return Ok(());
        }
    };
    if !anchor_would_create_cycle(&sim, frame_id, relative_to_id) {
        set_frame_anchor(
            &mut sim,
            frame_id,
            (point, relative_point),
            relative_to_id,
            anchor_offset(anchor),
        );
    }
    Ok(())
}

pub(crate) fn warn_anchor_binding_failure(state: &mut SimState, frame_id: u64, reason: &str) {
    let name = state
        .widgets
        .get(frame_id)
        .and_then(|frame| frame.name.as_deref())
        .filter(|name| !name.starts_with("__"))
        .unwrap_or("Unknown");
    state.queue_operation_warning(format!("{name}: {reason}"));
}

fn anchor_binding(
    state: &mut LuaState,
    frame_id: u64,
    anchor: &AnchorXml,
    name_parent: &str,
) -> LuaResult<Result<Option<u64>, String>> {
    if let Some(relative) = anchor.relative_to.as_deref() {
        let sim = borrow_state(state)?;
        return Ok(bind_named_relative(&sim, frame_id, relative, name_parent).map(Some));
    }
    if let Some(key) = anchor.relative_key.as_deref() {
        return Ok(relative_key_target(state, frame_id, key)?.map(Some));
    }
    let sim = borrow_state(state)?;
    Ok(Ok(sim
        .widgets
        .get(frame_id)
        .and_then(|frame| frame.parent_id)))
}

/// Target of an XML `relativeKey`, looked up once, when the anchor is
/// processed (VERIFIED for Retail, clean-room 176).
fn relative_key_target(
    state: &mut LuaState,
    frame_id: u64,
    key: &str,
) -> LuaResult<Result<u64, String>> {
    if !starts_with_parent_key(key) {
        return Ok(Err(format!("anchored to itself: {key}")));
    }
    let target = last_resolved_key_object(state, frame_id, key)?;
    Ok(target.ok_or_else(|| format!("Couldn't find relative key: {key}")))
}

/// Walk a `$parent...` key and keep the last object that resolves: a missing
/// part ends the walk. A part that returns to the frame itself also ends it.
/// `None` when the frame has no parent.
fn last_resolved_key_object(
    state: &mut LuaState,
    frame_id: u64,
    key: &str,
) -> LuaResult<Option<u64>> {
    let mut segments = key.split('.').filter(|part| !part.is_empty());
    let parent = segments
        .next()
        .map(|part| key_object(state, frame_id, part));
    let Some(mut resolved) = parent.transpose()?.flatten() else {
        return Ok(None);
    };
    for segment in segments {
        match key_object(state, resolved, segment)? {
            Some(id) if id != frame_id => resolved = id,
            _ => break,
        }
    }
    Ok(Some(resolved))
}

/// The object that one part of a `relativeKey` names: the parent, or the object in the Lua
/// field of `object`. INFERRED: a button slot of the same name does not replace the field; it
/// counts only when the field holds no object.
pub(crate) fn key_object(
    state: &mut LuaState,
    object: u64,
    segment: &str,
) -> LuaResult<Option<u64>> {
    if starts_with_parent_key(segment) {
        let sim = borrow_state(state)?;
        return Ok(sim.widgets.get(object).and_then(|frame| frame.parent_id));
    }
    let table = frame_ref(state, object)?;
    let field = table_get(state, table, segment);
    if let Some(id) = extract_frame_id(state, field) {
        return Ok(Some(id));
    }
    let sim = borrow_state(state)?;
    let keys = sim.widgets.get(object).map(|frame| &frame.children_keys);
    Ok(keys.and_then(|keys| keys.get(segment).copied()))
}

fn anchor_would_create_cycle(state: &SimState, frame_id: u64, relative_to_id: Option<u64>) -> bool {
    let Some(rel_id) = relative_to_id else {
        return false;
    };

    state.widgets.would_create_anchor_cycle(frame_id, rel_id)
}

fn set_frame_anchor(
    state: &mut SimState,
    frame_id: u64,
    (point, relative_point): (AnchorPoint, AnchorPoint),
    relative_to_id: Option<u64>,
    (offset_x, offset_y): (f32, f32),
) {
    update_anchor_dependents(state, frame_id, point, relative_to_id);
    if let Some(frame) = state.widgets.get_mut_visual(frame_id) {
        frame.set_point(
            point,
            relative_to_id.map(|id| id as usize),
            relative_point,
            offset_x,
            offset_y,
        );
    }
    state.widgets.mark_rect_dirty(frame_id);
}

fn anchor_points(anchor: &AnchorXml) -> Option<(AnchorPoint, AnchorPoint)> {
    let point_str = anchor.point.as_deref().unwrap_or("TOPLEFT");
    let relative_point_str = anchor.relative_point.as_deref().unwrap_or(point_str);
    let point = AnchorPoint::from_str(point_str)?;
    let relative_point = AnchorPoint::from_str(relative_point_str)?;
    Some((point, relative_point))
}

/// Remove old and add new anchor dependents for a point.
fn update_anchor_dependents(
    state: &mut SimState,
    frame_id: u64,
    point: AnchorPoint,
    new_target: Option<u64>,
) {
    state
        .widgets
        .release_anchor_point_dependency(frame_id, point);
    if let Some(rel_id) = new_target {
        state.widgets.add_anchor_dependent(rel_id, frame_id);
    }
}

fn bind_named_relative(
    state: &SimState,
    frame_id: u64,
    relative: &str,
    name_parent: &str,
) -> Result<u64, String> {
    match resolve_named_relative(state, frame_id, relative, name_parent) {
        Some(id) if id == frame_id => Err(format!("anchored to itself: {relative}")),
        Some(id) => Ok(id),
        None => Err(missing_relative_frame(relative)),
    }
}

/// `relative` is the attribute as written, not the expanded name.
fn missing_relative_frame(relative: &str) -> String {
    format!("Couldn't find relative frame: {relative}")
}

fn resolve_named_relative(
    state: &SimState,
    frame_id: u64,
    relative: &str,
    name_parent: &str,
) -> Option<u64> {
    use crate::lua_api::globals::create_frame::{expand_parent_name, naming_parent};
    let private = crate::loader::helpers::private_xml_children();
    if relative.eq_ignore_ascii_case("$parent") {
        let parent_id = state.widgets.get(frame_id)?.parent_id;
        return if private {
            find_named_parent(state, parent_id)
        } else {
            parent_id
        };
    }
    if !starts_with_parent_key(relative) {
        return state.widgets.get_id_by_name(relative);
    }
    if private {
        let name = expand_parent_name(state, naming_parent(state, frame_id), relative);
        return state.widgets.get_id_by_name(&name);
    }
    state
        .widgets
        .get_id_by_name(&format!("{name_parent}{}", &relative[7..]))
}

fn find_named_parent(state: &SimState, mut parent_id: Option<u64>) -> Option<u64> {
    while let Some(id) = parent_id {
        let frame = state.widgets.get(id)?;
        if frame.name.is_some() {
            return Some(id);
        }
        parent_id = frame.parent_id;
    }
    state.widgets.get_id_by_name("Top")
}

/// Inner: clear all points and fill parent with TOPLEFT+BOTTOMRIGHT anchors.
///
/// The points stay on this parent when the frame gets another one (clean-room answer 475 Q6).
fn set_all_points_inner(state: &mut SimState, frame_id: u64) {
    // Remove old anchor dependents
    state.widgets.remove_all_anchor_dependents_for(frame_id);

    let parent_id = state.widgets.get(frame_id).and_then(|f| f.parent_id);
    if let Some(frame) = state.widgets.get_mut_visual(frame_id) {
        frame.set_all_points(parent_id.map(|p| p as usize));
    }
    if let Some(parent_id) = parent_id {
        state.widgets.add_anchor_dependent(parent_id, frame_id);
    }

    state.widgets.mark_rect_dirty(frame_id);
}

/// Set frame alpha directly.
pub fn set_alpha(state: &Rc<RefCell<SimState>>, frame_id: u64, alpha: f32) {
    let clamped = alpha.clamp(0.0, 1.0);
    let mut s = state.borrow_mut();
    let parent_eff = s
        .widgets
        .get(frame_id)
        .and_then(|f| f.parent_id)
        .and_then(|pid| s.widgets.get(pid))
        .map(|p| p.effective_alpha)
        .unwrap_or(1.0);
    if let Some(frame) = s.widgets.get_mut_visual(frame_id) {
        frame.alpha = clamped;
    }
    s.widgets.propagate_effective_alpha(frame_id, parent_eff);
}

/// Set frame scale directly.
pub fn set_scale(state: &Rc<RefCell<SimState>>, frame_id: u64, scale: f32) {
    if scale <= 0.0 {
        return;
    }
    let mut s = state.borrow_mut();
    let parent_eff = s
        .widgets
        .get(frame_id)
        .and_then(|f| f.parent_id)
        .and_then(|pid| s.widgets.get(pid))
        .map(|p| p.effective_scale)
        .unwrap_or(1.0);
    if let Some(frame) = s.widgets.get_mut_visual(frame_id) {
        frame.scale = scale;
    }
    s.widgets.propagate_effective_scale(frame_id, parent_eff);
    s.widgets.mark_rect_dirty(frame_id);
}

/// Set frame ID (from XML `id` attribute) directly.
pub fn set_id(state: &Rc<RefCell<SimState>>, frame_id: u64, id: i32) {
    let mut s = state.borrow_mut();
    if let Some(frame) = s.widgets.get_mut(frame_id) {
        frame.user_id = id;
    }
}

/// Extract offset values from an anchor XML element.
fn anchor_offset(anchor: &AnchorXml) -> (f32, f32) {
    if let Some(offset) = &anchor.offset {
        let abs = offset.abs_dimension.as_ref();
        if let Some(abs) = abs {
            (abs.x.unwrap_or(0.0), abs.y.unwrap_or(0.0))
        } else {
            (offset.x.unwrap_or(0.0), offset.y.unwrap_or(0.0))
        }
    } else {
        (anchor.x.unwrap_or(0.0), anchor.y.unwrap_or(0.0))
    }
}

// --- XML-path helpers (Phase 2): resolve properties from template chain + instance ---

/// Resolve and apply size from template chain + instance XML for the XML loading path.
pub fn apply_xml_size(
    state: &Rc<RefCell<SimState>>,
    frame_id: u64,
    frame: &FrameXml,
    inherits: &str,
) {
    let mut final_width: Option<f32> = None;
    let mut final_height: Option<f32> = None;

    if !inherits.is_empty() {
        for entry in &*crate::xml::get_template_chain(inherits) {
            merge_size(&mut final_width, &mut final_height, entry.frame.size());
        }
    }
    merge_size(&mut final_width, &mut final_height, frame.size());

    if final_width.is_some() || final_height.is_some() {
        let mut s = state.borrow_mut();
        if let Some(f) = s.widgets.get_mut_visual(frame_id) {
            if let Some(width) = final_width {
                f.width = width;
                f.width_is_text_auto = false;
            }
            if let Some(height) = final_height {
                f.height = height;
            }
        }
        s.widgets.mark_rect_dirty(frame_id);
    }
}

/// Apply the points of each template of the chain, then those of the instance (clean-room answer
/// 475 Q1). A later anchor replaces the same point; the other points stay.
///
/// `name_parent` is the text that `$parent` had in the name of this frame and
/// its siblings. The tree cannot tell it: below an unnamed owner, inline
/// children and template children can have different texts.
pub fn apply_xml_points(
    state: &mut LuaState,
    frame_id: u64,
    frame: &FrameXml,
    inherits: &str,
    name_parent: &str,
) -> LuaResult<()> {
    if !inherits.is_empty() {
        for entry in &*crate::xml::get_template_chain(inherits) {
            apply_node_points(state, frame_id, &entry.frame, name_parent)?;
        }
    }
    apply_node_points(state, frame_id, frame, name_parent)
}

fn apply_node_points(
    state: &mut LuaState,
    frame_id: u64,
    node: &FrameXml,
    name_parent: &str,
) -> LuaResult<()> {
    if let Some(anchors) = node.anchors() {
        for anchor in &anchors.anchors {
            set_single_anchor(state, frame_id, anchor, name_parent)?;
        }
    } else {
        apply_node_set_all_points(&mut *borrow_state_mut(state)?, frame_id, node);
    }
    Ok(())
}

/// `setAllPoints="true"` removes all earlier points. A node with `<Anchors>` ignores it.
pub fn apply_node_set_all_points(s: &mut SimState, frame_id: u64, node: &FrameXml) {
    if node.set_all_points != Some(true) || node.anchors().is_some() {
        return;
    }
    set_all_points_inner(s, frame_id);
}

/// Resolve and apply hidden from template chain + instance XML.
pub fn apply_xml_hidden(
    state: &Rc<RefCell<SimState>>,
    frame_id: u64,
    frame: &FrameXml,
    inherits: &str,
) {
    let mut hidden = frame.hidden;
    if hidden.is_none() && !inherits.is_empty() {
        for entry in crate::xml::get_template_chain(inherits).iter().rev() {
            if let Some(h) = entry.frame.hidden {
                hidden = Some(h);
                break;
            }
        }
    }
    if let Some(hidden) = hidden {
        state
            .borrow_mut()
            .set_frame_visible_before_walk(frame_id, !hidden);
    }
}

/// Resolve and apply roleset tags from template chain + instance XML.
pub fn apply_xml_roleset(
    state: &Rc<RefCell<SimState>>,
    frame_id: u64,
    frame: &FrameXml,
    inherits: &str,
) {
    let roleset = frame.roleset.clone().or_else(|| {
        if inherits.is_empty() {
            return None;
        }
        crate::xml::get_template_chain(inherits)
            .iter()
            .find_map(|e| e.frame.roleset.clone())
    });
    let Some(roleset) = roleset else {
        return;
    };
    let names = crate::c_api::c_roleset::split_roleset_list(&roleset);
    crate::c_api::c_roleset::update_frame_rolesets(&mut state.borrow_mut(), frame_id, |rolesets| {
        *rolesets = names;
    });
}

/// Resolve and apply alpha from template chain + instance XML.
pub fn apply_xml_alpha(
    state: &Rc<RefCell<SimState>>,
    frame_id: u64,
    frame: &FrameXml,
    inherits: &str,
) {
    let mut alpha = frame.alpha;
    if alpha.is_none() && !inherits.is_empty() {
        for entry in crate::xml::get_template_chain(inherits).iter().rev() {
            if let Some(a) = entry.frame.alpha {
                alpha = Some(a);
                break;
            }
        }
    }
    if let Some(a) = alpha {
        set_alpha(state, frame_id, a);
    }
}

/// Resolve and apply scale from template chain + instance XML.
pub fn apply_xml_scale(
    state: &Rc<RefCell<SimState>>,
    frame_id: u64,
    frame: &FrameXml,
    inherits: &str,
) {
    let mut scale = frame.scale;
    if scale.is_none() && !inherits.is_empty() {
        for entry in crate::xml::get_template_chain(inherits).iter().rev() {
            if let Some(s) = entry.frame.scale {
                scale = Some(s);
                break;
            }
        }
    }
    if let Some(s) = scale {
        set_scale(state, frame_id, s);
    }
}

/// Apply the Button XML motion flag, preserving explicit false overrides.
pub fn apply_xml_motion_scripts_while_disabled(
    state: &Rc<RefCell<SimState>>,
    frame_id: u64,
    frame: &FrameXml,
    inherits: &str,
) {
    let mut enabled = None;
    for entry in &*crate::xml::get_template_chain(inherits) {
        enabled = entry.frame.motion_scripts_while_disabled.or(enabled);
    }
    enabled = frame.motion_scripts_while_disabled.or(enabled);
    if let Some(enabled) = enabled
        && let Some(frame) = state.borrow_mut().widgets.get_mut(frame_id)
    {
        frame.motion_scripts_while_disabled = enabled;
    }
}

/// Apply inherited button click registrations before frame scripts run.
pub fn apply_xml_register_for_clicks(
    state: &Rc<RefCell<SimState>>,
    frame_id: u64,
    frame: &FrameXml,
    inherits: &str,
) {
    let mut registration = None;
    for entry in &*crate::xml::get_template_chain(inherits) {
        registration = entry.frame.register_for_clicks.clone().or(registration);
    }
    registration = frame.register_for_clicks.clone().or(registration);
    let Some(registration) = registration else {
        return;
    };
    let buttons = node_flags::listed_names(&registration)
        .map(str::to_owned)
        .collect();
    if let Some(frame) = state.borrow_mut().widgets.get_mut(frame_id) {
        frame.registered_click_buttons = buttons;
    }
}

/// Apply keyboard and hyperlink propagation and hyperlink enabling,
/// base-to-derived then instance XML. Omitted attributes retain inherited
/// values; explicit false overrides true.
pub fn apply_xml_propagation_flags(
    state: &Rc<RefCell<SimState>>,
    frame_id: u64,
    frame: &FrameXml,
    inherits: &str,
) {
    let chain = crate::xml::get_template_chain(inherits);
    let (mut keyboard, mut to_parent, mut links) = (None, None, None);
    for xml in chain.iter().map(|entry| &entry.frame).chain([frame]) {
        keyboard = xml.propagate_keyboard_input.or(keyboard);
        to_parent = xml.propagate_hyperlinks_to_parent.or(to_parent);
        links = xml.hyperlinks_enabled.or(links);
    }

    if let Some(widget) = state.borrow_mut().widgets.get_mut(frame_id) {
        if let Some(enabled) = keyboard {
            widget.propagate_keyboard_input = enabled;
        }
        if let Some(enabled) = to_parent {
            widget.propagate_hyperlinks_to_parent = enabled;
        }
        if let Some(enabled) = links {
            widget.hyperlinks_enabled = enabled;
        }
    }
}

/// Resolve and apply propagateMouseInput / propagateMouseInputMask from XML.
pub fn apply_xml_propagate_mouse_input(
    state: &Rc<RefCell<SimState>>,
    frame_id: u64,
    frame: &FrameXml,
    inherits: &str,
) {
    let mut clicks = false;
    let mut motion = false;

    if !inherits.is_empty() {
        for entry in &*crate::xml::get_template_chain(inherits) {
            if let Some(spec) = entry.frame.propagate_mouse_input_mask.as_deref() {
                merge_propagate_mouse_input_spec(spec, &mut clicks, &mut motion);
            }
            if let Some(spec) = entry.frame.propagate_mouse_input.as_deref() {
                merge_propagate_mouse_input_spec(spec, &mut clicks, &mut motion);
            }
        }
    }

    if let Some(spec) = frame.propagate_mouse_input_mask.as_deref() {
        merge_propagate_mouse_input_spec(spec, &mut clicks, &mut motion);
    }
    if let Some(spec) = frame.propagate_mouse_input.as_deref() {
        merge_propagate_mouse_input_spec(spec, &mut clicks, &mut motion);
    }

    if clicks || motion {
        let mut s = state.borrow_mut();
        if let Some(widget) = s.widgets.get_mut(frame_id) {
            widget.propagate_mouse_clicks = clicks;
            widget.propagate_mouse_motion = motion;
        }
    }
}

fn merge_propagate_mouse_input_spec(propagate_spec: &str, clicks: &mut bool, motion: &mut bool) {
    for token in propagate_spec
        .split(|ch: char| ch == ',' || ch.is_ascii_whitespace())
        .filter(|token| !token.is_empty())
    {
        match token.to_ascii_lowercase().as_str() {
            "all" => {
                *clicks = true;
                *motion = true;
            }
            "clicks" => *clicks = true,
            "motion" => *motion = true,
            _ => {}
        }
    }
}

/// Resolve and apply clipChildren from template chain + instance XML.
pub fn apply_xml_clips_children(
    state: &Rc<RefCell<SimState>>,
    frame_id: u64,
    frame: &FrameXml,
    inherits: &str,
) {
    let mut clips_children = frame.clip_children;
    if clips_children.is_none() && !inherits.is_empty() {
        for entry in &*crate::xml::get_template_chain(inherits) {
            if let Some(c) = entry.frame.clip_children {
                clips_children = Some(c);
            }
        }
    }
    if let Some(clips) = clips_children
        && let Some(f) = state.borrow_mut().widgets.get_mut_visual(frame_id)
    {
        f.clips_children = clips;
    }
}

/// Apply text insets from instance XML, else from the nearest template in
/// the chain that sets them (SearchBoxTemplate's `<TextInsets left="16"/>`).
pub fn apply_xml_text_insets(
    state: &Rc<RefCell<SimState>>,
    frame_id: u64,
    frame: &FrameXml,
    inherits: &str,
) {
    let chain = (!inherits.is_empty()).then(|| crate::xml::get_template_chain(inherits));
    let insets = frame.text_insets().cloned().or_else(|| {
        chain
            .as_ref()?
            .iter()
            .rev()
            .find_map(|entry| entry.frame.text_insets().cloned())
    });
    if let Some(insets) = insets
        && let Some(frame) = state.borrow_mut().widgets.get_mut_visual(frame_id)
    {
        frame.editbox_text_insets = (insets.left(), insets.right(), insets.top(), insets.bottom());
    }
}

/// Apply `protected`: an applied `true` stays, a later `false` does not remove it.
pub fn apply_xml_protected(
    state: &Rc<RefCell<SimState>>,
    frame_id: u64,
    frame: &FrameXml,
    inherits: &str,
) {
    let protected = frame.protected == Some(true)
        || (!inherits.is_empty()
            && crate::xml::get_template_chain(inherits)
                .iter()
                .any(|entry| entry.frame.protected == Some(true)));
    if protected && let Some(f) = state.borrow_mut().widgets.get_mut_visual(frame_id) {
        f.is_protected = true;
    }
}

/// Apply frame ID from XML `id` attribute.
pub fn apply_xml_id(state: &Rc<RefCell<SimState>>, frame_id: u64, frame: &FrameXml) {
    if let Some(id) = frame.xml_id {
        set_id(state, frame_id, id);
    }
}

/// Initialize StatusBar/Slider XML values before lifecycle scripts run.
/// Each explicit attribute overrides only that attribute in the inherited chain.
pub fn apply_xml_widget_values(
    state: &Rc<RefCell<SimState>>,
    frame_id: u64,
    frame: &FrameXml,
    inherits: &str,
) {
    let chain = crate::xml::get_template_chain(inherits);
    apply_xml_value_range(state, frame_id, frame, &chain);
    let mut sim = state.borrow_mut();
    let is_slider = |frame: &crate::widget::Frame| frame.widget_type == WidgetType::Slider;
    if !sim.widgets.get(frame_id).is_some_and(is_slider) {
        return;
    }
    let nodes = || chain.iter().map(|entry| &entry.frame).chain([frame]);
    if let Some(step) = nodes().filter_map(|node| node.value_step).last() {
        // The value of the XML takes the step without a call of OnValueChanged.
        store_slider_step(&mut sim, frame_id, step);
    }
    for node in nodes() {
        if let Some(obey) = node.obey_step_on_drag
            && let Some(slider) = sim.widgets.get_mut(frame_id)
        {
            slider.slider_obey_step_on_drag = obey;
        }
    }
}

fn apply_xml_value_range(
    state: &Rc<RefCell<SimState>>,
    frame_id: u64,
    frame: &FrameXml,
    chain: &[std::sync::Arc<crate::xml::TemplateEntry>],
) {
    let minimum = frame
        .min_value
        .or_else(|| chain.iter().rev().find_map(|entry| entry.frame.min_value));
    let maximum = frame
        .max_value
        .or_else(|| chain.iter().rev().find_map(|entry| entry.frame.max_value));
    let default = frame.default_value.or_else(|| {
        chain
            .iter()
            .rev()
            .find_map(|entry| entry.frame.default_value)
    });
    if minimum.is_none() && maximum.is_none() && default.is_none() {
        return;
    }
    let mut sim = state.borrow_mut();
    let Some(widget) = sim.widgets.get_mut_visual(frame_id) else {
        return;
    };
    match widget.widget_type {
        WidgetType::StatusBar => {
            // Only both limits make a range, and only a bar with a range takes a value.
            let (Some(minimum), Some(maximum)) = (minimum, maximum) else {
                return;
            };
            widget.statusbar_has_range = true;
            widget.statusbar_max = maximum;
            widget.statusbar_min = minimum.min(maximum);
            widget.statusbar_has_value |= default.is_some();
            widget.statusbar_value = default
                .unwrap_or(widget.statusbar_value)
                .clamp(widget.statusbar_min, widget.statusbar_max);
            widget.statusbar_interpolated_value = widget.statusbar_value;
            widget.statusbar_interpolation_target = None;
            sim.widgets.mark_statusbar_fill(frame_id);
        }
        WidgetType::Slider => {
            widget.slider_max = maximum.unwrap_or(widget.slider_max);
            widget.slider_min = minimum.unwrap_or(widget.slider_min).min(widget.slider_max);
            widget.slider_value = default
                .unwrap_or(widget.slider_value)
                .clamp(widget.slider_min, widget.slider_max);
            sim.widgets.mark_rect_dirty(frame_id);
        }
        _ => {}
    }
}

/// The fill style that one StatusBar element sets; `fillStyle` is applied after `reverseFill`.
fn xml_statusbar_fill_style(xml: &FrameXml) -> Option<u8> {
    use crate::widget::statusbar_fill as fill;
    let named = xml.fill_style.as_deref().unwrap_or_default();
    match named.to_ascii_uppercase().as_str() {
        "STANDARD" => Some(fill::FILL_STANDARD),
        "STANDARDNORANGEFILL" => Some(fill::FILL_STANDARD_NO_RANGE),
        "CENTER" => Some(fill::FILL_CENTER),
        "REVERSE" => Some(fill::FILL_REVERSE),
        _ => {
            let reverse = xml.reverse_fill.as_deref().unwrap_or_default();
            (!reverse.is_empty()).then_some(fill::FILL_REVERSE)
        }
    }
}

/// Resolve and apply `rotatesTexture` and the fill style of a StatusBar. Of the templates and
/// the own element, the last one that sets a value wins.
pub fn apply_xml_statusbar_fill(
    state: &Rc<RefCell<SimState>>,
    frame_id: u64,
    frame: &FrameXml,
    inherits: &str,
) {
    let templates = crate::xml::get_template_chain(inherits);
    let elements =
        || std::iter::once(frame).chain(templates.iter().rev().map(|entry| &entry.frame));
    let rotates = elements().find_map(|xml| xml.rotates_texture);
    let style = elements().find_map(xml_statusbar_fill_style);
    let mut sim = state.borrow_mut();
    let is_bar = sim
        .widgets
        .get(frame_id)
        .is_some_and(|frame| frame.widget_type == crate::widget::WidgetType::StatusBar);
    if !is_bar {
        return;
    }
    use crate::lua_api::frame::methods::widgets;
    if let Some(rotates) = rotates {
        widgets::set_statusbar_rotation(&mut sim, frame_id, rotates);
    }
    if let Some(style) = style {
        widgets::set_statusbar_fill_style(&mut sim, frame_id, style);
    }
}

/// Resolve and apply `orientation` from template chain + instance XML.
pub fn apply_xml_orientation(
    state: &Rc<RefCell<SimState>>,
    frame_id: u64,
    frame: &FrameXml,
    inherits: &str,
) {
    let templates = crate::xml::get_template_chain(inherits);
    let orientation = frame.orientation.as_deref().or_else(|| {
        templates
            .iter()
            .rev()
            .find_map(|entry| entry.frame.orientation.as_deref())
    });
    let mut sim = state.borrow_mut();
    let Some(widget) = sim.widgets.get_mut_visual(frame_id) else {
        return;
    };
    let token = match orientation {
        Some(value) if value.eq_ignore_ascii_case("HORIZONTAL") => "HORIZONTAL",
        Some(value) if value.eq_ignore_ascii_case("VERTICAL") => "VERTICAL",
        _ if widget.widget_type == crate::widget::WidgetType::Slider => "VERTICAL",
        _ => return,
    };
    widget.slider_orientation = token.to_string();
}

/// Merge size values from a SizeXml into accumulators.
fn merge_size(
    width: &mut Option<f32>,
    height: &mut Option<f32>,
    size: Option<&crate::xml::SizeXml>,
) {
    if let Some(size) = size {
        let (x, y) = super::get_size_values(size);
        if let Some(x) = x {
            *width = Some(x);
        }
        if let Some(y) = y {
            *height = Some(y);
        }
    }
}

#[cfg(all(test, not(feature = "client-wrath")))]
mod render_group_flag_tests {
    use super::{SimState, apply_node_flags};
    use crate::widget::{Frame, FrameStrata, WidgetType};
    use crate::xml::FrameXml;

    #[test]
    fn xml_group_flags_dirty_every_strata_like_the_lua_setters() {
        let mut sim = SimState::default();
        let frame = Frame::new(WidgetType::Frame, None, None);
        let id = frame.id;
        sim.widgets.register(frame);
        let _ = sim.widgets.take_render_dirty();

        let node = FrameXml {
            flatten_render_layers: Some(true),
            ..FrameXml::default()
        };
        apply_node_flags(&mut sim, id, &node);

        let every_strata = (1u16 << FrameStrata::COUNT) - 1;
        assert_eq!(sim.widgets.take_render_dirty(), every_strata);
    }
}

#[cfg(test)]
#[path = "direct_tests.rs"]
mod tests;
