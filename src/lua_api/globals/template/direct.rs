//! Direct Rust property setters for frame creation.
//!
//! These functions bypass Lua compilation to set frame properties directly
//! on the Rust Frame struct, avoiding the ~30-50µs overhead per `lua.load().exec()`
//! call. Used during template application and XML frame loading.

use crate::client_profile::ClientProfile;
use crate::lua_api::SimState;
mod editbox;
mod frame_level;

pub use editbox::apply_xml_editbox_attributes;
mod message_frame;
mod xml_region_anchor;

pub use message_frame::apply_xml_message_frame_attributes;

pub(crate) use xml_region_anchor::{relative_frame_for_xml, relative_key_for_xml};

pub use frame_level::{apply_xml_frame_level, apply_xml_frame_strata};

use crate::widget::AnchorPoint;
use crate::xml::{AnchorXml, FrameXml};
use std::cell::RefCell;
use std::rc::Rc;

/// Set a single anchor point on a frame.
pub(super) fn set_single_anchor(
    state: &mut SimState,
    frame_id: u64,
    anchor: &AnchorXml,
    name_parent: &str,
) {
    let Some((point, relative_point)) = anchor_points(anchor) else {
        return;
    };
    let relative_to_id = match anchor_binding(state, frame_id, anchor, name_parent) {
        Ok(target) => target,
        Err(reason) => {
            warn_anchor_binding_failure(state, frame_id, &reason);
            return;
        }
    };
    if anchor_would_create_cycle(state, frame_id, relative_to_id) {
        return;
    }

    set_frame_anchor(
        state,
        frame_id,
        (point, relative_point),
        relative_to_id,
        anchor_offset(anchor),
    );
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
    state: &SimState,
    frame_id: u64,
    anchor: &AnchorXml,
    name_parent: &str,
) -> Result<Option<u64>, String> {
    if let Some(relative) = anchor.relative_to.as_deref() {
        return bind_named_relative(state, frame_id, relative, name_parent).map(Some);
    }
    match anchor.relative_key.as_deref() {
        Some(key) => relative_key_target(state, frame_id, key).map(Some),
        None => Ok(state
            .widgets
            .get(frame_id)
            .and_then(|frame| frame.parent_id)),
    }
}

/// Target of an XML `relativeKey`, looked up once, when the anchor is
/// processed (VERIFIED for Retail, clean-room 176).
fn relative_key_target(state: &SimState, frame_id: u64, key: &str) -> Result<u64, String> {
    if !starts_with_parent_key(key) {
        return Err(format!("anchored to itself: {key}"));
    }
    last_resolved_key_object(state, frame_id, key)
        .ok_or_else(|| format!("Couldn't find relative key: {key}"))
}

pub(crate) fn starts_with_parent_key(key: &str) -> bool {
    let bytes = key.as_bytes();
    bytes.len() >= 7
        && bytes[0] == b'$'
        && bytes[1].eq_ignore_ascii_case(&b'p')
        && bytes[2].eq_ignore_ascii_case(&b'a')
        && bytes[3].eq_ignore_ascii_case(&b'r')
        && bytes[4].eq_ignore_ascii_case(&b'e')
        && bytes[5].eq_ignore_ascii_case(&b'n')
        && bytes[6].eq_ignore_ascii_case(&b't')
}

