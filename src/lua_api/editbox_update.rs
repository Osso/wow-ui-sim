//! The pass of the edit boxes: it prepares the drawn text and sends `OnCursorChanged`, then
//! `OnTextChanged`. VERIFIED (clean-room answer 332; Wrath 12340, `docs/wowdecomp-audit/
//! cataclysm-15595.md`, C10): the client runs it in the frame update, before `OnKeyDown` and at a
//! mouse down only. The end of a Lua call sends nothing. INFERRED for Era and Anniversary.

use std::cell::RefCell;
use std::rc::Rc;

use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, Val};

use super::env::{WowLuaAppData, WowLuaEnv};
use super::state::SimState;
use crate::render::editbox_layout::{
    PreparedEditBoxLayout, layout_request, prepare_editbox_layout,
};
use crate::render::font::WowFontSystem;
use crate::widget::editbox::EditBoxLayoutInput;

/// Wrath only: its stock error window reads the cursor of a text that it wrote while hidden, in the
/// same event. No client has a pass for a hidden box.
const PREPARES_HIDDEN_BOXES: bool = matches!(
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

/// The pass of every box, outside Lua.
pub(crate) fn flush(env: &WowLuaEnv) -> crate::Result<()> {
    flush_boxes(env, editbox_ids(env.state()))
}

/// The pass of the focused box, before its `OnKeyDown`.
pub(crate) fn flush_focused(env: &WowLuaEnv) -> crate::Result<()> {
    let focused = env.state().borrow().focused_frame_id;
    let mut ids = editbox_ids(env.state());
    ids.retain(|&id| Some(id) == focused);
    flush_boxes(env, ids)
}

fn flush_boxes(env: &WowLuaEnv, ids: Vec<u64>) -> crate::Result<()> {
    let fonts = {
        let mut lua = env.rilua_mut();
        lua.state_mut()
            .app_data::<WowLuaAppData>()
            .and_then(|data| data.font_system.clone())
    };
    flush_updates(env.state(), fonts.as_ref(), ids, |id, name, args| {
        if name == "OnCursorChanged" {
            publish_editor_scroll_range(env.rilua_mut().state_mut(), id)?;
        }
        env.dispatch_script_handler(id, name, args).map(|_| ())
    })
}

impl WowLuaEnv {
    /// `OnMouseDown`, then the text change of an edit box. Its cursor waits for the next pass.
    pub fn fire_mouse_down(&self, id: u64, button: Val) -> crate::Result<()> {
        self.fire_script_handler(id, "OnMouseDown", vec![button])?;
        let changed = take_visible_text_change(&mut self.state().borrow_mut(), id);
        match changed {
            Some(user_input) => {
                self.fire_script_handler(id, "OnTextChanged", vec![Val::Bool(user_input)])
            }
            None => Ok(()),
        }
    }
}

/// The loader may already be executing inside Lua. Never borrow its owning cell.
pub(crate) fn flush_state(state: &mut LuaState) -> crate::Result<()> {
    let (sim, fonts) = flush_inputs(state)?;
    let ids = editbox_ids(&sim);
    flush_updates(&sim, fonts.as_ref(), ids, |id, name, args| {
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
    mut dispatch: impl FnMut(u64, &str, Vec<Val>) -> crate::Result<()>,
) -> crate::Result<()> {
    for id in ids {
        let Some(update) = refresh_editbox(sim, id, fonts) else {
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
    if (pristine || !PREPARES_HIDDEN_BOXES) && !sim.widgets.is_ancestor_visible(id) {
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
) -> Option<EditBoxUpdate> {
    match read_layout_refresh(sim, id) {
        LayoutRefresh::Unavailable => take_pending_events(sim, id, false),
        LayoutRefresh::Unchanged => take_pending_events(sim, id, true),
        LayoutRefresh::Changed(mut input) => {
            let scroll = multiline_scroll_parent(&sim.borrow(), id);
            let layout = prepare_layout(fonts, &input, scroll.is_some());
            update_scroll_content_height(sim, id, scroll, &mut input, layout.as_ref());
            commit_presentation(sim, id, input, layout)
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
    presentation.cursor_pending = false;
    let text_changed = if visible {
        frame.take_editbox_text_change()
    } else {
        None
    };
    sim.widgets.mark_visual_dirty(id);
    Some(EditBoxUpdate {
        cursor,
        text_changed,
    })
}

/// The pending events of a visible box whose layout did not change. Without a layout the cursor
/// waits.
fn take_pending_events(
    sim: &Rc<RefCell<SimState>>,
    id: u64,
    has_layout: bool,
) -> Option<EditBoxUpdate> {
    let mut sim = sim.borrow_mut();
    if !sim.widgets.is_ancestor_visible(id) {
        return None;
    }
    let frame = sim.widgets.get_mut(id)?;
    let cursor = match frame.editbox_presentation.as_mut() {
        Some(presentation) if has_layout && presentation.cursor_pending => {
            presentation.cursor_pending = false;
            presentation.cursor_geometry
        }
        _ => None,
    };
    Some(EditBoxUpdate {
        cursor,
        text_changed: frame.take_editbox_text_change(),
    })
}

/// VERIFIED (R88h233): the native default scheduled pass requires effective visibility.
fn take_visible_text_change(sim: &mut SimState, id: u64) -> Option<bool> {
    if !sim.widgets.is_ancestor_visible(id) {
        return None;
    }
    sim.widgets.get_mut(id)?.take_editbox_text_change()
}
