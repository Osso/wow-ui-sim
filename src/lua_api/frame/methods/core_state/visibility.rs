//! Visibility, collapse-layout, and menu-open methods.

use super::helpers::{arg_bool, frame_id};
use crate::lua_api::SimState;
use crate::lua_api::frame::methods::methods_helpers::{
    can_change_protected_state_for, emit_addon_action_blocked,
};
use crate::lua_api::frame::methods::secret_origin::{require_shown_readable, unwrap_input};
use crate::lua_api::frame::methods::widgets::{auto_focus_shown_editbox, release_invisible_focus};
use crate::lua_api::methods::{borrow_state, borrow_state_mut, frame_ref};
use crate::lua_api::script_helpers::{
    ScriptRun, for_each_dispatch_script, get_scripts_for_dispatch, has_dispatch_script,
    report_failed_handler_if_marked, run_script_entry_reporting,
};
use crate::lua_api::state::visibility_queue::VisibilityEntry;
use crate::lua_bridge::stack_val;
use crate::widget::WidgetType;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

pub fn show(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id(state, 1)?;
    if !can_change_protected_state_for(state, id) {
        emit_addon_action_blocked(state, id, "Show");
        return Ok(0);
    }
    change_shown(state, id, true)?;
    Ok(0)
}

pub fn hide(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id(state, 1)?;
    if !can_change_protected_state_for(state, id) {
        emit_addon_action_blocked(state, id, "Hide");
        return Ok(0);
    }
    change_shown(state, id, false)?;
    Ok(0)
}

pub fn set_shown(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id(state, 1)?;
    let (value, secret) = unwrap_input(state, stack_val(state, 2))?;
    let shown = !matches!(value, Val::Nil | Val::Bool(false));
    if !can_change_protected_state_for(state, id) {
        emit_addon_action_blocked(state, id, "SetShown");
        return Ok(0);
    }
    if let Some(frame) = borrow_state_mut(state)?.widgets.get_mut(id) {
        frame.secret_shown = secret;
    }
    show_or_hide(state, id, shown)?;
    Ok(0)
}

/// A change by a plain value: the frame does not keep a secret shown state.
pub(crate) fn change_shown(state: &mut LuaState, id: u64, shown: bool) -> LuaResult<()> {
    if let Some(frame) = borrow_state_mut(state)?.widgets.get_mut(id) {
        frame.secret_shown = false;
    }
    show_or_hide(state, id, shown)
}

pub(crate) fn show_or_hide(state: &mut LuaState, id: u64, shown: bool) -> LuaResult<()> {
    // WM63 L4: an ownerless or disallowed empty Show takes the Hide path.
    let shown = shown && !tooltip_show_is_rejected(state, id)?;
    let (needs_change, parent_id) = read_show_hide_state(state, id, shown)?;
    update_tooltip_visibility(state, id, shown)?;
    if !needs_change {
        return Ok(());
    }
    let parent_visible = parent_id.is_none_or(|parent| {
        borrow_state(state).is_ok_and(|sim| sim.widgets.is_ancestor_visible(parent))
    });
    if !parent_visible {
        borrow_state_mut(state)?.set_frame_visible(id, shown);
        return leave_invisible_focus(state);
    }
    borrow_state_mut(state)?.set_frame_visible_before_walk(id, shown);
    send_visibility(state, shown, |sim, frames| {
        collect_transition(sim, id, shown, frames);
    })?;
    super::size::mark_nearest_layout_parent_dirty(state, id);
    Ok(())
}

/// Queue the handlers of a visibility change, take the focus from hidden frames, then run the
/// queue. A change that a queued handler makes only queues (clean-room answers 475 and 476).
fn send_visibility(
    state: &mut LuaState,
    shown: bool,
    walk: impl FnOnce(&mut SimState, &mut Vec<u64>),
) -> LuaResult<()> {
    let mut frames = Vec::new();
    let starts_run = {
        let mut sim = borrow_state_mut(state)?;
        walk(&mut sim, &mut frames);
        sim.visibility_queue.start()
    };
    let queued = queue_handlers(state, &frames, shown);
    let result = queued.and(leave_invisible_focus(state));
    if !starts_run {
        return result;
    }
    result.and(run_visibility_queue(state))
}

