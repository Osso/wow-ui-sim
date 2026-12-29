//! EditBox presentation and text notifications at dirty flushes and at host boundaries.

use std::cell::RefCell;
use std::rc::Rc;

use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, Val};

use super::env::{WowLuaAppData, WowLuaEnv};
use super::state::SimState;
use crate::render::editbox_layout::{
    EditBoxLayoutRequest, PreparedEditBoxLayout, prepare_editbox_layout,
};
use crate::render::font::{TextFace, WowFontSystem};
use crate::render::inline_markup::WindowShape;
use crate::widget::editbox::EditBoxLayoutInput;

/// VERIFIED (Wrath 12340, `docs/wowdecomp-audit/cataclysm-15595.md`, C10; Retail, PTR,
/// Forever and Mists, clean room answer 332): the client sends `OnCursorChanged`, then
/// `OnTextChanged`, from its frame update only. INFERRED for Era and Anniversary.
/// Known deviation: all clients but Wrath also send both when the outermost Lua call returns.
const FLUSHES_TEXT_AT_HOST_BOUNDARY: bool = !matches!(
    crate::client_profile::ACTIVE,
    crate::client_profile::ClientProfile::Wrath
);

type CursorGeometry = (f32, f32, f32, f32);
type FontSystem = Rc<RefCell<WowFontSystem>>;

enum LayoutRefresh {
    Unavailable,
    Unchanged,
    Changed(EditBoxLayoutInput),
}

struct EditBoxUpdate {
    cursor: Option<CursorGeometry>,
    text_changed: Option<bool>,
}

pub(crate) fn flush(env: &WowLuaEnv) -> crate::Result<()> {
    let fonts = {
        let mut lua = env.rilua_mut();
        lua.state_mut()
            .app_data::<WowLuaAppData>()
            .and_then(|data| data.font_system.clone())
    };
    let ids = editbox_ids(env.state());
    flush_updates(env.state(), fonts.as_ref(), ids, false, |id, name, args| {
        if name == "OnCursorChanged" {
            publish_editor_scroll_range(env.rilua_mut().state_mut(), id)?;
        }
        env.dispatch_script_handler(id, name, args).map(|_| ())
    })
}

/// Simulator host boundary: defer user-input changes until keyboard dispatch completes.
/// R88h233 verifies the native scheduled route, not this host boundary.
pub(crate) fn flush_at_host_boundary(env: &WowLuaEnv) -> crate::Result<()> {
    let mut lua = env.rilua_mut();
    let state = lua.state_mut();
    let defer_user_input = state
        .app_data::<WowLuaAppData>()
        .ok_or_else(|| crate::Error::Other("missing WowLuaAppData".to_string()))?
        .host_input_depth
        .get()
        > 0;
    flush_state_at_host_boundary_with_mode(state, defer_user_input)
}

pub(crate) fn flush_state_at_host_boundary(state: &mut LuaState) -> crate::Result<()> {
    flush_state_at_host_boundary_with_mode(state, false)
}

/// True outside Lua, and in a host function that the outermost script calls directly: a tick or a
/// file load there is a boundary too. A handler, a hook or `pcall` in between is not one. Do not
/// use `call_depth`: it counts the outermost script itself.
fn is_host_boundary(state: &LuaState) -> bool {
    state.n_ccalls == 0
}

fn flush_state_at_host_boundary_with_mode(
    state: &mut LuaState,
    defer_user_input: bool,
) -> crate::Result<()> {
    if !FLUSHES_TEXT_AT_HOST_BOUNDARY || !is_host_boundary(state) {
        return Ok(());
    }
    let (sim, fonts) = flush_inputs(state)?;
    loop {
        let ids = pending_text_ids(&sim.borrow(), defer_user_input);
        if ids.is_empty() {
            return Ok(());
        }
        for &id in &ids {
            super::rect_geometry::resolve_queryable_targets(state, id)?;
        }
        flush_updates(
            &sim,
            fonts.as_ref(),
            ids,
            defer_user_input,
            |id, name, args| fire_update(state, id, name, args),
        )?;
    }
}

/// The visible boxes with a text change to send. Host boundaries without one must not need a
/// mutable state borrow, so callers may keep reading `SimState` across `eval`.
fn pending_text_ids(sim: &SimState, defer_user_input: bool) -> Vec<u64> {
    let is_pending = |&id: &u64| {
        sim.widgets
            .get(id)
            .is_some_and(|frame| frame.has_editbox_text_change(defer_user_input))
            && sim.widgets.is_ancestor_visible(id)
    };
    let mut ids: Vec<u64> = sim.widgets.iter_editbox_ids().filter(is_pending).collect();
    ids.sort_unstable();
    ids
}

