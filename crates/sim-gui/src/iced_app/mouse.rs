//! Mouse event handlers for the iced application.

use iced::Point;
use iced::advanced::mouse::{Button, Click, click::Kind};
use rilua::{LuaApiMut, Val};

use super::app::App;
use super::hyperlink_input::PointedLink;
use super::mouse_drag::{
    SliderDragTrack, apply_sizing, find_drag_script_target, moving_drag_anchor_update,
    reanchor_moving_drag_frame, sizing_drag_update,
};
use super::state::SecondaryButton;
pub(crate) use wow_ui_sim::widget::frame_click_registration_matches;

/// Minimum distance (in pixels) the mouse must move while held to start a drag.
const DRAG_THRESHOLD: f32 = 5.0;

fn refresh_hovered_button_fonts(env: &wow_ui_sim::lua_api::WowLuaEnv, hovered: [Option<u64>; 2]) {
    let mut lua = env.rilua_mut();
    for id in hovered.into_iter().flatten() {
        if let Err(error) = wow_ui_sim::lua_api::refresh_button_font(lua.state_mut(), id) {
            wow_ui_sim::lua_api::call_error_handler_state(lua.state_mut(), &error.to_string());
        }
    }
}

impl App {
    pub(super) fn handle_mouse_move(&mut self, pos: Point) {
        let previous_pos = self.mouse_position;
        self.sync_mouse_position(pos);
        if !self.update_slider_thumb_drag(pos) {
            self.maybe_start_drag(pos);
            self.maybe_move_active_drag_frame(previous_pos, pos);
        }
        self.update_hovered_frame(pos, true);
    }

    fn update_slider_thumb_drag(&mut self, pos: Point) -> bool {
        let env = self.env.borrow();
        let (id, value) = {
            let mut state = env.state().borrow_mut();
            let Some(id) = state.active_slider_thumb_drag_frame else {
                return false;
            };
            let enabled = state.widgets.get(id).is_some_and(|slider| {
                slider.mouse_enabled && slider.is_enabled() && state.widgets.is_ancestor_visible(id)
            });
            if !enabled {
                state.set_active_slider_thumb_drag_frame(None);
                // The press belonged to the slider even if a callback disabled it.
                self.mouse_down_pos = None;
                return true;
            }
            let Some(grab_offset) = self.slider_thumb_grab_offset else {
                return true;
            };
            state.ensure_layout_rects();
            let value = state.widgets.get(id).and_then(|slider| {
                SliderDragTrack::new(&state.widgets, slider)?.value_at(slider, pos, grab_offset)
            });
            (id, value)
        };
        if let Some(value) = value {
            let mut lua = env.rilua_mut();
            if let Err(error) =
                wow_ui_sim::lua_api::set_slider_value_from_drag(lua.state_mut(), id, value)
            {
                wow_ui_sim::lua_api::call_error_handler_state(lua.state_mut(), &error.to_string());
            }
        }
        true
    }

    pub(super) fn handle_mouse_leave(&mut self) {
        self.mouse_position = None;
        self.last_button_click = None;
        {
            let env = self.env.borrow();
            env.state().borrow_mut().set_mouse_position(None);
        }
        let cleared_pressed = self.pressed_frame.is_some();
        if cleared_pressed {
            self.clear_pressed_frame();
        }
        self.sync_pointer_focus();
        self.update_hovered_link();
        if self.hovered_frame.is_some() {
            self.fire_hover_transition(None, true);
            self.flush_mouse_move_visual_updates();
        } else if cleared_pressed {
            self.flush_mouse_move_visual_updates();
        }
    }

    fn sync_mouse_position(&mut self, pos: Point) {
        self.mouse_position = Some(pos);
        {
            let env = self.env.borrow();
            env.state()
                .borrow_mut()
                .set_mouse_position(Some((pos.x, pos.y)));
        }
    }

    fn maybe_start_drag(&mut self, pos: Point) {
        if self.drag_button.is_some() {
            return;
        }
        for (button, frame_id, down_pos) in self.held_presses() {
            if pos.distance(down_pos) < DRAG_THRESHOLD {
                continue;
            }
            let has_started = self.fire_drag_start(frame_id, button);
            self.drag_button = has_started.then_some(button);
            self.flush_post_script_updates();
            if has_started {
                return;
            }
        }
    }

    /// The held buttons that went down on a frame, the left one first.
    fn held_presses(&self) -> Vec<(&'static str, u64, Point)> {
        let left = self.mouse_down_frame.zip(self.mouse_down_pos);
        let left = left.map(|(frame_id, pos)| ("LeftButton", frame_id, pos));
        let secondary = SecondaryButton::ALL.into_iter().filter_map(|button| {
            let (frame_id, pos) = self.secondary_presses[button as usize]?;
            Some((button.name(), frame_id, pos))
        });
        left.into_iter().chain(secondary).collect()
    }

