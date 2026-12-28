//! Visibility, collapse-layout, and menu-open methods.

use super::helpers::{arg_bool, frame_id};
use crate::lua_api::frame::methods::methods_helpers::{
    can_change_protected_state_for, emit_addon_action_blocked,
};
use crate::lua_api::frame::methods::secret_origin::{require_shown_readable, unwrap_input};
use crate::lua_api::frame::methods::widgets::release_invisible_focus;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, frame_ref};
use crate::lua_api::script_helpers::{
    call_error_handler_state, for_each_dispatch_script, get_scripts_for_dispatch,
    protected_lua_pcall_state, report_failed_handler_if_marked, run_script_entry,
};
use crate::lua_bridge::stack_val;
use crate::widget::WidgetType;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

/// Maximum visibility transitions per Show/Hide call (6 show/hide cycles).
const SHOW_HIDE_HANDLER_LIMIT: usize = 12;

/// Maximum cross-frame Show/Hide dispatch depth.
const GLOBAL_SHOW_HIDE_DEPTH_LIMIT: u32 = 40;

pub fn show(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id(state, 1)?;
    if !can_change_protected_state_for(state, id) {
        emit_addon_action_blocked(state, id, "Show");
        return Ok(0);
    }
    if let Some(frame) = borrow_state_mut(state)?.widgets.get_mut(id) {
        frame.secret_shown = false;
    }
    show_or_hide(state, id, true)?;
    Ok(0)
}