/// Walk a `$parent...` key and keep the last object that resolves: a missing
/// part ends the walk. A part that returns to the frame itself also ends it.
/// `None` when the frame has no parent.
fn last_resolved_key_object(state: &SimState, frame_id: u64, key: &str) -> Option<u64> {
    let mut resolved = state.widgets.get(frame_id)?.parent_id?;
    // The first part is the parent, which `resolved` holds already.
    for segment in key.split('.').filter(|part| !part.is_empty()).skip(1) {
        let next = state.widgets.get(resolved).and_then(|object| {
            if starts_with_parent_key(segment) {
                object.parent_id
            } else {
                object.children_keys.get(segment).copied()
            }
        });
        match next {
            Some(id) if id != frame_id => resolved = id,
            _ => break,
        }
    }
    Some(resolved)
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
/// Matches Lua `SetAllPoints(true)`: stores `relative_to_id = None` (implicit parent)
/// and does NOT add anchor dependents (the layout system uses parent implicitly).
fn set_all_points_inner(state: &mut SimState, frame_id: u64) {
    // Remove old anchor dependents
    state.widgets.remove_all_anchor_dependents_for(frame_id);

    let parent_id = state.widgets.get(frame_id).and_then(|f| f.parent_id);
    if let Some(frame) = state.widgets.get_mut_visual(frame_id) {
        frame.clear_all_points();
        frame.set_point(
            AnchorPoint::TopLeft,
            parent_id.map(|p| p as usize),
            AnchorPoint::TopLeft,
            0.0,
            0.0,
        );
        frame.set_point(
            AnchorPoint::BottomRight,
            parent_id.map(|p| p as usize),
            AnchorPoint::BottomRight,
            0.0,
            0.0,
        );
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

/// Set top-level show ordering directly.
pub fn set_toplevel(state: &Rc<RefCell<SimState>>, frame_id: u64, toplevel: bool) {
    state.borrow_mut().set_frame_toplevel(frame_id, toplevel);
}

/// Set enableMouse directly.
pub fn enable_mouse(state: &Rc<RefCell<SimState>>, frame_id: u64, enable: bool) {
    let mut s = state.borrow_mut();
    s.change_hit_grid_input(frame_id, |frame| frame.set_mouse_enabled(enable));
}

/// Set hit rect insets directly.
pub fn set_hit_rect_insets(
    state: &Rc<RefCell<SimState>>,
    frame_id: u64,
    left: f32,
    right: f32,
    top: f32,
    bottom: f32,
) {
    let mut s = state.borrow_mut();
    if let Some(frame) = s.widgets.get_mut(frame_id) {
        frame.hit_rect_insets = (left, right, top, bottom);
    }
}

/// Set clamped to screen directly.
pub fn set_clamped_to_screen(state: &Rc<RefCell<SimState>>, frame_id: u64, clamped: bool) {
    let mut s = state.borrow_mut();
    if let Some(frame) = s.widgets.get_mut(frame_id) {
        frame.clamped_to_screen = clamped;
    }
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

/// Resolve and apply anchors from template chain + instance XML.
///
/// `name_parent` is the text that `$parent` had in the name of this frame and
/// its siblings. The tree cannot tell it: below an unnamed owner, inline
/// children and template children can have different texts.
pub fn apply_xml_anchors(
    state: &Rc<RefCell<SimState>>,
    frame_id: u64,
    frame: &FrameXml,
    inherits: &str,
    name_parent: &str,
) {
    if let Some(anchors) = frame.anchors() {
        let mut s = state.borrow_mut();
        for anchor in &anchors.anchors {
            set_single_anchor(&mut s, frame_id, anchor, name_parent);
        }
    } else if !inherits.is_empty() {
        // No direct anchors — most derived template with anchors wins
        let chain = crate::xml::get_template_chain(inherits);
        for entry in chain.iter().rev() {
            if let Some(anchors) = entry.frame.anchors() {
                let mut s = state.borrow_mut();
                for anchor in &anchors.anchors {
                    set_single_anchor(&mut s, frame_id, anchor, name_parent);
                }
                break;
            }
        }
    }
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
        state.borrow_mut().set_frame_visible(frame_id, !hidden);
    }
}

/// Apply `toplevel`: the last applied explicit value wins, `false` included.
pub fn apply_xml_toplevel(
    state: &Rc<RefCell<SimState>>,
    frame_id: u64,
    frame: &FrameXml,
    inherits: &str,
) {
    if let Some(toplevel) = resolve_xml_flag(frame, inherits, |xml| xml.toplevel) {
        set_toplevel(state, frame_id, toplevel);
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

/// Resolve and apply enableMouse from template chain + instance XML.
pub fn apply_xml_enable_mouse(
    state: &Rc<RefCell<SimState>>,
    frame_id: u64,
    frame: &FrameXml,
    inherits: &str,
) {
    let mut em = frame.enable_mouse;
    if em.is_none() && !inherits.is_empty() {
        for entry in &*crate::xml::get_template_chain(inherits) {
            if let Some(e) = entry.frame.enable_mouse {
                em = Some(e);
            }
        }
    }
    if let Some(enabled) = em {
        enable_mouse(state, frame_id, enabled);
    }
}

/// Apply the motion-only input attribute without changing mouse click input.
pub(crate) fn apply_xml_enable_mouse_motion(
    state: &Rc<RefCell<SimState>>,
    frame_id: u64,
    frame: &FrameXml,
    inherits: &str,
) {
    let enabled = frame.enable_mouse_motion.or_else(|| {
        if inherits.is_empty() {
            return None;
        }
        crate::xml::get_template_chain(inherits)
            .iter()
            .rev()
            .find_map(|entry| entry.frame.enable_mouse_motion)
    });
    let Some(enabled) = enabled else { return };
    state
        .borrow_mut()
        .change_hit_grid_input(frame_id, |frame| frame.mouse_motion_enabled = enabled);
}

/// An XML wheel script enables wheel input by default. Explicit opt-out leaves
/// the input flag alone, including when a template already enabled it.
pub(crate) fn apply_xml_mouse_wheel_script(
    state: &Rc<RefCell<SimState>>,
    frame_id: u64,
    scripts: &crate::xml::ScriptsXml,
) {
    let Some(script) = scripts.on_mouse_wheel.last() else {
        return;
    };
    if script.auto_enable_input == Some(false)
        || crate::loader::helpers::script_clears_handler(script)
    {
        return;
    }
    let mut state = state.borrow_mut();
    if let Some(frame) = state.widgets.get_mut(frame_id)
        && !frame.mouse_wheel_enabled
    {
        frame.mouse_wheel_enabled = true;
        state.queue_hit_grid_eligibility_change(frame_id);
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
    let buttons = registration
        .split(',')
        .map(str::trim)
        .filter(|button| !button.is_empty())
        .map(str::to_owned)
        .collect();
    if let Some(frame) = state.borrow_mut().widgets.get_mut(frame_id) {
        frame.registered_click_buttons = buttons;
    }
}

/// Resolve and apply enableKeyboard from template chain + instance XML.
pub fn apply_xml_enable_keyboard(
    state: &Rc<RefCell<SimState>>,
    frame_id: u64,
    frame: &FrameXml,
    inherits: &str,
) {
    let mut enabled = frame.enable_keyboard;
    if enabled.is_none() && !inherits.is_empty() {
        for entry in &*crate::xml::get_template_chain(inherits) {
            if let Some(template_enabled) = entry.frame.enable_keyboard {
                enabled = Some(template_enabled);
            }
        }
    }
    if let Some(enabled) = enabled
        && let Some(frame) = state.borrow_mut().widgets.get_mut(frame_id)
    {
        frame.keyboard_enabled = enabled;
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

/// Apply `flattenRenderLayers` and `frameBuffer`, which make a render group.
/// The Wrath schema declares neither attribute, so Wrath ignores them.
pub fn apply_xml_render_group_flags(
    state: &Rc<RefCell<SimState>>,
    frame_id: u64,
    frame: &FrameXml,
    inherits: &str,
) {
    if matches!(crate::client_profile::ACTIVE, ClientProfile::Wrath) {
        return;
    }
    let flatten = resolve_xml_flag(frame, inherits, |xml| xml.flatten_render_layers);
    let buffer = resolve_xml_flag(frame, inherits, |xml| xml.frame_buffer);
    if flatten.is_some() || buffer.is_some() {
        set_render_group_flags(&mut state.borrow_mut(), frame_id, flatten, buffer);
    }
}

/// The instance value wins, else the last value in the template chain.
fn resolve_xml_flag(
    frame: &FrameXml,
    inherits: &str,
    value: fn(&FrameXml) -> Option<bool>,
) -> Option<bool> {
    value(frame).or_else(|| {
        if inherits.is_empty() {
            return None;
        }
        crate::xml::get_template_chain(inherits)
            .iter()
            .rev()
            .find_map(|entry| value(&entry.frame))
    })
}

fn set_render_group_flags(
    sim: &mut SimState,
    frame_id: u64,
    flatten: Option<bool>,
    buffer: Option<bool>,
) {
    let Some(frame) = sim.widgets.get_mut(frame_id) else {
        return;
    };
    let flatten = flatten.unwrap_or(frame.flattens_render_layers);
    let buffer = buffer.unwrap_or(frame.is_frame_buffer);
    if (frame.flattens_render_layers, frame.is_frame_buffer) == (flatten, buffer) {
        return;
    }
    frame.flattens_render_layers = flatten;
    frame.is_frame_buffer = buffer;
    // Members of another strata change their bucket, as with the Lua setters.
    sim.widgets.mark_all_visual_dirty();
    sim.invalidate_strata_buckets();
}

/// Apply hitRectInsets from instance XML (no template chain resolution).
pub fn apply_xml_hit_rect_insets(state: &Rc<RefCell<SimState>>, frame_id: u64, frame: &FrameXml) {
    if let Some(insets) = frame.hit_rect_insets() {
        set_hit_rect_insets(
            state,
            frame_id,
            insets.left(),
            insets.right(),
            insets.top(),
            insets.bottom(),
        );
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

/// Resolve and apply clampedToScreen from template chain + instance XML.
pub fn apply_xml_clamped_to_screen(
    state: &Rc<RefCell<SimState>>,
    frame_id: u64,
    frame: &FrameXml,
    inherits: &str,
) {
    let mut clamped = frame.clamped_to_screen;
    if clamped.is_none() && !inherits.is_empty() {
        for entry in &*crate::xml::get_template_chain(inherits) {
            if let Some(c) = entry.frame.clamped_to_screen {
                clamped = Some(c);
            }
        }
    }
    if let Some(c) = clamped {
        set_clamped_to_screen(state, frame_id, c);
    }
}

/// Resolve and apply setAllPoints from template chain + instance XML.
pub fn apply_xml_set_all_points(
    state: &Rc<RefCell<SimState>>,
    frame_id: u64,
    frame: &FrameXml,
    inherits: &str,
) {
    let mut has = false;
    if !inherits.is_empty() {
        for entry in &*crate::xml::get_template_chain(inherits) {
            if entry.frame.set_all_points == Some(true) {
                has = true;
                break;
            }
        }
    }
    if frame.set_all_points == Some(true) {
        has = true;
    }
    if has {
        let mut s = state.borrow_mut();
        if let Some(frame) = s.widgets.get_mut_visual(frame_id) {
            frame.xml_set_all_points = true;
        }
        set_all_points_inner(&mut s, frame_id);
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
        crate::widget::WidgetType::StatusBar => {
            widget.statusbar_max = maximum.unwrap_or(widget.statusbar_max);
            widget.statusbar_min = minimum
                .unwrap_or(widget.statusbar_min)
                .min(widget.statusbar_max);
            widget.statusbar_value = default
                .unwrap_or(widget.statusbar_value)
                .clamp(widget.statusbar_min, widget.statusbar_max);
            widget.statusbar_interpolated_value = widget.statusbar_value;
            widget.statusbar_interpolation_target = None;
        }
        crate::widget::WidgetType::Slider => {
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

/// Resolve and apply StatusBar texture rotation from template chain + instance XML.
pub fn apply_xml_statusbar_rotation(
    state: &Rc<RefCell<SimState>>,
    frame_id: u64,
    frame: &FrameXml,
    inherits: &str,
) {
    let rotates = frame.rotates_texture.or_else(|| {
        crate::xml::get_template_chain(inherits)
            .iter()
            .rev()
            .find_map(|entry| entry.frame.rotates_texture)
    });
    if let Some(rotates) = rotates {
        let mut sim = state.borrow_mut();
        if sim
            .widgets
            .get(frame_id)
            .is_some_and(|frame| frame.widget_type == crate::widget::WidgetType::StatusBar)
        {
            crate::lua_api::frame::methods::widgets::set_statusbar_rotation(
                &mut sim, frame_id, rotates,
            );
        }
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

#[cfg(test)]
mod render_group_flag_tests {
    use super::{SimState, set_render_group_flags};
    use crate::widget::{Frame, FrameStrata, WidgetType};

    #[test]
    fn xml_group_flags_dirty_every_strata_like_the_lua_setters() {
        let mut sim = SimState::default();
        let frame = Frame::new(WidgetType::Frame, None, None);
        let id = frame.id;
        sim.widgets.register(frame);
        let _ = sim.widgets.take_render_dirty();

        set_render_group_flags(&mut sim, id, Some(true), None);

        let every_strata = (1u16 << FrameStrata::COUNT) - 1;
        assert_eq!(sim.widgets.take_render_dirty(), every_strata);
    }
}

#[cfg(test)]
#[path = "direct_tests.rs"]
mod tests;