    fn maybe_move_active_drag_frame(&mut self, previous_pos: Option<Point>, pos: Point) {
        let Some(previous_pos) = previous_pos else {
            return;
        };

        let dx = pos.x - previous_pos.x;
        let dy = pos.y - previous_pos.y;
        if dx.abs() < f32::EPSILON && dy.abs() < f32::EPSILON {
            return;
        }

        if self.update_active_drag_motion(dx, dy) {
            self.mark_all_strata_dirty();
        }
    }

    fn update_active_drag_motion(&self, dx: f32, dy: f32) -> bool {
        let env = self.env.borrow();
        let mut state = env.state().borrow_mut();
        let Some(drag_id) = state.active_motion_frame else {
            return false;
        };
        let screen_size = self.screen_size.get();

        state.ensure_layout_rects();

        if let Some((new_width, new_height)) = sizing_drag_update(&state, drag_id, dx, dy) {
            apply_sizing(&mut state, drag_id, new_width, new_height);
            return true;
        }
        if let Some((parent_id, x_offset, y_offset)) = moving_drag_anchor_update(
            &state,
            drag_id,
            dx,
            dy,
            screen_size.width,
            screen_size.height,
        ) {
            reanchor_moving_drag_frame(&mut state, drag_id, parent_id, x_offset, y_offset);
            return true;
        }
        false
    }

    /// The core owns the focus: it drops a hidden frame, and scripts can set it.
    fn sync_pointer_focus(&mut self) {
        self.hovered_frame = self.env.borrow().state().borrow().hovered_frame;
    }

    /// `motion` is true if the pointer moved, false for a hit test at rest.
    pub(super) fn update_hovered_frame(&mut self, pos: Point, motion: bool) {
        self.sync_pointer_focus();
        self.links_stale.set(false);
        // A frame that has the pointer keeps it, and no other frame gets it.
        let only_old = self.frames_ignore_mouse();
        let link = self.hovered_link_at(pos).filter(|_| !only_old);
        let new_hovered = self.hover_target(pos, link.as_ref());
        let new_hovered = new_hovered.filter(|id| !only_old || self.hovered_frame == Some(*id));
        if new_hovered != self.hovered_frame {
            self.fire_hover_transition(new_hovered, motion);
        }
        self.set_hovered_link(link);
        // OnEnter/OnLeave scripts may show/hide tooltips or change widget
        // state; hit_test freshens the grid on entry, so the pending changes
        // coalesce until the next query instead of being applied eagerly here.
        self.flush_mouse_move_visual_updates();
    }

    fn fire_hover_transition(&mut self, new_hovered: Option<u64>, motion: bool) {
        // Update hovered_frame in both iced_app and SimState BEFORE firing events,
        // so IsMouseMotionFocus() / GetMouseFocus() return correct values in OnEnter.
        let old_hovered = self.hovered_frame;
        self.hovered_frame = new_hovered;
        {
            let env = self.env.borrow();
            {
                let mut state = env.state().borrow_mut();
                state.hovered_frame = new_hovered;
                mark_button_state_visuals_dirty(&mut state, old_hovered);
                mark_button_state_visuals_dirty(&mut state, new_hovered);
            }
            refresh_hovered_button_fonts(&env, [old_hovered, new_hovered]);
            self.fire_hover_scripts(old_hovered, new_hovered, motion);
            if let Err(error) = env.update_mouseover_unit() {
                self.log_messages.push(format!("Event error: {error}"));
            }
        }
    }

    /// `OnLeave` of the old frame, then `OnEnter` of the new one. `OnLeave` can hide the
    /// new frame, which then leaves the focus again and gets no `OnEnter`.
    fn fire_hover_scripts(&self, old: Option<u64>, new: Option<u64>, motion: bool) {
        let env = self.env.borrow();
        if let Some(id) = old.filter(|id| self.motion_scripts_allowed(*id)) {
            let _ = env.fire_script_handler(id, "OnLeave", vec![Val::Bool(motion)]);
        }
        let focus = env.state().borrow().hovered_frame;
        let entered = new.filter(|id| focus == Some(*id) && self.motion_scripts_allowed(*id));
        if let Some(id) = entered {
            let _ = env.fire_script_handler(id, "OnEnter", vec![Val::Bool(motion)]);
        }
    }

    /// Frames or what they draw changed: one hit test at the saved pointer position.
    /// INFERRED timing of the hyperlink test (clean-room answer 199f).
    pub(super) fn rehit_resting_pointer(&mut self) {
        let stale = {
            let env = self.env.borrow();
            let mut state = env.state().borrow_mut();
            std::mem::take(&mut state.pointer_focus_stale)
        };
        let links_stale = self.links_stale.take();
        if let Some(pos) = self.mouse_position.filter(|_| stale) {
            self.update_hovered_frame(pos, false);
        } else if links_stale {
            self.update_hovered_link();
            self.flush_mouse_move_visual_updates();
        }
    }