pub fn hide(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id(state, 1)?;
    if !can_change_protected_state_for(state, id) {
        emit_addon_action_blocked(state, id, "Hide");
        return Ok(0);
    }
    if let Some(frame) = borrow_state_mut(state)?.widgets.get_mut(id) {
        frame.secret_shown = false;
    }
    show_or_hide(state, id, false)?;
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

pub(crate) fn show_or_hide(state: &mut LuaState, id: u64, shown: bool) -> LuaResult<()> {
    // WM63 L4: an ownerless or disallowed empty Show takes the Hide path.
    let shown = shown && !tooltip_show_is_rejected(state, id)?;
    let (needs_change, in_handler, parent_id) = read_show_hide_state(state, id, shown)?;
    update_tooltip_visibility(state, id, shown)?;
    if !needs_change {
        return Ok(());
    }
    let parent_visible = parent_id.is_none_or(|parent| {
        borrow_state(state).is_ok_and(|sim| sim.widgets.is_ancestor_visible(parent))
    });
    write_shown(state, id, shown, !in_handler && parent_visible)?;
    if !shown {
        crate::lua_api::mouseover::leave_hidden_focus(state)?;
    }
    if in_handler || !parent_visible {
        return release_invisible_focus(state);
    }
    dispatch_visibility_transition(state, id, shown)
}

/// Write the shown state. `may_walk` is whether `show_or_hide` goes on to the
/// handler walk; the walk limit can still stop it.
fn write_shown(state: &mut LuaState, id: u64, shown: bool, may_walk: bool) -> LuaResult<()> {
    let mut sim = borrow_state_mut(state)?;
    if may_walk && sim.global_show_hide_depth < GLOBAL_SHOW_HIDE_DEPTH_LIMIT {
        sim.set_frame_visible_before_walk(id, shown);
    } else {
        sim.set_frame_visible(id, shown);
    }
    Ok(())
}

fn dispatch_visibility_transition(state: &mut LuaState, id: u64, shown: bool) -> LuaResult<()> {
    let depth = borrow_state(state)?.global_show_hide_depth;
    if depth >= GLOBAL_SHOW_HIDE_DEPTH_LIMIT {
        return release_invisible_focus(state);
    }
    borrow_state_mut(state)?.global_show_hide_depth = depth + 1;
    let result = drain_visibility_handlers(state, id, shown);
    reset_visibility_dispatch_state(state, id, depth)?;
    result?;
    super::size::mark_nearest_layout_parent_dirty(state, id);
    Ok(())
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

fn reset_visibility_dispatch_state(
    state: &mut LuaState,
    id: u64,
    previous_depth: u32,
) -> LuaResult<()> {
    let mut sim = borrow_state_mut(state)?;
    if let Some(frame) = sim.widgets.get_mut(id) {
        frame.show_hide_depth = 0;
    }
    sim.global_show_hide_depth = previous_depth;
    Ok(())
}

fn read_show_hide_state(
    state: &mut LuaState,
    id: u64,
    shown: bool,
) -> LuaResult<(bool, bool, Option<u64>)> {
    let sim = borrow_state(state)?;
    let frame = sim.widgets.get(id);
    let needs_change = frame.map(|frame| frame.visible != shown).unwrap_or(false);
    let in_handler = frame
        .map(|frame| frame.show_hide_depth > 0)
        .unwrap_or(false);
    let parent_id = if needs_change {
        frame.and_then(|frame| frame.parent_id)
    } else {
        None
    };
    Ok((needs_change, in_handler, parent_id))
}

fn drain_visibility_handlers(state: &mut LuaState, id: u64, initial_target: bool) -> LuaResult<()> {
    if let Some(frame) = borrow_state_mut(state)?.widgets.get_mut(id) {
        frame.show_hide_depth = 1;
    }

    let mut target = initial_target;
    for _ in 0..SHOW_HIDE_HANDLER_LIMIT {
        let handler_name = if target { "OnShow" } else { "OnHide" };
        // Here a Show from OnEditFocusLost only records the state, as in OnHide.
        release_invisible_focus(state)?;
        fire_visibility_handler_recursive(state, id, handler_name)?;

        let visible_after = borrow_state(state)?
            .widgets
            .get(id)
            .is_some_and(|frame| frame.visible);
        borrow_state_mut(state)?.set_frame_visible_before_walk(id, target);
        if visible_after == target {
            break;
        }

        target = visible_after;
        borrow_state_mut(state)?.set_frame_visible_before_walk(id, target);
    }

    Ok(())
}

fn fire_visibility_handler_recursive(
    state: &mut LuaState,
    frame_id: u64,
    handler_name: &str,
) -> LuaResult<()> {
    fire_children_visibility_handlers(state, frame_id, handler_name)?;
    // Answer 208: the children show, then a toplevel frame raises, then OnShow.
    if handler_name == "OnShow" {
        borrow_state_mut(state)?.raise_shown_toplevel(frame_id);
    }
    fire_visibility_bindings(state, frame_id, handler_name)
}

fn fire_children_visibility_handlers(
    state: &mut LuaState,
    frame_id: u64,
    handler_name: &str,
) -> LuaResult<()> {
    let children = {
        let sim = borrow_state(state)?;
        sim.widgets
            .get(frame_id)
            .map(|frame| {
                frame
                    .children
                    .iter()
                    .filter(|&&child_id| {
                        sim.widgets
                            .get(child_id)
                            .map(|child| child.visible)
                            .unwrap_or(false)
                    })
                    .copied()
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default()
    };

    for child_id in children {
        fire_visibility_handler_recursive(state, child_id, handler_name)?;
    }
    Ok(())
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
/// too late for that (clean-room answer 395, section 3).
pub(crate) fn apply_xml_node_visibility(
    state: &mut LuaState,
    state_rc: &std::rc::Rc<std::cell::RefCell<crate::lua_api::SimState>>,
    frame_id: u64,
    node: &crate::xml::FrameXml,
    inherits: &str,
) -> LuaResult<()> {
    let was_visible = borrow_state(state)?.widgets.is_ancestor_visible(frame_id);
    crate::lua_api::globals::template::direct::apply_xml_hidden(state_rc, frame_id, node, inherits);
    release_invisible_focus(state)?;
    let is_visible = borrow_state(state)?.widgets.is_ancestor_visible(frame_id);
    if was_visible != is_visible {
        let handler_name = if is_visible { "OnShow" } else { "OnHide" };
        fire_children_visibility_handlers(state, frame_id, handler_name)?;
        if is_visible {
            borrow_state_mut(state)?.raise_shown_toplevel(frame_id);
        }
    }
    if let Some(toplevel) = node.toplevel {
        borrow_state_mut(state)?.set_frame_toplevel(frame_id, toplevel);
    }
    Ok(())
}

/// Deliver an effective-visibility transition caused by SetParent without changing shown state.
pub(crate) fn dispatch_parent_visibility_change(
    state: &mut LuaState,
    id: u64,
    parent_id: Option<u64>,
    visible: bool,
) -> LuaResult<()> {
    borrow_state_mut(state)?.note_mouse_input_change(id);
    if !visible {
        crate::lua_api::mouseover::leave_hidden_focus(state)?;
    }
    let depth = borrow_state(state)?.global_show_hide_depth;
    if depth >= GLOBAL_SHOW_HIDE_DEPTH_LIMIT {
        return Ok(());
    }
    borrow_state_mut(state)?.global_show_hide_depth = depth + 1;
    let result = fire_parent_visibility_recursive(state, id, parent_id, visible);
    borrow_state_mut(state)?.global_show_hide_depth = depth;
    result
}

/// The children of `id`, when its visibility changed with that of its parent.
fn transitioned_children(
    state: &LuaState,
    id: u64,
    expected_parent: Option<u64>,
    visible: bool,
) -> LuaResult<Option<Vec<u64>>> {
    let sim = borrow_state(state)?;
    let frame = sim
        .widgets
        .get(id)
        .filter(|frame| matches_parent_visibility(frame, &sim.widgets, expected_parent, visible));
    Ok(frame.map(|frame| frame.children.clone()))
}

fn fire_parent_visibility_recursive(
    state: &mut LuaState,
    id: u64,
    expected_parent: Option<u64>,
    visible: bool,
) -> LuaResult<()> {
    let Some(children) = transitioned_children(state, id, expected_parent, visible)? else {
        return Ok(());
    };
    for child_id in children {
        fire_parent_visibility_recursive(state, child_id, Some(id), visible)?;
    }
    if transitioned_children(state, id, expected_parent, visible)?.is_some() {
        // The show step of SetParent comes after the raised copy (answer 210).
        if visible {
            borrow_state_mut(state)?.raise_shown_toplevel(id);
        }
        fire_visibility_bindings(state, id, if visible { "OnShow" } else { "OnHide" })?;
    }
    Ok(())
}

fn matches_parent_visibility(
    frame: &crate::widget::Frame,
    widgets: &crate::widget::WidgetRegistry,
    expected_parent: Option<u64>,
    visible: bool,
) -> bool {
    let parent_matches = frame.parent_id == expected_parent;
    let visibility_matches = widgets.is_ancestor_visible(frame.id) == visible;
    parent_matches && frame.visible && visibility_matches
}

/// Initial visibility of a publicly created, already-shown template instance.
pub(crate) fn dispatch_initial_visibility(state: &mut LuaState, frame_id: u64) -> LuaResult<()> {
    if borrow_state(state)?.widgets.is_ancestor_visible(frame_id) {
        run_visibility_handlers(state, frame_id, "OnShow")?;
    }
    Ok(())
}

fn fire_visibility_bindings(
    state: &mut LuaState,
    frame_id: u64,
    handler_name: &str,
) -> LuaResult<()> {
    run_visibility_handlers(state, frame_id, handler_name)?;
    if handler_name == "OnShow" {
        crate::lua_api::frame::methods::widgets::auto_focus_shown_editbox(state, frame_id)?;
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
        let result = run_script_entry(state, handler, &[frame], protected_lua_pcall_state);
        if let Err(error_msg) = result {
            call_error_handler_state(state, &error_msg);
        }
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
        let (needs_change, in_handler, parent_id) =
            read_show_hide_state(lua.state_mut(), child_id, true)
                .expect("state query should succeed");

        assert!(
            !needs_change,
            "shown child should not need another Show/SetShown(true)"
        );
        assert!(
            !in_handler,
            "fresh child should not be in a show/hide handler"
        );
        assert!(
            parent_id.is_none(),
            "no-op visibility checks should not request parent visibility traversal"
        );
    }
}