/// Only a frame that has a function now gets an entry (answer 476, Q1c). An EditBox with
/// auto-focus takes a free focus here, before the queue runs (VERIFIED, answer 628).
fn queue_handlers(state: &mut LuaState, frames: &[u64], shown: bool) -> LuaResult<()> {
    let handler_name = visibility_handler_name(shown);
    for &frame in frames {
        if has_dispatch_script(state, frame, handler_name) {
            let entry = VisibilityEntry { frame, shown };
            borrow_state_mut(state)?.visibility_queue.push(entry);
        } else {
            report_failed_handler_if_marked(state, frame, handler_name);
        }
        if shown {
            auto_focus_shown_editbox(state, frame)?;
        }
    }
    Ok(())
}

fn visibility_handler_name(shown: bool) -> &'static str {
    if shown { "OnShow" } else { "OnHide" }
}

fn leave_invisible_focus(state: &mut LuaState) -> LuaResult<()> {
    let pointer = crate::lua_api::mouseover::leave_hidden_focus(state);
    pointer.and(release_invisible_focus(state))
}

/// Run every entry. The first error returns after the end of the queue.
fn run_visibility_queue(state: &mut LuaState) -> LuaResult<()> {
    let mut result = Ok(());
    loop {
        let entry = borrow_state_mut(state)?.visibility_queue.advance();
        let Some(entry) = entry else {
            return result;
        };
        result = result.and(run_visibility_entry(state, entry));
    }
}

/// No test of the present state: the entry runs also when its frame changed again (answer 476).
fn run_visibility_entry(state: &mut LuaState, entry: VisibilityEntry) -> LuaResult<()> {
    run_visibility_handlers(state, entry.frame, visibility_handler_name(entry.shown))
}

/// The shown children, then the raise of a toplevel frame that shows, then the frame.
fn collect_transition(sim: &mut SimState, id: u64, shown: bool, frames: &mut Vec<u64>) {
    collect_children(sim, id, shown, frames);
    frames.push(id);
}

fn collect_children(sim: &mut SimState, id: u64, shown: bool, frames: &mut Vec<u64>) {
    let mut index = 0;
    while let Some(child) = child_at(sim, id, index) {
        index += 1;
        if sim.widgets.get(child).is_some_and(|child| child.visible) {
            collect_transition(sim, child, shown, frames);
        }
    }
    if shown {
        sim.raise_shown_toplevel(id);
    }
}

fn child_at(sim: &SimState, id: u64, index: usize) -> Option<u64> {
    sim.widgets.get(id)?.children.get(index).copied()
}

fn update_tooltip_visibility(state: &mut LuaState, id: u64, shown: bool) -> LuaResult<()> {
    use crate::client_profile::{ACTIVE, ClientProfile};
    if !shown {
        // VERIFIED on Retail (WM106), Mists and Forever (clean room answer 343, part 1d),
        // INFERRED on PTR, Era and Anniversary.
        let clear_tooltip = ACTIVE != ClientProfile::Wrath
            && borrow_state(state)?
                .widgets
                .get(id)
                .is_some_and(|frame| frame.widget_type == WidgetType::GameTooltip);
        if clear_tooltip {
            crate::lua_api::frame::methods::widgets::clear_tooltip_for_hide(state, id)?;
        }
        return release_tooltip_owner(state, id);
    }
    if tooltip_sizes_on_show(state, id)? {
        let mut sim = borrow_state_mut(state)?;
        if ACTIVE == ClientProfile::Wrath {
            crate::lua_api::frame::methods::widgets::size_wrath_tooltip_on_show(&mut sim, id);
        } else {
            crate::lua_api::frame::methods::widgets::size_tooltip_on_native_trigger(
                state, &mut sim, id,
            );
        }
    }
    Ok(())
}

/// R88h200: Show sizes owned content. Wrath 12340 ShowThis additionally
/// requires at least one row (WM63 L4; tooltip-addtexture-12340).
fn tooltip_sizes_on_show(state: &LuaState, id: u64) -> LuaResult<bool> {
    let sim = borrow_state(state)?;
    let owned_tooltip = sim.widgets.get(id).is_some_and(|frame| {
        frame.widget_type == WidgetType::GameTooltip && frame.tooltip_owner_id.is_some()
    });
    let needs_rows = crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::Wrath;
    let has_rows = || {
        sim.tooltips
            .get(&id)
            .is_some_and(|tooltip| !tooltip.lines.is_empty())
    };
    Ok(owned_tooltip && (!needs_rows || has_rows()))
}

