use crate::iced_app::app::App;
use crate::iced_app::hit_area::passes_line_test;
use crate::iced_app::hyperlink_input::{LinkSystems, PointedLink, TextLayouts, link_in_frame};
use crate::iced_app::mouse::mouse_wheel_handler;
use crate::iced_app::strata_emit::child_clip_rect;
use rustc_hash::FxHashSet;
use wow_ui_sim::layout::ScrollOffsetCache;

impl App {
    pub(crate) fn mouse_release_inside(&self, frame_id: u64, pos: iced::Point) -> bool {
        if !self
            .cached_hittable
            .borrow()
            .as_ref()
            .is_some_and(|grid| grid.contains(frame_id, pos))
        {
            return false;
        }
        let env = self.env.borrow();
        let state = env.state().borrow();
        reaches(&state.widgets, frame_id, pos, &mut Default::default())
    }

    /// The frame that takes pointer motion at `pos`: the topmost in the hit
    /// grid. Parents and children have no precedence of their own.
    pub(crate) fn hit_test(&self, pos: iced::Point) -> Option<u64> {
        self.hover_target(pos, self.hovered_link_at(pos).as_ref())
    }

    /// The hyperlink that a press or release at `pos` reaches.
    pub(crate) fn clicked_link_at(&self, pos: iced::Point) -> Option<PointedLink> {
        self.link_at(pos, accepts_click)
    }

    /// The hyperlink that the pointer at `pos` is on.
    pub(crate) fn hovered_link_at(&self, pos: iced::Point) -> Option<PointedLink> {
        self.link_at(pos, accepts_hover)
    }

    /// The link of the first frame from the top with one at `pos`, unless a
    /// frame above it `covers` it. Clicks and motion are separate channels
    /// (clean-room answer 199a).
    fn link_at(
        &self,
        pos: iced::Point,
        covers: fn(&wow_ui_sim::widget::Frame) -> bool,
    ) -> Option<PointedLink> {
        self.apply_hit_grid_changes();
        let cache = self.cached_hittable.borrow();
        let grid = cache.as_ref()?;

        let env = self.env.borrow();
        let state = env.state().borrow();
        let fonts = &mut self.font_system.borrow_mut();
        let atlas = &mut self.glyph_atlas.borrow_mut();
        let html = &mut self.html_layout.borrow_mut();
        let text = TextLayouts { fonts, atlas };
        let mut systems = LinkSystems { text, html };
        let mut offsets = ScrollOffsetCache::default();
        grid.topmost_target_at(pos, |id| {
            if !reaches(&state.widgets, id, pos, &mut offsets) {
                return None;
            }
            let frame = state.widgets.get(id)?;
            let link = link_in_frame(&state, id, &mut systems, pos);
            link.map(Some).or_else(|| covers(frame).then_some(None))
        })
        .flatten()
    }

    /// The frame that takes pointer motion at `pos`, where `link` is under it.
    pub(crate) fn hover_target(&self, pos: iced::Point, link: Option<&PointedLink>) -> Option<u64> {
        if let Some(link) = link {
            return self.link_owner_if(link, |frame, _, _| accepts_hover(frame));
        }
        self.apply_hit_grid_changes();
        let cache = self.cached_hittable.borrow();
        let grid = cache.as_ref()?;

        let env = self.env.borrow();
        let state = env.state().borrow();
        let mut offsets = ScrollOffsetCache::default();
        let top = grid.topmost_matching_at(pos, |id| {
            (state.widgets.get(id)).is_some_and(|frame| frame.accepts_mouse())
                && reaches(&state.widgets, id, pos, &mut offsets)
        });
        top.filter(|&id| state.widgets.get(id).is_some_and(accepts_hover))
    }

    /// A link covers everything below it, so only the frame under the pointer
    /// that holds the link can take the input with it.
    fn link_owner_if(
        &self,
        link: &PointedLink,
        takes: impl FnOnce(&wow_ui_sim::widget::Frame, &wow_ui_sim::lua_api::WowLuaEnv, u64) -> bool,
    ) -> Option<u64> {
        let env = self.env.borrow();
        let state = env.state().borrow();
        let frame = state.widgets.get(link.owner)?;
        takes(frame, &env, link.owner).then_some(link.owner)
    }

