use crate::client_profile::XML_HAS_LAYOUT_FLAGS;
use crate::lua_api::SimState;
use crate::lua_api::state_frame_level::parent_frame_level;
use crate::widget::FrameStrata;
use crate::xml::FrameXml;
use std::cell::RefCell;
use std::rc::Rc;

/// Resolve and apply frame strata from template chain + instance XML.
pub fn apply_xml_frame_strata(
    state: &Rc<RefCell<SimState>>,
    frame_id: u64,
    frame: &FrameXml,
    inherits: &str,
) {
    let strata = resolve_frame_strata(frame, inherits);
    if let Some(ref strata) = strata {
        apply_resolved_frame_strata(state, frame_id, strata);
    }
    if let Some(fixed) = resolve_fixed_strata(frame, inherits).filter(|_| XML_HAS_LAYOUT_FLAGS)
        && let Some(widget) = state.borrow_mut().widgets.get_mut(frame_id)
    {
        widget.has_fixed_frame_strata = fixed;
    }
}

/// The last definition that has `fixedFrameStrata`.
fn resolve_fixed_strata(frame: &FrameXml, inherits: &str) -> Option<bool> {
    frame.fixed_frame_strata.or_else(|| {
        let chain = crate::xml::get_template_chain(inherits);
        let mut nodes = chain.iter().rev();
        nodes.find_map(|entry| entry.frame.fixed_frame_strata)
    })
}

fn resolve_frame_strata(frame: &FrameXml, inherits: &str) -> Option<String> {
    let inherited = inherited_frame_strata(inherits);
    match frame.frame_strata.as_deref() {
        Some(strata) if strata.eq_ignore_ascii_case("PARENT") && inherited.is_some() => inherited,
        Some(strata) if strata.eq_ignore_ascii_case("PARENT") => Some(strata.to_owned()),
        Some(strata) if FrameStrata::from_str(strata).is_some() => Some(strata.to_owned()),
        Some(_) | None => inherited,
    }
}

fn inherited_frame_strata(inherits: &str) -> Option<String> {
    let mut resolved = None;
    for entry in &*crate::xml::get_template_chain(inherits) {
        let Some(strata) = entry.frame.frame_strata.as_deref() else {
            continue;
        };
        if strata.eq_ignore_ascii_case("PARENT") {
            resolved.get_or_insert_with(|| strata.to_owned());
        } else if FrameStrata::from_str(strata).is_some() {
            resolved = Some(strata.to_owned());
        }
    }
    resolved
}

/// Apply the level attributes of the templates, then those of the instance.
/// Each definition is applied completely, so a level that a template fixed
/// blocks a later `frameLevel` (INFERRED from answer 393, a).
pub fn apply_xml_frame_level(
    state: &Rc<RefCell<SimState>>,
    frame_id: u64,
    frame: &FrameXml,
    inherits: &str,
) {
    let mut sim = state.borrow_mut();
    if !inherits.is_empty() {
        for entry in &*crate::xml::get_template_chain(inherits) {
            apply_level_attributes(&mut sim, frame_id, &entry.frame);
        }
    }
    apply_level_attributes(&mut sim, frame_id, frame);
}

/// The order of the client: `useParentLevel`, `frameLevel`, `fixedFrameLevel`.
/// An absent attribute changes nothing.
fn apply_level_attributes(sim: &mut SimState, frame_id: u64, xml: &FrameXml) {
    if let Some(using) = xml.use_parent_level {
        sim.set_frame_using_parent_level(frame_id, using);
    }
    if let Some(level) = xml.frame_level {
        set_xml_frame_level(sim, frame_id, level);
    }
    if let Some(fixed) = xml.fixed_frame_level {
        sim.set_frame_level_fixed(frame_id, fixed);
    }
}

fn apply_resolved_frame_strata(state: &Rc<RefCell<SimState>>, frame_id: u64, strata: &str) {
    if strata.eq_ignore_ascii_case("PARENT") {
        set_frame_strata_to_parent(state, frame_id);
    } else {
        set_frame_strata(state, frame_id, strata);
    }
}

fn set_frame_strata_to_parent(state: &Rc<RefCell<SimState>>, frame_id: u64) {
    let mut sim = state.borrow_mut();
    let parent_strata = sim
        .widgets
        .get(frame_id)
        .and_then(|frame| frame.parent_id)
        .and_then(|parent_id| sim.widgets.get(parent_id))
        .map(|parent| parent.frame_strata)
        .unwrap_or_default();
    if let Some(frame) = sim.widgets.get_mut_visual(frame_id) {
        frame.frame_strata = parent_strata;
        frame.has_fixed_frame_strata = false;
    }
    propagate_unfixed_child_strata(&mut sim, frame_id, parent_strata);
    sim.invalidate_strata_buckets();
}

/// Set frame strata directly.
fn set_frame_strata(state: &Rc<RefCell<SimState>>, frame_id: u64, strata_str: &str) {
    let Some(strata) = FrameStrata::from_str(strata_str) else {
        return;
    };
    let mut sim = state.borrow_mut();
    if let Some(frame) = sim.widgets.get_mut_visual(frame_id) {
        frame.frame_strata = strata;
        frame.has_fixed_frame_strata = false;
    }
    propagate_unfixed_child_strata(&mut sim, frame_id, strata);
    sim.invalidate_strata_buckets();
}

fn propagate_unfixed_child_strata(sim: &mut SimState, frame_id: u64, strata: FrameStrata) {
    let mut queue = sim
        .widgets
        .get(frame_id)
        .map(|frame| frame.children.clone())
        .unwrap_or_default();
    while let Some(child_id) = queue.pop() {
        let Some(child) = sim.widgets.get_mut_visual(child_id) else {
            continue;
        };
        if child.has_fixed_frame_strata {
            continue;
        }
        child.frame_strata = strata;
        queue.extend(child.children.iter().copied());
    }
}

fn set_xml_frame_level(sim: &mut SimState, frame_id: u64, level: i32) {
    // The XML `frameLevel` value is the absolute level (real client). The frame
    // still tracks its parent: later parent level changes shift it by the
    // parent's delta, which the recalculation applies as
    // `parent_level + frame_level_offset`. So the stored offset is the gap
    // captured now: (absolute level - parent level at this moment).
    let parent_level = parent_frame_level(&sim.widgets, frame_id).unwrap_or(0);
    let Some(frame) = sim.widgets.get_mut_visual(frame_id) else {
        return;
    };
    // `frameLevel` does not override `useParentLevel`.
    if frame.uses_parent_level || !frame.move_level(level) {
        return;
    }
    frame.frame_level_offset = Some(level - parent_level);
    crate::lua_api::frame::recalculate_strata_level_pub(&mut sim.widgets, frame_id);
}