/// The loader may already be executing inside Lua. Never borrow its owning cell.
pub(crate) fn flush_state(state: &mut LuaState) -> crate::Result<()> {
    let (sim, fonts) = flush_inputs(state)?;
    let ids = editbox_ids(&sim);
    flush_updates(&sim, fonts.as_ref(), ids, false, |id, name, args| {
        fire_update(state, id, name, args)
    })
}

type FlushInputs = (Rc<RefCell<SimState>>, Option<FontSystem>);

fn flush_inputs(state: &mut LuaState) -> crate::Result<FlushInputs> {
    let data = state
        .app_data::<WowLuaAppData>()
        .ok_or_else(|| crate::Error::Other("missing WowLuaAppData".to_string()))?;
    Ok((Rc::clone(&data.sim_state), data.font_system.clone()))
}

fn fire_update(state: &mut LuaState, id: u64, name: &str, args: Vec<Val>) -> crate::Result<()> {
    if name == "OnCursorChanged" {
        publish_editor_scroll_range(state, id)?;
    }
    super::env_events::fire_script_handler_state(state, id, name, args)
}

fn publish_editor_scroll_range(state: &mut LuaState, editor: u64) -> crate::Result<()> {
    let scroll = multiline_scroll_parent(&*super::methods::borrow_state(state)?, editor);
    // The cursor callback clamps to its own viewport. Leave other requests
    // queued for the normal post-OnUpdate and animation range pass.
    if let Some(scroll) = scroll {
        super::frame::methods::widgets::tick_editor_scroll_range(state, scroll)?;
    }
    Ok(())
}

fn flush_updates(
    sim: &Rc<RefCell<SimState>>,
    fonts: Option<&FontSystem>,
    ids: Vec<u64>,
    defer_user_input: bool,
    mut dispatch: impl FnMut(u64, &str, Vec<Val>) -> crate::Result<()>,
) -> crate::Result<()> {
    for id in ids {
        let Some(update) = refresh_editbox(sim, id, fonts, defer_user_input) else {
            continue;
        };
        // Preparation and commit have released every state/font borrow here.
        if let Some((x, y, width, height)) = update.cursor {
            dispatch(
                id,
                "OnCursorChanged",
                vec![
                    Val::Num(x.into()),
                    Val::Num(y.into()),
                    Val::Num(width.into()),
                    Val::Num(height.into()),
                ],
            )?;
        }
        if let Some(user_input) = update.text_changed {
            dispatch(id, "OnTextChanged", vec![Val::Bool(user_input)])?;
        }
    }
    Ok(())
}

fn editbox_ids(sim: &Rc<RefCell<SimState>>) -> Vec<u64> {
    let mut sim = sim.borrow_mut();
    sim.ensure_heartbeat_layout_rects();
    let mut ids = sim.widgets.iter_editbox_ids().collect::<Vec<_>>();
    ids.sort_unstable();
    ids
}

fn read_layout_refresh(sim: &Rc<RefCell<SimState>>, id: u64) -> LayoutRefresh {
    let sim = sim.borrow();
    let Some(frame) = sim.widgets.get(id) else {
        return LayoutRefresh::Unavailable;
    };
    let pristine = frame.editbox_presentation.is_none()
        && frame.text.as_deref().unwrap_or_default().is_empty()
        && frame.editbox_cursor_pos == 0;
    if pristine && !sim.widgets.is_ancestor_visible(id) {
        return LayoutRefresh::Unavailable;
    }
    let Some(rect) = frame.layout_rect else {
        return LayoutRefresh::Unavailable;
    };
    let size = (rect.width, rect.height);
    let unchanged = frame
        .editbox_presentation
        .as_ref()
        .and_then(|presentation| presentation.input.as_ref())
        .is_some_and(|input| input.matches_frame(frame, size, sim.px_per_unit()));
    if unchanged {
        LayoutRefresh::Unchanged
    } else {
        LayoutRefresh::Changed(EditBoxLayoutInput::from_frame(
            frame,
            size,
            sim.px_per_unit(),
        ))
    }
}

fn refresh_editbox(
    sim: &Rc<RefCell<SimState>>,
    id: u64,
    fonts: Option<&FontSystem>,
    defer_user_input: bool,
) -> Option<EditBoxUpdate> {
    match read_layout_refresh(sim, id) {
        LayoutRefresh::Unavailable | LayoutRefresh::Unchanged => {
            take_text_change(sim, id, defer_user_input)
        }
        LayoutRefresh::Changed(mut input) => {
            let scroll = multiline_scroll_parent(&sim.borrow(), id);
            let layout = prepare_layout(fonts, &input, scroll.is_some());
            update_scroll_content_height(sim, id, scroll, &mut input, layout.as_ref());
            commit_presentation(sim, id, input, layout, defer_user_input)
        }
    }
}