    fn flush_mouse_move_visual_updates(&mut self) {
        let (dirty_mask, dirty_ids) = self
            .env
            .borrow()
            .state()
            .borrow()
            .widgets
            .take_render_dirty_with_ids();
        if dirty_mask != 0 {
            self.drain_console();
            self.mark_strata_dirty(dirty_mask);
            self.merge_pending_dirty_ids(dirty_ids);
        } else {
            self.drain_console();
        }
    }

    pub(super) fn handle_mouse_down(&mut self, pos: Point) {
        self.sync_mouse_position(pos);
        self.set_mouse_button_state("LeftButton", true);
        let (hit_frame, on_link) = self.press_target(pos, 0, "LeftButton");
        self.left_press_on_world = hit_frame.is_none() && !on_link;
        if self.left_press_on_world {
            self.click_left_on_world(true);
        }

        // Focus/unfocus EditBox on click. A click on a link keeps the focus, so
        // that its handler can put the link in the focused chat line.
        if !on_link {
            self.update_editbox_focus(hit_frame);
        }

        let Some(frame_id) = hit_frame.filter(|id| self.is_frame_enabled(*id)) else {
            return;
        };

        self.mouse_down_frame = Some(frame_id);
        self.mouse_down_pos = Some(pos);
        if self.drag_button == Some("LeftButton") {
            self.drag_button = None;
        }
        self.pressed_frame = Some(frame_id);
        let env = self.env.borrow();
        env.state().borrow_mut().press_button(frame_id);
        drop(env);
        self.begin_slider_drag(frame_id, pos);
        self.fire_left_press(frame_id);
        self.flush_post_script_updates();
    }

    /// A press on a Slider drags its thumb; a press elsewhere ends that drag.
    fn begin_slider_drag(&mut self, frame_id: u64, pos: Point) {
        let env = self.env.borrow();
        let mut state = env.state().borrow_mut();
        if self.drag_button.is_none() {
            state.end_mouse_drag();
        }
        let slider = state
            .widgets
            .get(frame_id)
            .filter(|frame| frame.widget_type == wow_ui_sim::widget::WidgetType::Slider);
        self.slider_thumb_grab_offset = slider.and_then(|slider| {
            SliderDragTrack::new(&state.widgets, slider)?.grab_offset(slider, pos)
        });
        let slider_id = slider.map(|slider| slider.id);
        state.set_active_slider_thumb_drag_frame(slider_id);
    }

    /// The scripts of a left press on `frame_id`.
    fn fire_left_press(&self, frame_id: u64) {
        let clicks_on_down = self.frame_clicks_on_edge(frame_id, "LeftButton", true);
        let env = self.env.borrow();
        let button_val = env.lua_string_static("LeftButton");
        if self.frame_mouse_on_edge(frame_id, "LeftButton", true) {
            self.raise_and_fire_mouse_down(frame_id, &env, &button_val);
        }
        if clicks_on_down {
            self.fire_left_click_sequence(frame_id, &env, &button_val, true);
        }
        self.fire_propagated_mouse_script(frame_id, &env, "LeftButton", &button_val, true);
    }

    pub(super) fn handle_mouse_up(&mut self, pos: Point) {
        self.sync_mouse_position(pos);
        self.release_left_button(Some(pos));
        self.update_hovered_frame(pos, true);
    }

    pub(super) fn handle_mouse_up_outside(&mut self) {
        if self.mouse_down_frame.is_some() || self.env.borrow().state().borrow().mouse_buttons.left
        {
            self.handle_mouse_leave();
            self.release_left_button(None);
        }
    }

    fn release_left_button(&mut self, pos: Option<Point>) {
        self.set_mouse_button_state("LeftButton", false);
        // Before the scripts: a state that OnClick sets stays.
        self.clear_pressed_frame();
        let (was_dragging, drag_source) = self.take_left_drag_state();
        let (link, released_on) = self.release_target(pos, "LeftButton");
        let had_cursor_item = self.cursor_holds_item();
        if std::mem::take(&mut self.left_press_on_world) {
            self.click_left_on_world(false);
        }

        if was_dragging {
            self.last_button_click = None;
            self.finish_drag(drag_source, released_on, "LeftButton");
        } else if had_cursor_item && let Some(target) = released_on {
            self.fire_receive_drag(target, "LeftButton");
        }
        // Finish the drop before mouse-up scripts can change the held item.
        self.dispatch_left_mouse_release(released_on.filter(|_| !was_dragging && !had_cursor_item));
        self.click_link(link.filter(|_| !was_dragging), 0, "LeftButton");
        self.mouse_down_frame = None;
        self.mouse_down_pos = None;
        self.flush_post_script_updates();
    }

    fn set_mouse_button_state(&self, button: &str, down: bool) {
        self.env
            .borrow()
            .state()
            .borrow_mut()
            .set_mouse_button_down(button, down);
    }

    fn clear_pressed_frame(&mut self) {
        if let Some(frame_id) = self.pressed_frame.take() {
            let env = self.env.borrow();
            env.state().borrow_mut().release_button(frame_id);
        }
    }

