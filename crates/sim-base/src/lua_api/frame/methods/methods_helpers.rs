//! Pure frame helper functions shared by loader code and rilua method modules.

use crate::lua_api::frame::methods::core_state::identity::{object_type_name, public_name};
use crate::lua_api::globals::real::protected_globals::report_refused_call;
use crate::lua_api::methods::borrow_state;
use crate::widget::WidgetRegistry;
use rilua::Val;
use rilua::vm::state::LuaState;
use rustc_hash::FxHashSet;

#[inline]
pub fn numeric_f32(state: &LuaState, value: Val) -> Option<f32> {
    numeric_f64(state, value).map(|number| number as f32)
}

/// Convert a Lua number or numeric string without narrowing its precision.
#[inline]
pub fn numeric_f64(state: &LuaState, value: Val) -> Option<f64> {
    match value {
        Val::Num(number) => Some(number),
        Val::Str(reference) => state
            .gc
            .string_arena
            .get(reference)
            .and_then(|string| crate::c_api::helpers::parse_numeric_string(string.data())),
        _ => None,
    }
}

/// Whether a protected frame method runs: lockdown refuses only tainted callers.
#[inline]
pub fn can_change_protected_state_for(state: &mut LuaState, id: u64) -> bool {
    if rilua::api::state_is_secure(state) {
        return true;
    }
    let Ok(sim) = borrow_state(state) else {
        return true;
    };
    !lockdown_covers_frame(&sim, id)
}

/// Combat lockdown on a protected frame, whoever the caller is.
pub fn lockdown_covers_frame(sim: &crate::lua_api::SimState, id: u64) -> bool {
    sim.in_combat_lockdown() && frame_blocks_protected_state(&sim.widgets, id)
}

/// Broad protection, the first result of `IsProtected` (clean-room 144, 149): a
/// frame is protected when it is explicitly protected, or when a child or a
/// frame anchored to it is protected, recursively. Nothing comes from its parent
/// or from its anchor targets. Wrath follows the same rules (INFERRED).
///
/// Derived on demand: the cost is the subtree plus the anchor dependents of `id`,
/// never a registry scan. Gates must test taint and lockdown first.
pub fn frame_blocks_protected_state(widgets: &WidgetRegistry, id: u64) -> bool {
    let mut pending = vec![id];
    let mut seen = FxHashSet::default();
    while let Some(id) = pending.pop() {
        let Some(frame) = widgets.get(id) else {
            continue;
        };
        if !seen.insert(id) {
            continue;
        }
        if frame.is_protected {
            return true;
        }
        let children = frame.children.iter().copied();
        pending.extend(children.filter(|&child| is_child_of(widgets, child, id)));
        pending.extend(frames_anchored_to(widgets, id));
    }
    false
}

/// `children` is the hierarchy `GetChildren` reports; skip entries since moved.
fn is_child_of(widgets: &WidgetRegistry, child: u64, parent: u64) -> bool {
    widgets
        .get(child)
        .is_some_and(|frame| frame.parent_id == Some(parent))
}

/// The reverse index can keep dropped dependencies, so check the active anchors.
fn frames_anchored_to(widgets: &WidgetRegistry, target: u64) -> impl Iterator<Item = u64> {
    let dependents = widgets.get_anchor_dependents(target).into_iter().flatten();
    dependents.copied().filter(move |&id| {
        widgets.get(id).is_some_and(|frame| {
            let mut targets = frame.anchors.iter().map(|anchor| anchor.relative_to_id);
            targets.any(|relative_to| relative_to == Some(target as usize))
        })
    })
}

pub fn format_object_method(name: Option<&str>, object_type: &str, method: &str) -> String {
    let label = name.unwrap_or(object_type);
    format!("{label}:{method}()")
}

/// Clean-room 432: the taint source, then `<name>:<action>()`. An object without a name shows its
/// type.
pub fn emit_addon_action_blocked(state: &mut LuaState, frame_id: u64, action: &str) {
    let blocked_action = borrow_state(state)
        .ok()
        .and_then(|sim| {
            sim.widgets.get(frame_id).map(|frame| {
                format_object_method(public_name(frame), object_type_name(frame), action)
            })
        })
        .unwrap_or_else(|| format!("{action}()"));
    let owner = crate::lua_api::taint::current_stack_taint(state)
        .expect("blocked protected action must have a tainted caller");
    let owner = crate::lua_api::methods::create_string(state, &owner);
    let _ = report_refused_call(
        state,
        "ADDON_ACTION_BLOCKED",
        owner,
        blocked_action.as_bytes(),
    );
}
