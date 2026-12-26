use crate::iced_app::app::App;
use crate::iced_app::hit_area::{line_contains, passes_line_test};
use crate::iced_app::hyperlink_input::{LinkSystems, PointedLink, TextLayouts, link_in_frame};
use crate::iced_app::mouse::mouse_wheel_handler;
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
        let mut offsets = ScrollOffsetCache::default();
        state
            .widgets
            .get(frame_id)
            .is_some_and(|frame| passes_line_test(&state.widgets, frame, pos, &mut offsets))
            && ancestor_clips_contain(&state.widgets, frame_id, pos, &mut offsets)
    }

    /// Hit test to find frame under cursor (uses cached rects from render pass).
    ///
    /// After finding the topmost frame at the cursor position (highest strata/level),
    /// drills down through child frames to find the deepest mouse-enabled descendant.
    /// This matches WoW behavior where child frames always receive clicks over parents,
    /// regardless of the parent's frame level. Descent walks through any visible child
    /// whose visual rect contains the point — even non-mouse-enabled containers — so
    /// hittable descendants of a transparent panning/scroll container are still reachable.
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
        let mut fonts = self.font_system.borrow_mut();
        let mut atlas = self.glyph_atlas.borrow_mut();
        let mut html = self.html_layout.borrow_mut();
        let mut systems = LinkSystems {
            text: TextLayouts {
                fonts: &mut fonts,
                atlas: &mut atlas,
            },
            html: &mut html,
        };
        grid.topmost_target_at(pos, |id| {
            deepest_target_through_visible_children(&state.widgets, id, pos, |frame, id| {
                let link = link_in_frame(&state, id, &mut systems, pos);
                link.map(Some).or_else(|| covers(frame).then_some(None))
            })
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
        let initial_id = grid.topmost_matching_at(pos, |id| {
            state.widgets.get(id).is_some_and(|frame| {
                frame.accepts_mouse() && passes_line_test(&state.widgets, frame, pos, &mut offsets)
            })
        })?;
        deepest_hover_target_through_visible_children(&state.widgets, initial_id, pos)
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
        grid.topmost_target_at(pos, |id| {
            let takes_input = (state.widgets.get(id))
                .is_some_and(|frame| frame.accepts_mouse() || frame.mouse_wheel_enabled);
            if !takes_input || !target_contains_point(&state.widgets, id, pos, &mut offsets) {
                return None;
            }
            deepest_target_through_visible_children(&state.widgets, id, pos, |frame, id| {
                let takes = accepts_hover(frame)
                    || frame.mouse_wheel_enabled
                    || (frame.mouse_enabled
                        && mouse_wheel_handler(&state.widgets, &env, id).is_some());
                takes.then_some(id)
            })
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
        grid.topmost_target_at(pos, |id| {
            if !state
                .widgets
                .get(id)
                .is_some_and(|frame| frame.accepts_mouse())
            {
                return None;
            }
            deepest_click_target_through_visible_children(
                &state.widgets,
                &env,
                id,
                pos,
                button_name,
                down,
            )
        })
    }
}

fn deepest_hover_target_through_visible_children(
    widgets: &wow_ui_sim::widget::WidgetRegistry,
    frame_id: u64,
    pos: iced::Point,
) -> Option<u64> {
    deepest_target_through_visible_children(widgets, frame_id, pos, |frame, id| {
        accepts_hover(frame).then_some(id)
    })
}

fn accepts_click(frame: &wow_ui_sim::widget::Frame) -> bool {
    frame.mouse_enabled || matches!(frame.widget_type, wow_ui_sim::widget::WidgetType::EditBox)
}

fn accepts_hover(frame: &wow_ui_sim::widget::Frame) -> bool {
    frame.mouse_motion_enabled
        || matches!(frame.widget_type, wow_ui_sim::widget::WidgetType::EditBox)
}

fn deepest_click_target_through_visible_children(
    widgets: &wow_ui_sim::widget::WidgetRegistry,
    env: &wow_ui_sim::lua_api::WowLuaEnv,
    frame_id: u64,
    pos: iced::Point,
    button_name: &str,
    down: bool,
) -> Option<u64> {
    deepest_target_through_visible_children(widgets, frame_id, pos, |frame, id| {
        frame_has_mouse_button_action(frame, env, id, button_name, down).then_some(id)
    })
}

/// What `select` makes of the first frame at `pos` that yields something,
/// children before their parent.
fn deepest_target_through_visible_children<T>(
    widgets: &wow_ui_sim::widget::WidgetRegistry,
    frame_id: u64,
    pos: iced::Point,
    mut select: impl FnMut(&wow_ui_sim::widget::Frame, u64) -> Option<T>,
) -> Option<T> {
    let mut stack = vec![HitVisit::Enter(frame_id)];
    let mut seen = FxHashSet::default();
    let mut offsets = ScrollOffsetCache::default();

    while let Some(visit) = stack.pop() {
        match visit {
            HitVisit::Enter(current_id) => {
                if !seen.insert(current_id) {
                    continue;
                }
                let Some(frame) = widgets.get(current_id) else {
                    continue;
                };
                stack.push(HitVisit::Check(current_id));
                let mut child_ids =
                    visible_descendants_at_point_by_z_order(widgets, frame, pos, &mut offsets);
                while let Some(child_id) = child_ids.pop() {
                    stack.push(HitVisit::Enter(child_id));
                }
            }
            HitVisit::Check(current_id) => {
                let Some(frame) = widgets.get(current_id) else {
                    continue;
                };
                if target_contains_point(widgets, current_id, pos, &mut offsets)
                    && let Some(target) = select(frame, current_id)
                {
                    return Some(target);
                }
            }
        }
    }

    None
}

enum HitVisit {
    Enter(u64),
    Check(u64),
}

fn target_contains_point(
    widgets: &wow_ui_sim::widget::WidgetRegistry,
    frame_id: u64,
    pos: iced::Point,
    offsets: &mut ScrollOffsetCache,
) -> bool {
    widgets
        .get(frame_id)
        .is_some_and(|frame| frame_visually_contains(widgets, frame_id, frame, pos, offsets))
}

fn visible_descendants_at_point_by_z_order(
    widgets: &wow_ui_sim::widget::WidgetRegistry,
    frame: &wow_ui_sim::widget::Frame,
    pos: iced::Point,
    offsets: &mut ScrollOffsetCache,
) -> Vec<u64> {
    let mut child_ids: Vec<_> = frame
        .children
        .iter()
        .copied()
        .filter(|&child_id| {
            widgets
                .get(child_id)
                .is_some_and(|child| child_visually_contains(widgets, child, pos, offsets))
                && direct_parent_clip_contains(widgets, frame, child_id, pos, offsets)
        })
        .collect();
    child_ids.sort_by_key(|&child_id| {
        widgets
            .get(child_id)
            .map(|child| hit_sort_key(child, child_id))
            .unwrap_or_default()
    });
    child_ids.reverse();
    child_ids
}

/// Whether the child's visual bounds (visible+layout_rect, scaled by UI_SCALE)
/// contain the screen-space point. Used for hit-test descent through any
/// visible frame, regardless of mouse-enabled status.
fn child_visually_contains(
    widgets: &wow_ui_sim::widget::WidgetRegistry,
    child: &wow_ui_sim::widget::Frame,
    pos: iced::Point,
    offsets: &mut ScrollOffsetCache,
) -> bool {
    if !child.visible {
        return false;
    }
    if child.widget_type == wow_ui_sim::widget::WidgetType::Line {
        return line_contains(widgets, child, pos, offsets);
    }
    let rect = child
        .layout_rect
        .map(|rect| offsets.apply(widgets, child.id, rect));
    rect_contains_screen_point(rect, pos)
}

fn frame_visually_contains(
    widgets: &wow_ui_sim::widget::WidgetRegistry,
    frame_id: u64,
    frame: &wow_ui_sim::widget::Frame,
    pos: iced::Point,
    offsets: &mut ScrollOffsetCache,
) -> bool {
    child_visually_contains(widgets, frame, pos, offsets)
        && ancestor_clips_contain(widgets, frame_id, pos, offsets)
}

fn direct_parent_clip_contains(
    widgets: &wow_ui_sim::widget::WidgetRegistry,
    parent: &wow_ui_sim::widget::Frame,
    child_id: u64,
    pos: iced::Point,
    offsets: &mut ScrollOffsetCache,
) -> bool {
    if !parent_clips_child(parent, child_id) {
        return true;
    }
    let rect = parent
        .layout_rect
        .map(|rect| offsets.apply(widgets, parent.id, rect));
    rect_contains_screen_point(rect, pos)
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
        if !direct_parent_clip_contains(widgets, parent, current_id, pos, offsets) {
            return false;
        }
        current_id = parent_id;
    }
    true
}

fn parent_clips_child(parent: &wow_ui_sim::widget::Frame, child_id: u64) -> bool {
    parent.clips_children
        || (matches!(
            parent.widget_type,
            wow_ui_sim::widget::WidgetType::ScrollFrame
        ) && parent.scroll_child_id == Some(child_id))
}

fn rect_contains_screen_point(rect: Option<wow_ui_sim::LayoutRect>, pos: iced::Point) -> bool {
    let Some(rect) = rect else {
        return false;
    };
    let scale = wow_ui_sim::render::texture::UI_SCALE;
    let x = rect.x * scale;
    let y = rect.y * scale;
    let w = rect.width * scale;
    let h = rect.height * scale;
    pos.x >= x && pos.x < x + w && pos.y >= y && pos.y < y + h
}

fn hit_sort_key(
    frame: &wow_ui_sim::widget::Frame,
    id: u64,
) -> (wow_ui_sim::widget::FrameStrata, i32, i32, u64) {
    (frame.frame_strata, frame.frame_level, frame.raise_order, id)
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
    use super::{
        deepest_click_target_through_visible_children,
        deepest_hover_target_through_visible_children, frame_visually_contains,
    };
    use iced::Point;
    use wow_ui_sim::widget::{Frame, WidgetRegistry, WidgetType};

    fn register_frame(
        registry: &mut WidgetRegistry,
        widget_type: WidgetType,
        parent_id: Option<u64>,
        rect: wow_ui_sim::LayoutRect,
    ) -> u64 {
        let mut frame = Frame::new(widget_type, None, parent_id);
        frame.visible = true;
        frame.effective_alpha = 1.0;
        frame.layout_rect = Some(rect);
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

    fn set_mouse_enabled(registry: &mut WidgetRegistry, frame_id: u64) {
        registry
            .get_mut_visual(frame_id)
            .expect("frame should exist")
            .set_mouse_enabled(true);
    }

    #[test]
    fn scroll_child_descendant_outside_scroll_frame_is_not_visually_hittable() {
        let mut registry = WidgetRegistry::new();
        let scroll_frame = register_frame(
            &mut registry,
            WidgetType::ScrollFrame,
            None,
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

        let button_frame = registry.get(button).expect("button should exist");
        assert!(
            !frame_visually_contains(
                &registry,
                button,
                button_frame,
                iced::Point::new(20.0, 160.0),
                &mut Default::default(),
            ),
            "scroll-frame clipped descendants below the viewport should not be hit-test candidates"
        );
    }

    #[test]
    fn scroll_child_descendant_inside_scroll_frame_stays_visually_hittable() {
        let mut registry = WidgetRegistry::new();
        let scroll_frame = register_frame(
            &mut registry,
            WidgetType::ScrollFrame,
            None,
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

        let button_frame = registry.get(button).expect("button should exist");
        assert!(
            frame_visually_contains(
                &registry,
                button,
                button_frame,
                iced::Point::new(20.0, 60.0),
                &mut Default::default(),
            ),
            "scroll-frame clipped descendants inside the viewport should remain hittable"
        );
    }

    #[test]
    fn click_hit_testing_handles_deep_visible_child_chain_iteratively() {
        let env = wow_ui_sim::lua_api::WowLuaEnv::new().expect("Lua env should initialize");
        let mut registry = WidgetRegistry::new();
        let hit_rect = rect(0.0, 0.0, 100.0, 100.0);
        let root = register_frame(&mut registry, WidgetType::Frame, None, hit_rect);
        let mut parent = root;

        for _ in 0..20_000 {
            parent = register_frame(&mut registry, WidgetType::Frame, Some(parent), hit_rect);
        }
        let leaf = register_frame(&mut registry, WidgetType::Button, Some(parent), hit_rect);
        set_mouse_enabled(&mut registry, leaf);
        assert_eq!(
            deepest_click_target_through_visible_children(
                &registry,
                &env,
                root,
                Point::new(50.0, 50.0),
                "LeftButton",
                true
            ),
            Some(leaf)
        );
    }

    #[test]
    fn hover_hit_testing_handles_deep_visible_child_chain_iteratively() {
        let mut registry = WidgetRegistry::new();
        let hit_rect = rect(0.0, 0.0, 100.0, 100.0);
        let root = register_frame(&mut registry, WidgetType::Frame, None, hit_rect);
        set_mouse_enabled(&mut registry, root);
        let mut parent = root;

        for _ in 0..20_000 {
            parent = register_frame(&mut registry, WidgetType::Frame, Some(parent), hit_rect);
            set_mouse_enabled(&mut registry, parent);
        }
        assert_eq!(
            deepest_hover_target_through_visible_children(&registry, root, Point::new(50.0, 50.0)),
            Some(parent)
        );
    }
}