    fn take_left_drag_state(&mut self) -> (bool, Option<u64>) {
        let (was_dragging, drag_source) = self.take_drag("LeftButton");
        let env = self.env.borrow();
        let mut state = env.state().borrow_mut();
        if self.drag_button.is_none() {
            state.end_mouse_drag();
        }
        state.set_active_slider_thumb_drag_frame(None);
        (was_dragging, drag_source)
    }

    /// Ends the drag of `button`. Returns whether it ran, and its frame.
    fn take_drag(&mut self, button: &str) -> (bool, Option<u64>) {
        if self.drag_button != Some(button) {
            return (false, None);
        }
        self.drag_button = None;
        let env = self.env.borrow();
        let mut state = env.state().borrow_mut();
        let source = state.active_drag_frame;
        state.end_mouse_drag();
        (true, source)
    }

    fn dispatch_left_mouse_release(&mut self, click_target: Option<u64>) {
        let pressed = self
            .mouse_down_frame
            .filter(|_| !self.frames_ignore_mouse());
        let Some(frame_id) = pressed else {
            self.last_button_click = None;
            return;
        };

        let clicks_on_up = self.frame_clicks_on_edge(frame_id, "LeftButton", false);
        self.log_click_dispatch_if_enabled(frame_id, clicks_on_up);
        let click = (click_target == Some(frame_id) && clicks_on_up).then_some(frame_id);
        let double_click = self.record_button_release(click, Button::Left);
        let env = self.env.borrow();
        let button_val = env.lua_string_static("LeftButton");

        if self.frame_mouse_on_edge(frame_id, "LeftButton", false) {
            self.fire_mouse_up(frame_id, &env, &button_val);
        }

        if click_target == Some(frame_id)
            && clicks_on_up
            && !dispatch_double_click(&env, frame_id, &button_val, double_click)
        {
            self.fire_left_click_sequence(frame_id, &env, &button_val, false);
        }

        self.fire_propagated_mouse_script(frame_id, &env, "LeftButton", &button_val, false);
    }

    fn record_button_release(&mut self, target: Option<u64>, button: Button) -> bool {
        let previous = self.last_button_click.take();
        let Some((frame_id, pos)) = target.zip(self.mouse_position) else {
            return false;
        };
        let previous = previous
            .filter(|(previous_id, _)| *previous_id == frame_id)
            .map(|(_, click)| click);
        let click = Click::new(pos, button, previous);
        let double_click = click.kind() == Kind::Double;
        self.last_button_click = (!double_click).then_some((frame_id, click));
        double_click
    }

    /// The frame that takes the press of `button` at `pos`, and whether it is on
    /// a link. `slot` remembers that link for the release.
    fn press_target(&mut self, pos: Point, slot: usize, button: &str) -> (Option<u64>, bool) {
        if self.frames_ignore_mouse() {
            self.pressed_links[slot] = None;
            return (None, false);
        }
        let link = self.clicked_link_at(pos);
        self.pressed_links[slot] = link.as_ref().map(PointedLink::click_key);
        let target = self.button_target(link.as_ref(), pos, button, true);
        (target, link.is_some())
    }

    /// The link and the frame under the release of `button`. `pos` is none
    /// outside the window.
    fn release_target(
        &self,
        pos: Option<Point>,
        button: &str,
    ) -> (Option<PointedLink>, Option<u64>) {
        let Some(pos) = pos.filter(|_| !self.frames_ignore_mouse()) else {
            return (None, None);
        };
        let link = self.clicked_link_at(pos);
        let target = self.button_target(link.as_ref(), pos, button, false);
        (link, target)
    }

    /// `OnHyperlinkClick`, when the button went down on the same link of the
    /// same region (clean-room answer 199e). `slot` is the button's press.
    fn click_link(&mut self, link: Option<PointedLink>, slot: usize, button: &str) {
        let pressed = self.pressed_links[slot].take();
        if let Some(link) = link.filter(|link| Some(link.click_key()) == pressed) {
            link.fire(&self.env.borrow(), "OnHyperlinkClick", Some(button));
        }
    }

    fn update_hovered_link(&mut self) {
        let link = self
            .mouse_position
            .and_then(|pos| self.hovered_link_at(pos));
        self.set_hovered_link(link);
    }

    /// `OnHyperlinkLeave` of the link the pointer left, then `OnHyperlinkEnter`
    /// of the one it is now on. INFERRED order.
    fn set_hovered_link(&mut self, link: Option<PointedLink>) {
        if link == self.hovered_link {
            return;
        }
        let env = self.env.borrow();
        if let Some(left) = std::mem::replace(&mut self.hovered_link, link) {
            left.leave(&env);
        }
        if let Some(entered) = &self.hovered_link {
            entered.fire(&env, "OnHyperlinkEnter", None);
        }
    }

    fn cursor_holds_item(&self) -> bool {
        self.env.borrow().state().borrow().cursor_item.is_some()
    }