    pub(crate) fn hit_test_mouse_wheel(&self, pos: iced::Point) -> Option<u64> {
        self.apply_hit_grid_changes();
        let cache = self.cached_hittable.borrow();
        let grid = cache.as_ref()?;

        let env = self.env.borrow();
        let state = env.state().borrow();
        let mut offsets = ScrollOffsetCache::default();
        grid.topmost_matching_at(pos, |id| {
            let takes_input = state.widgets.get(id).is_some_and(|frame| {
                accepts_hover(frame)
                    || frame.mouse_wheel_enabled
                    || (frame.mouse_enabled
                        && mouse_wheel_handler(&state.widgets, &env, id).is_some())
            });
            takes_input && reaches(&state.widgets, id, pos, &mut offsets)
        })
    }

    #[cfg(test)]
    pub(crate) fn hit_test_mouse_button(
        &self,
        pos: iced::Point,
        button_name: &str,
        down: bool,
    ) -> Option<u64> {
        self.button_target(self.clicked_link_at(pos).as_ref(), pos, button_name, down)
    }

    /// The frame that takes `button_name` at `pos`, where `link` is under it.
    pub(crate) fn button_target(
        &self,
        link: Option<&PointedLink>,
        pos: iced::Point,
        button_name: &str,
        down: bool,
    ) -> Option<u64> {
        match link {
            Some(link) => self.link_owner_if(link, |frame, env, id| {
                frame_has_mouse_button_action(frame, env, id, button_name, down)
            }),
            None => self.clicked_frame(pos, button_name, down),
        }
    }

    /// The frame that takes `button_name` at `pos`, where no link is.
    fn clicked_frame(&self, pos: iced::Point, button_name: &str, down: bool) -> Option<u64> {
        self.apply_hit_grid_changes();
        let cache = self.cached_hittable.borrow();
        let grid = cache.as_ref()?;

        let env = self.env.borrow();
        let state = env.state().borrow();
        let mut offsets = ScrollOffsetCache::default();
        grid.topmost_matching_at(pos, |id| {
            let takes_button = state.widgets.get(id).is_some_and(|frame| {
                frame_has_mouse_button_action(frame, &env, id, button_name, down)
            });
            takes_button && reaches(&state.widgets, id, pos, &mut offsets)
        })
    }
}

/// Whether the pointer at `pos` reaches the frame inside its hit grid rect.
fn reaches(
    widgets: &wow_ui_sim::widget::WidgetRegistry,
    frame_id: u64,
    pos: iced::Point,
    offsets: &mut ScrollOffsetCache,
) -> bool {
    widgets
        .get(frame_id)
        .is_some_and(|frame| passes_line_test(widgets, frame, pos, offsets))
        && ancestor_clips_contain(widgets, frame_id, pos, offsets)
}

fn accepts_click(frame: &wow_ui_sim::widget::Frame) -> bool {
    frame.mouse_enabled || matches!(frame.widget_type, wow_ui_sim::widget::WidgetType::EditBox)
}

fn accepts_hover(frame: &wow_ui_sim::widget::Frame) -> bool {
    frame.mouse_motion_enabled
        || matches!(frame.widget_type, wow_ui_sim::widget::WidgetType::EditBox)
}

/// Whether no clipping ancestor of the frame cuts off `pos`.
pub(in crate::iced_app) fn ancestor_clips_contain(
    widgets: &wow_ui_sim::widget::WidgetRegistry,
    frame_id: u64,
    pos: iced::Point,
    offsets: &mut ScrollOffsetCache,
) -> bool {
    let mut current_id = frame_id;
    let mut seen = FxHashSet::default();
    while let Some(parent_id) = widgets.get(current_id).and_then(|frame| frame.parent_id) {
        if !seen.insert(current_id) || seen.contains(&parent_id) {
            return false;
        }
        let Some(parent) = widgets.get(parent_id) else {
            break;
        };
        let clip = child_clip_rect(widgets, parent, current_id, offsets);
        if clip.is_some_and(|rect| !rect_contains_screen_point(rect, pos)) {
            return false;
        }
        current_id = parent_id;
    }
    true
}

fn rect_contains_screen_point(rect: wow_ui_sim::LayoutRect, pos: iced::Point) -> bool {
    let scale = wow_ui_sim::render::texture::UI_SCALE;
    let x = rect.x * scale;
    let y = rect.y * scale;
    let w = rect.width * scale;
    let h = rect.height * scale;
    pos.x >= x && pos.x < x + w && pos.y >= y && pos.y < y + h
}

fn frame_has_mouse_button_action(
    frame: &wow_ui_sim::widget::Frame,
    env: &wow_ui_sim::lua_api::WowLuaEnv,
    frame_id: u64,
    button_name: &str,
    down: bool,
) -> bool {
    if !crate::iced_app::frame_collect::frame_accepts_mouse_button(frame, button_name) {
        return false;
    }

    if crate::iced_app::mouse::frame_click_registration_accepts_button(frame, button_name) {
        return true;
    }

    if down {
        return true;
    }

    let script = if down { "OnMouseDown" } else { "OnMouseUp" };
    crate::iced_app::frame_collect::frame_mouse_registration_matches(frame, button_name, down)
        && env.has_script_handler(frame_id, script)
}

