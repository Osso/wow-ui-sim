//! The ends of an XML `<Line>` (VERIFIED, clean-room 157).

use super::anchors::{edit_line_ends, line_end_slot};
use super::shared::opt_f32;
use crate::lua_api::SimState;
use crate::lua_api::globals::template::direct::{
    starts_with_parent_key, warn_anchor_binding_failure,
};
use crate::lua_api::methods::{borrow_state_mut, frame_id_from_stack};
use crate::lua_bridge::{FromStack, stack_val};
use crate::widget::{AnchorPoint, LineAnchor, WidgetRegistry};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

/// A `<StartAnchor>` or `<EndAnchor>` element.
struct AuthoredEnd {
    point: AnchorPoint,
    offset: (f32, f32),
    relative_to: Option<String>,
    relative_key: Option<String>,
}

/// `(line, isStart, point, x, y, relativeTo, relativeKey)`: assign one end of
/// an XML `<Line>`. `point` is nil without an element. An end that then has no
/// anchor gets its default corner of the parent.
pub(crate) fn finish_line_end_for_xml(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let is_start = stack_val(state, 2) == Val::Bool(true);
    let authored = read_authored_end(state)?;
    let mut sim = borrow_state_mut(state)?;
    if let Some(authored) = authored {
        apply_authored_end(&mut sim, id, is_start, &authored);
    }
    apply_default_end(&mut sim, id, is_start);
    Ok(0)
}

fn read_authored_end(state: &mut LuaState) -> LuaResult<Option<AuthoredEnd>> {
    let Some(point) = Option::<String>::from_stack(state, 3)? else {
        return Ok(None);
    };
    let offset = (
        opt_f32(state, 4).unwrap_or(0.0),
        opt_f32(state, 5).unwrap_or(0.0),
    );
    let relative_to = Option::<String>::from_stack(state, 6)?;
    let relative_key = Option::<String>::from_stack(state, 7)?;
    Ok(AnchorPoint::from_str(&point).map(|point| AuthoredEnd {
        point,
        offset,
        relative_to,
        relative_key,
    }))
}

/// A failed assignment reports its diagnostic and is not retried.
fn apply_authored_end(sim: &mut SimState, id: u64, is_start: bool, end: &AuthoredEnd) {
    match end_target(&sim.widgets, id, end) {
        Ok(target_id) => {
            let anchor = LineAnchor {
                point: end.point,
                target_id: Some(target_id),
                x_offset: end.offset.0,
                y_offset: end.offset.1,
            };
            edit_line_ends(sim, id, |frame| {
                *line_end_slot(frame, is_start) = Some(anchor);
            });
        }
        Err(reason) => warn_anchor_binding_failure(sim, id, &reason),
    }
}

fn end_target(widgets: &WidgetRegistry, line: u64, end: &AuthoredEnd) -> Result<u64, String> {
    let parent = || {
        let parent = widgets.get(line).and_then(|frame| frame.parent_id);
        parent.ok_or_else(|| "Couldn't find relative frame: $parent".to_string())
    };
    let (target, reference) = match (&end.relative_to, &end.relative_key) {
        (Some(_), Some(_)) => {
            return Err("has relativeTo AND relativeKey (bad dog, no biscuit!)".to_string());
        }
        (None, None) => return parent(),
        (Some(name), None) if name == "$parent" => return parent(),
        (Some(name), None) => {
            let target = widgets.get_id_by_name(name);
            let target = target.ok_or_else(|| format!("Couldn't find relative frame: {name}"))?;
            (target, name)
        }
        (None, Some(key)) => (walk_relative_key(widgets, line, key), key),
    };
    if target == line {
        return Err(format!("anchored to itself: {reference}"));
    }
    Ok(target)
}

/// The walk starts at the Line and keeps the last region it resolved when a
/// component is missing.
fn walk_relative_key(widgets: &WidgetRegistry, line: u64, key: &str) -> u64 {
    key.split('.')
        .filter(|segment| !segment.is_empty())
        .fold(line, |current, segment| {
            let next = widgets.get(current).and_then(|frame| {
                if starts_with_parent_key(segment) {
                    frame.parent_id
                } else {
                    frame.children_keys.get(segment).copied()
                }
            });
            next.unwrap_or(current)
        })
}

/// Start: the parent's `TOPLEFT`. End: its `BOTTOMRIGHT`. A set end stays.
fn apply_default_end(sim: &mut SimState, id: u64, is_start: bool) {
    let Some(parent_id) = sim.widgets.get(id).and_then(|frame| frame.parent_id) else {
        return;
    };
    let point = if is_start {
        AnchorPoint::TopLeft
    } else {
        AnchorPoint::BottomRight
    };
    edit_line_ends(sim, id, |frame| {
        line_end_slot(frame, is_start).get_or_insert(LineAnchor {
            point,
            target_id: Some(parent_id),
            x_offset: 0.0,
            y_offset: 0.0,
        });
    });
}