    /// Diagnostic trace for why a left-click did or didn't fire OnClick.
    /// Enable with WOW_SIM_DEBUG_CLICK_DISPATCH=1.
    fn log_click_dispatch_if_enabled(&self, frame_id: u64, clicks_on_up: bool) {
        if std::env::var_os("WOW_SIM_DEBUG_CLICK_DISPATCH").is_none() {
            return;
        }
        let env = self.env.borrow();
        let state = env.state().borrow();
        let describe = |id: u64| {
            state
                .widgets
                .get(id)
                .map(|frame| {
                    format!(
                        "{}(rect={:?})",
                        frame.name.as_deref().unwrap_or("<anon>"),
                        frame.layout_rect
                    )
                })
                .unwrap_or_else(|| "<missing>".to_string())
        };
        let registered = state
            .widgets
            .get(frame_id)
            .map(|frame| frame.registered_click_buttons.clone());
        let down_label = self.mouse_down_frame.map(describe);
        eprintln!(
            "[click-dispatch] release frame={frame_id} {} mouse_down_frame={:?} {down_label:?} clicks_on_up={clicks_on_up} registered={registered:?}",
            describe(frame_id),
            self.mouse_down_frame
        );
    }

    fn fire_left_click_sequence(
        &self,
        frame_id: u64,
        env: &wow_ui_sim::lua_api::WowLuaEnv,
        button_val: &Val,
        down: bool,
    ) {
        self.toggle_checkbutton_if_needed(frame_id, env);
        let _ = env.fire_click_scripts(frame_id, *button_val, down);
    }

    pub(super) fn handle_secondary_mouse_down(&mut self, button: SecondaryButton, pos: Point) {
        let Some(binding_key) = button.binding_key() else {
            self.handle_right_mouse_down(pos);
            return;
        };
        let for_inspector = button == SecondaryButton::Middle && self.inspector_keys_down();
        if for_inspector && self.open_inspector(pos) {
            return;
        }
        let on_world = self.press_secondary_button(button, pos);
        if on_world {
            self.env.borrow().press_mouse_binding(binding_key);
            self.flush_post_script_updates();
        }
    }

    fn release_mouse_binding(&self, button: SecondaryButton) {
        if let Some(binding_key) = button.binding_key() {
            self.env.borrow().release_binding_key(binding_key);
        }
    }

    pub(super) fn handle_secondary_mouse_up(&mut self, button: SecondaryButton, pos: Point) {
        if button == SecondaryButton::Right {
            self.handle_right_mouse_up(pos);
            return;
        }
        self.sync_mouse_position(pos);
        self.set_mouse_button_state(button.name(), false);
        self.release_mouse_binding(button);
        self.release_secondary_button(button, Some(pos), true);
    }

    pub(super) fn handle_secondary_mouse_up_outside(&mut self, button: SecondaryButton) {
        let name = button.name();
        let is_down = {
            let env = self.env.borrow();
            let state = env.state().borrow();
            state.mouse_buttons.is_down(Some(name))
        };
        if self.secondary_presses[button as usize].is_some() || is_down {
            self.set_mouse_button_state(name, false);
            self.release_mouse_binding(button);
            self.handle_mouse_leave();
            self.release_secondary_button(button, None, true);
        }
    }

    pub(super) fn handle_right_mouse_down(&mut self, pos: Point) {
        let on_world = self.press_secondary_button(SecondaryButton::Right, pos);
        if on_world {
            self.press_right_on_world();
        }
    }

    /// The press of `button` at `pos`. Returns whether it is on the world: on no
    /// frame and on no link.
    fn press_secondary_button(&mut self, button: SecondaryButton, pos: Point) -> bool {
        let name = button.name();
        self.sync_mouse_position(pos);
        self.set_mouse_button_state(name, true);
        let (target, on_link) = self.press_target(pos, button.link_slot(), name);
        let Some(frame_id) = target else {
            return !on_link;
        };
        if !self.is_frame_enabled(frame_id) {
            return false;
        }
        self.secondary_presses[button as usize] = Some((frame_id, pos));
        self.fire_secondary_press(frame_id, name);
        self.flush_post_script_updates();
        false
    }

    /// The scripts of a press of the secondary button `name` on `frame_id`.
    fn fire_secondary_press(&self, frame_id: u64, name: &'static str) {
        let clicks_on_down = self.frame_clicks_on_edge(frame_id, name, true);
        let env = self.env.borrow();
        let button_val = env.lua_string_static(name);
        if self.frame_mouse_on_edge(frame_id, name, true) {
            self.raise_and_fire_mouse_down(frame_id, &env, &button_val);
        }
        if clicks_on_down {
            let _ = env.fire_click_scripts(frame_id, button_val, true);
        }
        self.fire_propagated_mouse_script(frame_id, &env, name, &button_val, true);
    }

    /// A spell waits for a place on the ground: a click on a frame is a click on the ground below it. VERIFIED: the
    /// frame gets no script (clean room answer 718, A); INFERRED: the world gets the click.
    fn frames_ignore_mouse(&self) -> bool {
        self.env.borrow().frames_ignore_mouse()
    }