#[cfg(test)]
mod tests {
    use super::reaches;
    use crate::iced_app::layout_test_support::laid_out;
    use iced::Point;
    use wow_ui_sim::widget::{AnchorPoint, Frame, WidgetRegistry, WidgetType};

    fn register_frame(
        registry: &mut WidgetRegistry,
        widget_type: WidgetType,
        parent_id: Option<u64>,
        rect: wow_ui_sim::LayoutRect,
    ) -> u64 {
        let mut frame = Frame::new(widget_type, None, parent_id);
        frame.visible = true;
        frame.effective_alpha = 1.0;
        frame.set_size(rect.width, rect.height);
        let corner = AnchorPoint::TopLeft;
        frame.set_point(corner, None, corner, rect.x, -rect.y);
        let id = frame.id;
        registry.register(frame);
        if let Some(parent_id) = parent_id {
            registry.add_child(parent_id, id);
        }
        id
    }

    fn rect(x: f32, y: f32, width: f32, height: f32) -> wow_ui_sim::LayoutRect {
        wow_ui_sim::LayoutRect {
            x,
            y,
            width,
            height,
        }
    }

    /// The first frame of a process can have ID 1, and the layout gives a frame without a parent
    /// and with that ID the rectangle of the screen. So the frame of a test is never the first.
    fn registry_with_root() -> (WidgetRegistry, u64) {
        let mut registry = WidgetRegistry::new();
        let screen = rect(0.0, 0.0, 1024.0, 768.0);
        let root = register_frame(&mut registry, WidgetType::Frame, None, screen);
        (registry, root)
    }

    #[test]
    fn scroll_child_descendant_outside_scroll_frame_is_not_visually_hittable() {
        let (mut registry, root) = registry_with_root();
        let scroll_frame = register_frame(
            &mut registry,
            WidgetType::ScrollFrame,
            Some(root),
            rect(0.0, 0.0, 100.0, 100.0),
        );
        let scroll_child = register_frame(
            &mut registry,
            WidgetType::Frame,
            Some(scroll_frame),
            rect(0.0, 0.0, 100.0, 300.0),
        );
        let button = register_frame(
            &mut registry,
            WidgetType::Button,
            Some(scroll_child),
            rect(10.0, 150.0, 80.0, 20.0),
        );
        registry
            .get_mut_visual(scroll_frame)
            .expect("scroll frame should exist")
            .scroll_child_id = Some(scroll_child);
        let registry = laid_out(registry);

        assert!(
            !reaches(
                &registry,
                button,
                Point::new(20.0, 160.0),
                &mut Default::default()
            ),
            "scroll-frame clipped descendants below the viewport should not be hit-test candidates"
        );
    }

    #[test]
    fn scroll_child_descendant_inside_scroll_frame_stays_visually_hittable() {
        let (mut registry, root) = registry_with_root();
        let scroll_frame = register_frame(
            &mut registry,
            WidgetType::ScrollFrame,
            Some(root),
            rect(0.0, 0.0, 100.0, 100.0),
        );
        let scroll_child = register_frame(
            &mut registry,
            WidgetType::Frame,
            Some(scroll_frame),
            rect(0.0, 0.0, 100.0, 300.0),
        );
        let button = register_frame(
            &mut registry,
            WidgetType::Button,
            Some(scroll_child),
            rect(10.0, 50.0, 80.0, 20.0),
        );
        registry
            .get_mut_visual(scroll_frame)
            .expect("scroll frame should exist")
            .scroll_child_id = Some(scroll_child);
        let registry = laid_out(registry);

        assert!(
            reaches(
                &registry,
                button,
                Point::new(20.0, 60.0),
                &mut Default::default()
            ),
            "scroll-frame clipped descendants inside the viewport should remain hittable"
        );
    }

    #[test]
    fn clip_walk_handles_a_deep_chain_iteratively() {
        let mut registry = WidgetRegistry::new();
        let hit_rect = rect(0.0, 0.0, 100.0, 100.0);
        let mut leaf = register_frame(&mut registry, WidgetType::Frame, None, hit_rect);
        for _ in 0..20_000 {
            leaf = register_frame(&mut registry, WidgetType::Frame, Some(leaf), hit_rect);
        }
        assert!(reaches(
            &registry,
            leaf,
            Point::new(50.0, 50.0),
            &mut Default::default()
        ));
    }
}