/// `Show` needs an owner, and rows unless `SetAllowShowWithNoLines(true)` is active. VERIFIED on
/// Retail (WM63 L4), Mists and Forever (clean room answer 343, part 1), INFERRED on PTR, Era and
/// Anniversary. Wrath shows such a tooltip.
fn tooltip_show_is_rejected(state: &LuaState, id: u64) -> LuaResult<bool> {
    use crate::client_profile::{ACTIVE, ClientProfile};
    if ACTIVE == ClientProfile::Wrath {
        return Ok(false);
    }
    let sim = borrow_state(state)?;
    let Some(frame) = sim.widgets.get(id) else {
        return Ok(false);
    };
    if frame.widget_type != WidgetType::GameTooltip {
        return Ok(false);
    }
    Ok(frame.tooltip_owner_id.is_none()
        || sim
            .tooltips
            .get(&id)
            .is_none_or(|tooltip| tooltip.lines.is_empty() && !tooltip.allow_show_with_no_lines))
}

fn release_tooltip_owner(state: &mut LuaState, id: u64) -> LuaResult<()> {
    let mut sim = borrow_state_mut(state)?;
    if sim
        .widgets
        .get(id)
        .is_some_and(|frame| frame.widget_type == WidgetType::GameTooltip)
    {
        if let Some(frame) = sim.widgets.get_mut(id) {
            frame.tooltip_owner_id = None;
        }
        if let Some(tooltip) = sim.tooltips.get_mut(&id) {
            tooltip.owner_id = None;
            tooltip.shown_item = None;
        }
    }
    Ok(())
}

fn read_show_hide_state(
    state: &mut LuaState,
    id: u64,
    shown: bool,
) -> LuaResult<(bool, Option<u64>)> {
    let sim = borrow_state(state)?;
    let frame = sim.widgets.get(id);
    let needs_change = frame.map(|frame| frame.visible != shown).unwrap_or(false);
    let parent_id = if needs_change {
        frame.and_then(|frame| frame.parent_id)
    } else {
        None
    };
    Ok((needs_change, parent_id))
}

/// Apply `hidden`, then `toplevel` of an XML node to a frame under construction.
///
/// A frame is created shown, and each node can then hide or show it. The children of the
/// earlier nodes get OnHide or OnShow here, before the OnLoad of the frame. The frame itself
/// gets nothing here: its OnShow comes after its OnLoad. VERIFIED on Mists and Retail
/// (item 75). On Forever and PTR the steps are VERIFIED and the sequence INFERRED. INFERRED for
/// Era, Anniversary and Wrath.
///
/// A show raises a frame that an earlier node made toplevel. `toplevel` of the same node comes
/// too late for that (clean-room answer 395, section 3). `autoFocus` of the same node comes too
/// late too: a hidden EditBox that a node shows can take the focus here (VERIFIED, answer 628).
pub(crate) fn apply_xml_node_visibility(
    state: &mut LuaState,
    state_rc: &std::rc::Rc<std::cell::RefCell<crate::lua_api::SimState>>,
    frame_id: u64,
    node: &crate::xml::FrameXml,
    inherits: &str,
) -> LuaResult<()> {
    let was_visible = borrow_state(state)?.widgets.is_ancestor_visible(frame_id);
    crate::lua_api::globals::template::direct::apply_xml_hidden(state_rc, frame_id, node, inherits);
    let is_visible = borrow_state(state)?.widgets.is_ancestor_visible(frame_id);
    if was_visible != is_visible {
        send_visibility(state, is_visible, |sim, frames| {
            collect_children(sim, frame_id, is_visible, frames);
        })?;
        if is_visible {
            auto_focus_shown_editbox(state, frame_id)?;
        }
    }
    if let Some(auto_focus) = node.auto_focus
        && let Some(frame) = borrow_state_mut(state)?.widgets.get_mut(frame_id)
    {
        frame.editbox_auto_focus = auto_focus;
    }
    if let Some(toplevel) = node.toplevel {
        borrow_state_mut(state)?.set_frame_toplevel(frame_id, toplevel);
    }
    Ok(())
}

/// Deliver an effective-visibility transition caused by SetParent without changing shown state.
/// The raise comes after the copy of the raised value (answer 210).
pub(crate) fn dispatch_parent_visibility_change(
    state: &mut LuaState,
    id: u64,
    visible: bool,
) -> LuaResult<()> {
    borrow_state_mut(state)?.note_mouse_input_change(id);
    send_visibility(state, visible, |sim, frames| {
        collect_transition(sim, id, visible, frames);
    })
}

/// Initial visibility of a publicly created, already-shown template instance. It runs at once,
/// also inside a queued handler (answer 476, Q4).
pub(crate) fn dispatch_initial_visibility(state: &mut LuaState, frame_id: u64) -> LuaResult<()> {
    if borrow_state(state)?.widgets.is_ancestor_visible(frame_id) {
        run_visibility_handlers(state, frame_id, "OnShow")?;
    }
    Ok(())
}

