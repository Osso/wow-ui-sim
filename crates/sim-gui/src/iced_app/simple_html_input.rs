//! Resolve a pointer gesture against the same shaped document used for emission.
use iced::Point;
use wow_ui_sim::lua_api::SimState;
use wow_ui_sim::lua_api::simple_html::layout::{LinkRegion, layout_document};
use wow_ui_sim::render::WowFontSystem;
use wow_ui_sim::widget::WidgetType;

pub(super) fn find_clicked_link(
    state: &SimState,
    id: u64,
    fonts: &mut WowFontSystem,
    gesture: (Point, Point),
) -> Option<LinkRegion> {
    let frame = state.widgets.get(id)?;
    if frame.widget_type != WidgetType::SimpleHTML {
        return None;
    }
    let disabled = frame
        .simple_html
        .as_ref()
        .is_some_and(|data| !data.hyperlinks_enabled);
    if disabled {
        return None;
    }
    let rect = wow_ui_sim::layout::apply_scroll_offsets(&state.widgets, id, frame.layout_rect?);
    let scale = frame.effective_scale.max(f32::EPSILON);
    let down = local_point(gesture.0, rect, scale);
    let up = local_point(gesture.1, rect, scale);
    layout_document(frame, rect.width / scale, fonts)
        .links
        .into_iter()
        .find(|link| link.contains(up.x, up.y) && link.contains(down.x, down.y))
}

fn local_point(point: Point, rect: wow_ui_sim::LayoutRect, scale: f32) -> Point {
    let ui_scale = wow_ui_sim::render::texture::UI_SCALE;
    Point::new(
        (point.x / ui_scale - rect.x) / scale,
        (point.y / ui_scale - rect.y) / scale,
    )
}