    fn click_left_on_world(&mut self, down: bool) {
        if let Err(error) = self.env.borrow().click_left_on_world(down) {
            eprintln!("[mouse] left click on the world: {error}");
        }
        self.flush_post_script_updates();
    }

    fn press_right_on_world(&mut self) {
        if let Err(error) = self.env.borrow().press_right_on_world() {
            eprintln!("[mouse] right press on the world: {error}");
        }
        self.flush_post_script_updates();
    }

    pub(super) fn handle_right_mouse_up(&mut self, pos: Point) {
        self.sync_mouse_position(pos);
        self.set_mouse_button_state("RightButton", false);
        // Right-click clears the cursor (drops held spell/action) in WoW. After a drag the
        // release drops instead.
        // Use the Lua ClearCursor() function so events fire properly.
        let clear_cursor = self.drag_button != Some("RightButton") && self.cursor_holds_item();
        if clear_cursor {
            eprintln!("[cursor] Right-click ClearCursor");
            let _ = self.env.borrow().call_global("ClearCursor", &[]);
        }
        self.release_secondary_button(SecondaryButton::Right, Some(pos), !clear_cursor);
    }

    /// The release of `button`. `pos` is none outside the window. Without
    /// `can_click` the release has used the button and clicks nothing.
    fn release_secondary_button(
        &mut self,
        button: SecondaryButton,
        pos: Option<Point>,
        can_click: bool,
    ) {
        let name = button.name();
        let pressed = self.secondary_presses[button as usize].take();
        let pressed = pressed.map(|(frame_id, _)| frame_id);
        let (was_dragging, drag_source) = self.take_drag(name);
        let can_click = can_click && !was_dragging;
        let (link, released_on) = self.release_target(pos, name);
        if was_dragging {
            self.finish_drag(drag_source, released_on, name);
        }
        let click = pressed.filter(|&frame_id| {
            released_on == Some(frame_id)
                && can_click
                && self.frame_clicks_on_edge(frame_id, name, false)
        });
        let double_click = self.record_button_release(click, button.to_iced());
        if let Some(frame_id) = pressed.filter(|_| !self.frames_ignore_mouse()) {
            self.fire_secondary_release(frame_id, name, click.map(|_| double_click));
        }
        self.click_link(link.filter(|_| can_click), button.link_slot(), name);
        self.flush_post_script_updates();
        if let Some(pos) = pos {
            self.update_hovered_frame(pos, true);
        }
    }

    /// The scripts of a release of the secondary button `name` after a press on
    /// `frame_id`. `click` is whether it is a double click, and none when it is no click.
    fn fire_secondary_release(&self, frame_id: u64, name: &'static str, click: Option<bool>) {
        let env = self.env.borrow();
        let button_val = env.lua_string_static(name);

        if let Some(double_click) = click
            && !dispatch_double_click(&env, frame_id, &button_val, double_click)
        {
            let _ = env.fire_click_scripts(frame_id, button_val, false);
        }

        if self.frame_mouse_on_edge(frame_id, name, false) {
            self.fire_mouse_up(frame_id, &env, &button_val);
        }
        self.fire_propagated_mouse_script(frame_id, &env, name, &button_val, false);
    }

    fn frame_clicks_on_edge(&self, frame_id: u64, button_name: &str, down: bool) -> bool {
        let env = self.env.borrow();
        let state = env.state().borrow();
        let Some(frame) = state.widgets.get(frame_id) else {
            return false;
        };
        frame_click_registration_matches(frame, button_name, down)
    }

    fn frame_mouse_on_edge(&self, frame_id: u64, button_name: &str, down: bool) -> bool {
        let env = self.env.borrow();
        let state = env.state().borrow();
        let Some(frame) = state.widgets.get(frame_id) else {
            return false;
        };
        crate::iced_app::frame_collect::frame_mouse_registration_matches(frame, button_name, down)
    }

    /// A mouse down raises, then runs `OnMouseDown`. A frame in a drag gets neither
    /// (clean-room answer 395, section 4).
    fn raise_and_fire_mouse_down(
        &self,
        frame_id: u64,
        env: &wow_ui_sim::lua_api::WowLuaEnv,
        button: &Val,
    ) {
        if self.drag_button.is_some() && env.state().borrow().active_drag_frame == Some(frame_id) {
            return;
        }
        env.state().borrow_mut().raise_frame(frame_id);
        let _ = env.fire_mouse_down(frame_id, *button);
    }

    fn fire_mouse_up(&self, frame_id: u64, env: &wow_ui_sim::lua_api::WowLuaEnv, button: &Val) {
        let up_inside = self
            .mouse_position
            .is_some_and(|pos| self.mouse_release_inside(frame_id, pos));
        let _ = env.fire_script_handler(
            frame_id,
            "OnMouseUp",
            vec![button.clone(), Val::Bool(up_inside)],
        );
    }