fn run_visibility_handlers(
    state: &mut LuaState,
    frame_id: u64,
    handler_name: &str,
) -> LuaResult<()> {
    let handlers = get_scripts_for_dispatch(state, frame_id, handler_name);
    if handlers.is_empty() {
        report_failed_handler_if_marked(state, frame_id, handler_name);
        return Ok(());
    }
    let frame = frame_ref(state, frame_id)?;
    for_each_dispatch_script(state, &handlers, &[frame], |state, handler| {
        let _ = run_script_entry_reporting(state, ScriptRun::STORED, handler, &[frame]);
        Ok(())
    })
}

pub fn is_visible(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id(state, 1)?;
    require_shown_readable(state, id, true)?;
    let sim = borrow_state(state)?;
    let result = sim.widgets.is_ancestor_visible(id)
        && sim.widgets.get(id).is_some_and(|frame| {
            matches!(
                frame.widget_type,
                WidgetType::Texture | WidgetType::FontString | WidgetType::Line
            ) || frame.visible
        });
    drop(sim);
    state.push(Val::Bool(result));
    Ok(1)
}

pub fn is_shown(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id(state, 1)?;
    require_shown_readable(state, id, false)?;
    let sim = borrow_state(state)?;
    let result = sim.widgets.get(id).map(|f| f.visible).unwrap_or(false);
    drop(sim);
    state.push(Val::Bool(result));
    Ok(1)
}

pub fn set_collapses_layout(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id(state, 1)?;
    let val = arg_bool(state, 2);
    if !can_change_protected_state_for(state, id) {
        emit_addon_action_blocked(state, id, "SetCollapsesLayout");
        return Ok(0);
    }
    let mut sim = borrow_state_mut(state)?;
    if let Some(frame) = sim.widgets.get_mut_visual(id) {
        frame.collapses_layout = val;
    }
    Ok(0)
}

pub fn collapses_layout(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id(state, 1)?;
    let sim = borrow_state(state)?;
    let result = sim
        .widgets
        .get(id)
        .map(|f| f.collapses_layout)
        .unwrap_or(false);
    drop(sim);
    state.push(Val::Bool(result));
    Ok(1)
}

pub fn is_collapsed(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id(state, 1)?;
    let sim = borrow_state(state)?;
    let result = is_collapsed_impl(&sim, id);
    drop(sim);
    state.push(Val::Bool(result));
    Ok(1)
}

/// IsMenuOpen() — returns false (menus are never open in headless mode).
pub fn is_menu_open(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id(state, 1)?;
    let fields = crate::lua_api::methods::get_or_create_frame_fields(state, id);
    let has_menu = crate::lua_api::methods::table_get(state, fields, "menu") != Val::Nil;
    state.push(Val::Bool(has_menu));
    Ok(1)
}

fn is_collapsed_impl(state: &crate::lua_api::SimState, id: u64) -> bool {
    let frame = match state.widgets.get(id) {
        Some(f) => f,
        None => return false,
    };
    if !frame.collapses_layout {
        return false;
    }
    let mut visible = frame.visible;
    let mut cur_parent = frame.parent_id;
    while visible {
        match cur_parent.and_then(|pid| state.widgets.get(pid)) {
            Some(p) if p.visible => cur_parent = p.parent_id,
            Some(_) => {
                visible = false;
            }
            None => break,
        }
    }
    !visible
}

#[cfg(test)]
mod tests {
    use crate::lua_api::WowLuaEnv;
    use rilua::LuaApiMut;

    use super::read_show_hide_state;

    #[test]
    fn read_show_hide_state_skips_parent_lookup_for_noop_visibility_calls() {
        let env = WowLuaEnv::new().expect("Failed to create Lua environment");
        env.exec(
            r#"
            Parent = CreateFrame("Frame", "Parent", UIParent)
            Child = CreateFrame("Frame", "Child", Parent)
            Parent:Show()
            Child:Show()
            "#,
        )
        .expect("failed to create test frames");

        let child_id = env
            .state()
            .borrow()
            .widgets
            .get_id_by_name("Child")
            .expect("child should exist");

        let mut lua = env.rilua_mut();
        let (needs_change, parent_id) = read_show_hide_state(lua.state_mut(), child_id, true)
            .expect("state query should succeed");

        assert!(
            !needs_change,
            "shown child should not need another Show/SetShown(true)"
        );
        assert!(
            parent_id.is_none(),
            "no-op visibility checks should not request parent visibility traversal"
        );
    }
}
