use crate::client_profile::XML_HAS_LAYOUT_FLAGS;
use crate::lua_api::SimState;
use crate::lua_api::frame::inherit_strata;
use crate::widget::FrameStrata;
use crate::xml::{FrameXml, TemplateEntry};
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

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
    apply_fixed_strata(state, frame_id, resolve_fixed_strata(frame, inherits));
}

/// Apply the level and the strata of the last template of `nodes`, the part of a chain up to it.
pub fn apply_template_node_level(
    state: &Rc<RefCell<SimState>>,
    frame_id: u64,
    nodes: &[Arc<TemplateEntry>],
) {
    let Some(node) = nodes.last() else { return };
    apply_xml_frame_level(state, frame_id, &node.frame, "");
    if node.frame.frame_strata.is_some()
        && let Some(strata) = chain_frame_strata(nodes)
    {
        apply_resolved_frame_strata(state, frame_id, &strata);
    }
    apply_fixed_strata(state, frame_id, node.frame.fixed_frame_strata);
}

fn apply_fixed_strata(state: &Rc<RefCell<SimState>>, frame_id: u64, fixed: Option<bool>) {
    if let Some(fixed) = fixed.filter(|_| XML_HAS_LAYOUT_FLAGS)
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
    chain_frame_strata(&crate::xml::get_template_chain(inherits))
}

fn chain_frame_strata(chain: &[Arc<TemplateEntry>]) -> Option<String> {
    let mut resolved = None;
    for entry in chain {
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
        sim.request_frame_level(frame_id, level);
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
    inherit_strata(&mut sim.widgets, frame_id);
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
    inherit_strata(&mut sim.widgets, frame_id);
    sim.invalidate_strata_buckets();
}