fn prepare_layout(
    fonts: Option<&FontSystem>,
    input: &EditBoxLayoutInput,
    grow_scroll_content: bool,
) -> Option<PreparedEditBoxLayout> {
    let scale = input.settings.scale;
    if !scale.is_finite() || scale <= 0.0 {
        return None;
    }
    prepare_editbox_layout(
        &mut fonts?.borrow_mut(),
        layout_request(input),
        grow_scroll_content,
    )
}

fn multiline_scroll_parent(sim: &SimState, id: u64) -> Option<u64> {
    let editor = sim.widgets.get(id)?;
    if !editor.editbox_multi_line {
        return None;
    }
    let mut child = id;
    let mut parent = editor.parent_id;
    while let Some(id) = parent {
        let frame = sim.widgets.get(id)?;
        if frame.scroll_child_id == Some(child) {
            return Some(id);
        }
        child = id;
        parent = frame.parent_id;
    }
    None
}

fn update_scroll_content_height(
    sim: &Rc<RefCell<SimState>>,
    id: u64,
    scroll: Option<u64>,
    input: &mut EditBoxLayoutInput,
    layout: Option<&PreparedEditBoxLayout>,
) {
    let height = layout
        .and_then(|layout| layout.scroll_text_height)
        .map(|height| {
            let (_, _, top, bottom) = input.settings.insets;
            let full = height + top + bottom;
            input.settings.height = input.settings.height.max(full);
            full / input.settings.scale
        });
    let mut sim = sim.borrow_mut();
    let Some(frame) = sim.widgets.get_mut(id) else {
        return;
    };
    let presentation = frame.editbox_presentation_mut();
    if presentation.scroll_content_height == height {
        return;
    }
    presentation.scroll_content_height = height;
    sim.invalidate_layout(id);
    if let Some(scroll) = scroll {
        sim.pending_scroll_range_updates.insert(scroll);
    }
}

fn layout_request(input: &EditBoxLayoutInput) -> EditBoxLayoutRequest<'_> {
    let settings = input.settings;
    let (_, _, width, height) = settings.content_bounds();
    EditBoxLayoutRequest {
        text: input.text.as_deref().unwrap_or_default(),
        face: TextFace {
            path: input.font.as_deref(),
            size: settings.font_size,
            outline: settings.outline,
            shadow_room: settings.shadow_room,
            rule: settings.rule,
            window: WindowShape::STANDARD,
        },
        content_width: width,
        content_height: height,
        word_wrap: settings.word_wrap,
        line_spacing: settings.spacing,
        justify_h: settings.justify_h,
        justify_v: settings.justify_v,
        cursor_scalar: input.cursor,
    }
}

fn frame_cursor_geometry(
    input: &EditBoxLayoutInput,
    (x, y, height): (f32, f32, f32),
) -> CursorGeometry {
    let settings = input.settings;
    let (left, top, _, _) = settings.content_bounds();
    (
        (left + x) / settings.scale,
        -(top + y) / settings.scale,
        1.5,
        height / settings.scale,
    )
}

fn commit_presentation(
    sim: &Rc<RefCell<SimState>>,
    id: u64,
    input: EditBoxLayoutInput,
    layout: Option<PreparedEditBoxLayout>,
    defer_user_input: bool,
) -> Option<EditBoxUpdate> {
    let cursor = layout
        .as_ref()
        .and_then(|layout| layout.cursor)
        .map(|cursor| frame_cursor_geometry(&input, cursor));
    let mut sim = sim.borrow_mut();
    let visible = sim.widgets.is_ancestor_visible(id);
    let frame = sim.widgets.get_mut(id)?;
    let presentation = frame.editbox_presentation_mut();
    presentation.input = Some(input);
    presentation.shaped_text = layout.map(|layout| layout.buffer);
    presentation.cursor_geometry = cursor;
    let text_changed = if visible {
        frame.take_editbox_text_change(defer_user_input)
    } else {
        None
    };
    sim.widgets.mark_visual_dirty(id);
    Some(EditBoxUpdate {
        cursor,
        text_changed,
    })
}

fn take_text_change(
    sim: &Rc<RefCell<SimState>>,
    id: u64,
    defer_user_input: bool,
) -> Option<EditBoxUpdate> {
    let text_changed = {
        let mut sim = sim.borrow_mut();
        take_visible_text_change(&mut sim, id, defer_user_input)
    };
    Some(EditBoxUpdate {
        cursor: None,
        text_changed,
    })
}

/// VERIFIED (R88h233): the native default scheduled pass requires effective visibility.
/// The simulator also uses this gate at host boundaries; other native routes are UNKNOWN.
fn take_visible_text_change(sim: &mut SimState, id: u64, defer_user_input: bool) -> Option<bool> {
    if !sim.widgets.is_ancestor_visible(id) {
        return None;
    }
    sim.widgets
        .get_mut(id)?
        .take_editbox_text_change(defer_user_input)
}