    fn fire_propagated_mouse_script(
        &self,
        frame_id: u64,
        env: &wow_ui_sim::lua_api::WowLuaEnv,
        button_name: &str,
        button_val: &Val,
        down: bool,
    ) {
        for parent_id in self.propagated_mouse_targets(frame_id, button_name, down) {
            if down {
                self.raise_and_fire_mouse_down(parent_id, env, button_val);
            } else {
                self.fire_mouse_up(parent_id, env, button_val);
            }
        }
    }

    fn propagated_mouse_targets(&self, frame_id: u64, button_name: &str, down: bool) -> Vec<u64> {
        let env = self.env.borrow();
        let mut targets = Vec::new();
        let mut current_id = frame_id;

        loop {
            let forced = mouse_propagation_forced(&env, current_id);
            let state = env.state().borrow();
            let Some(current) = state.widgets.get(current_id) else {
                break;
            };
            if !current.propagate_mouse_clicks && !forced {
                break;
            }
            let Some(parent_id) = current.parent_id else {
                break;
            };
            let Some(parent) = state.widgets.get(parent_id) else {
                break;
            };
            let parent_accepts_button =
                crate::iced_app::frame_collect::frame_accepts_mouse_button(parent, button_name);
            let parent_accepts_edge =
                crate::iced_app::frame_collect::frame_mouse_registration_matches(
                    parent,
                    button_name,
                    down,
                );
            if parent_accepts_button && parent_accepts_edge {
                targets.push(parent_id);
            }
            current_id = parent_id;
        }

        targets
    }

    /// Ctrl+Shift with the middle button is for the inspector of the simulator.
    fn inspector_keys_down(&self) -> bool {
        let env = self.env.borrow();
        let keys = &env.state().borrow().modifier_keys;
        keys.control && keys.shift
    }

    /// Returns whether a frame is at `pos`.
    fn open_inspector(&mut self, pos: Point) -> bool {
        self.last_button_click = None;
        let Some(frame_id) = self.hit_test(pos) else {
            return false;
        };
        self.populate_inspector(frame_id);
        self.inspected_frame = Some(frame_id);
        self.inspector_visible = true;
        self.inspector_position = Point::new(pos.x + 10.0, pos.y + 10.0);
        true
    }

    pub(super) fn handle_scroll(&mut self, _dx: f32, dy: f32) {
        if self.fire_mouse_wheel(dy) {
            self.invalidate_after_lua_mutation();
        } else if dy != 0.0 && self.env.borrow().run_wheel_binding(dy) {
            self.flush_post_script_updates();
        } else {
            let scroll_speed = 30.0;
            self.scroll_offset -= dy * scroll_speed;
            let max_scroll = 2600.0;
            self.scroll_offset = self.scroll_offset.clamp(0.0, max_scroll);
            self.mark_all_strata_dirty();
        }
    }

    /// Fire OnDragStart on the source frame (walks up parent chain).
    fn fire_drag_start(&mut self, frame_id: u64, button_name: &str) -> bool {
        let drag_target = {
            let env = self.env.borrow();
            find_drag_script_target(&env, frame_id, "OnDragStart")
        };
        let Some(drag_target) = drag_target else {
            return false;
        };

        let drag_button_registered = {
            let env = self.env.borrow();
            env.state()
                .borrow()
                .widgets
                .get(drag_target)
                .map(|frame| frame.registered_drag_buttons.contains(button_name))
                .unwrap_or(false)
        };
        if !drag_button_registered {
            return false;
        }

        {
            let env = self.env.borrow();
            env.state()
                .borrow_mut()
                .set_active_drag_frame(Some(drag_target));
        }

        let env = self.env.borrow();
        let button_val = env.lua_string(button_name);
        eprintln!("[drag] OnDragStart fired on frame {}", drag_target);
        let _ = env.fire_script_handler(drag_target, "OnDragStart", vec![button_val]);
        true
    }

    /// Fire OnDragStop on source and OnReceiveDrag on target.
    fn finish_drag(&mut self, source: Option<u64>, target: Option<u64>, button: &'static str) {
        // Fire OnDragStop on the source frame (walk up parent chain).
        if let Some(src_id) = source {
            let env = self.env.borrow();
            let button_val = env.lua_string_static(button);
            if let Some(drag_stop_target) = find_drag_script_target(&env, src_id, "OnDragStop") {
                eprintln!("[drag] OnDragStop fired on frame {}", drag_stop_target);
                let _ = env.fire_script_handler(drag_stop_target, "OnDragStop", vec![button_val]);
            }
        }

        if let Some(tgt_id) = target {
            self.fire_receive_drag(tgt_id, button);
        }
    }

    /// Fire OnReceiveDrag on a frame (walks up parent chain).
    /// Used both at end of drag and on click when cursor holds an item.
    fn fire_receive_drag(&mut self, frame_id: u64, button: &'static str) {
        let env = self.env.borrow();
        let button_val = env.lua_string_static(button);
        if let Some(receive_drag_target) = find_drag_script_target(&env, frame_id, "OnReceiveDrag")
        {
            eprintln!(
                "[drag] OnReceiveDrag fired on frame {}",
                receive_drag_target
            );
            let _ = env.fire_script_handler(receive_drag_target, "OnReceiveDrag", vec![button_val]);
        }
    }

    /// Propagate OnMouseWheel up the parent chain. Returns true if handled.
    fn fire_mouse_wheel(&mut self, dy: f32) -> bool {
        let pos = match self.mouse_position {
            Some(p) => p,
            None => return false,
        };
        let start_frame = match self.hit_test_mouse_wheel(pos) {
            Some(f) => f,
            None => return false,
        };

        let env = self.env.borrow();
        let recipient = mouse_wheel_handler(&env.state().borrow().widgets, &env, start_frame);
        let Some(frame_id) = recipient else {
            return false;
        };
        let _ = env.fire_script_handler(frame_id, "OnMouseWheel", vec![Val::Num(dy as f64)]);
        true
    }

    /// Replay accepted `SimulateMouse*` input at the current cursor through the same
    /// handlers as physical input. Input queued by these handlers waits for the next tick.
    #[cfg(feature = "simulated-mouse-input")]
    pub(super) fn dispatch_simulated_mouse_inputs(&mut self) {
        use wow_ui_sim::lua_api::globals::real::simulate_mouse::{
            SimulatedMouseButton::{Left, Right},
            SimulatedMouseInput::{Down, Up, Wheel},
        };
        let inputs = std::mem::take(
            &mut self
                .env
                .borrow()
                .state()
                .borrow_mut()
                .simulated_mouse_inputs,
        );
        // Without a cursor there is no mouse focus to receive the input.
        let Some(pos) = self.mouse_position else {
            return;
        };
        for input in inputs {
            match input {
                Down(Left) => self.handle_mouse_down(pos),
                Up(Left) => self.handle_mouse_up(pos),
                Down(Right) => self.handle_right_mouse_down(pos),
                Up(Right) => self.handle_right_mouse_up(pos),
                Wheel(delta) => {
                    if self.fire_mouse_wheel(delta) {
                        self.invalidate_after_lua_mutation();
                    }
                }
            }
        }
    }

    fn motion_scripts_allowed(&self, frame_id: u64) -> bool {
        let env = self.env.borrow();
        let state = env.state().borrow();
        state
            .widgets
            .get(frame_id)
            .map(wow_ui_sim::widget::Frame::allows_motion_scripts)
            .unwrap_or(false)
    }
}

fn dispatch_double_click(
    env: &wow_ui_sim::lua_api::WowLuaEnv,
    frame_id: u64,
    button: &Val,
    double_click: bool,
) -> bool {
    double_click
        && env
            .dispatch_script_handler(frame_id, "OnDoubleClick", vec![button.clone()])
            .unwrap_or(false)
}

pub(super) fn mouse_wheel_handler(
    widgets: &wow_ui_sim::widget::WidgetRegistry,
    env: &wow_ui_sim::lua_api::WowLuaEnv,
    frame_id: u64,
) -> Option<u64> {
    let mut current = Some(frame_id);
    while let Some(id) = current {
        let frame = widgets.get(id)?;
        if frame.mouse_wheel_enabled
            && frame.allows_motion_scripts()
            && env.has_script_handler(id, "OnMouseWheel")
        {
            return Some(id);
        }
        current = frame.parent_id;
    }
    None
}

pub(crate) fn frame_click_registration_accepts_button(
    frame: &wow_ui_sim::widget::Frame,
    button_name: &str,
) -> bool {
    frame_click_registration_matches(frame, button_name, true)
        || frame_click_registration_matches(frame, button_name, false)
}

fn mark_button_state_visuals_dirty(
    state: &mut wow_ui_sim::lua_api::SimState,
    frame_id: Option<u64>,
) {
    let Some(frame_id) = frame_id else {
        return;
    };
    state.widgets.mark_visual_dirty(frame_id);
    let Some(frame) = state.widgets.get(frame_id) else {
        return;
    };
    for parent_key in [
        "NormalTexture",
        "PushedTexture",
        "HighlightTexture",
        "DisabledTexture",
    ] {
        if let Some(child_id) = frame.children_keys.get(parent_key) {
            state.widgets.mark_visual_dirty(*child_id);
        }
    }
}

/// AlwaysPropagateInput forces click propagation regardless of SetPropagateMouseClicks.
fn mouse_propagation_forced(env: &wow_ui_sim::lua_api::WowLuaEnv, frame_id: u64) -> bool {
    let mut lua = env.rilua_mut();
    wow_ui_sim::lua_api::input_propagation_forced(lua.state_mut(), frame_id).unwrap_or_else(
        |error| {
            eprintln!("forbidden-aspect propagation check failed for frame {frame_id}: {error}");
            false
        },
    )
}

#[cfg(test)]
#[path = "mouse_test_modules.rs"]
mod mouse_test_modules;
